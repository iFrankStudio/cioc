"""Observer-only replay of the frozen R24k fixture in a disposable CI checkout.
The repository fixture remains unchanged. No added world writes or step calls.
"""
import json
import subprocess
import sys
from pathlib import Path

SOURCE = Path("cl0/crates/world/tests/c39_multislot/r24k.rs")
LEDGER = Path("cl1b/results/CL1B-C39-R24K-LIQUIDITY-AUDIT.json")
PATCHES = [
  [
    "   loop{\n    // Drain the training acknowledgement",
    "   let obs_open = w.process(1).unwrap().credits;\n   let (mut obs_before_status, mut obs_status_to_payment, mut obs_after_payment) = (0_u64, 0_u64, 0_u64);\n   let (mut obs_advance, mut obs_payment, mut obs_wake, mut obs_candidates, mut obs_hits) = (0_u64, 0_u64, 0_u64, 0_u64, 0_u64);\n   let (mut obs_last_pc, mut obs_status_step, mut obs_payment_step) = (None, None, None);\n   let (mut obs_status_balance, mut obs_payment_before, mut obs_payment_after) = (None, None, None);\n   let mut obs_min_after_advance = None::<u64>;\n   let (mut obs_gate_count, mut obs_first_gate, mut obs_last_gate, mut obs_max_gap) = (0_u64, 0_u64, 0_u64, 0_u64);\n   macro_rules! obs_emit {\n    ($outcome:expr) => {{\n     println!(\"R24K TRACE stream={stream} advance={advance} epoch={epoch} target={index} outcome={} opening={obs_open} closing={} next_pc={} last_pc={obs_last_pc:?} before_status={obs_before_status} status_to_payment={obs_status_to_payment} after_payment={obs_after_payment} advance_received={obs_advance} payment_received={obs_payment} wake={obs_wake} candidates={obs_candidates} hits={obs_hits} status_step={obs_status_step:?} status_balance={obs_status_balance:?} payment_step={obs_payment_step:?} payment_before={obs_payment_before:?} payment_after={obs_payment_after:?} minimum_after_advance={obs_min_after_advance:?} gates={obs_gate_count} first_gate={obs_first_gate} max_between_gates={obs_max_gap} tail_after_gate={}\",$outcome,w.process(1).unwrap().credits,w.process(1).unwrap().pc, obs_before_status-obs_last_gate);\n    }};\n   }\n   loop{\n    // Drain the training acknowledgement"
  ],
  [
    "     break 'life;\n    }\n    let before=",
    "     obs_emit!(\"censored\");\n     break 'life;\n    }\n    let before="
  ],
  [
    "    if ev.process==1{\n     seller_steps+=1;",
    "    let obs_balance = w.process(1).unwrap().credits;\n    if ev.process==1 {\n     obs_last_pc = Some(ev.pc);\n     if obs_payment_step.is_some() { obs_after_payment += 1; }\n     else if obs_status_step.is_some() { obs_status_to_payment += 1; }\n     else { obs_before_status += 1; }\n     if ev.pc==417 { obs_candidates += 1; }\n     if ev.pc==2193 {\n      assert!(obs_status_step.is_none());\n      let at=obs_before_status;\n      if obs_gate_count==0 { obs_first_gate=at; }\n      else { obs_max_gap=obs_max_gap.max(at-obs_last_gate); }\n      obs_last_gate=at;\n      obs_gate_count+=1;\n     }\n     if ev.pc==1803 { obs_hits += 1; }\n     if ev.pc==2188 { obs_wake += 1; }\n     if matches!(&ev.kind, EventKind::CellWritten{key:65,..}) {\n      assert!(obs_status_step.is_none());\n      obs_status_step = Some(total-start);\n      obs_status_balance = Some(obs_balance);\n     }\n    } else {\n     let gain = obs_balance-before;\n     if ev.pc==187 {\n      obs_advance += gain;\n      obs_min_after_advance = Some(obs_balance);\n     } else if gain>0 {\n      assert!(obs_payment_step.is_none());\n      obs_payment += gain;\n      obs_payment_step = Some(total-start);\n      obs_payment_before = Some(before);\n      obs_payment_after = Some(obs_balance);\n     }\n    }\n    if obs_payment_step.is_none() {\n     if let Some(v)=obs_min_after_advance.as_mut(){ *v=(*v).min(obs_balance); }\n    }\n    if ev.process==1{\n     seller_steps+=1;"
  ],
  [
    "   if training{sunk+=total-start;",
    "   obs_emit!(\"complete\");\n   if training{sunk+=total-start;"
  ]
]

def instrument():
    frozen = subprocess.check_output(["git", "show", "4f5d41f604b2aafe819dbd7f3779d8382d2b134a:" + SOURCE.as_posix()], text=True)
    assert SOURCE.read_text() == frozen, "fixture drift; re-review observer"
    s = frozen
    for old, new in PATCHES:
        assert s.count(old) == 1, old
        s = s.replace(old, new, 1)
    SOURCE.write_text(s)

def parse(line):
    return dict(token.split("=", 1) for token in line.split()[2:])

def opt(s):
    if s == "None":
        return None
    assert s.startswith("Some(") and s.endswith(")")
    return int(s[5:-1])

def audit(log):
    lines = Path(log).read_text().splitlines()
    ledger = json.loads(LEDGER.read_text())
    metrics = [line.rstrip() for line in lines if line.startswith(("R24K SALE ", "R24K CENSORED ", "R24K FULL ", "R24K LIFE "))]
    assert len(metrics) == 28 and sorted(metrics) == sorted(ledger["records"]), "frozen metric drift"
    traces = [parse(line) for line in lines if line.startswith("R24K TRACE ")]
    expected = {(r["case"], r["epoch"]): r for r in ledger["rows"]}
    assert len(traces) == len(expected) == 20
    seen = set()
    for t in traces:
        k = (t["stream"] + "/" + t["advance"], int(t["epoch"]))
        assert k not in seen
        seen.add(k)
        r = expected[k]
        n = lambda field: int(t[field])
        assert n("target") == r["target"] and n("opening") == r["start"] and n("closing") == r["finish"]
        assert n("advance_received") + n("payment_received") == r["gain"]
        assert n("before_status") + n("status_to_payment") + n("after_payment") + n("wake") == r["debit"]
        assert opt(t["last_pc"]) is not None and opt(t["minimum_after_advance"]) is not None
        assert n("gates") <= n("candidates")
        assert n("candidates") - n("gates") <= 1
        assert n("tail_after_gate") <= n("before_status")
        if n("gates") == 0:
            assert n("first_gate") == n("max_between_gates") == 0
            assert n("tail_after_gate") == n("before_status")
        else:
            assert 0 < n("first_gate") <= n("before_status")
            assert n("max_between_gates") <= n("before_status")
            assert n("first_gate") + n("tail_after_gate") <= n("before_status")
        if r["outcome"] == "sale":
            assert t["outcome"] == "complete" and n("hits") == r["hit"] and n("wake") == 1
            assert 0 < opt(t["status_step"]) < opt(t["payment_step"]) <= r["world"]
            assert opt(t["payment_after"]) - opt(t["payment_before"]) == n("payment_received")
            assert opt(t["status_balance"]) is not None
        else:
            assert t["outcome"] == "censored" and n("wake") == n("payment_received") == n("closing") == 0
            assert opt(t["status_step"]) is None and opt(t["payment_step"]) is None
            assert n("status_to_payment") == n("after_payment") == 0
            assert opt(t["minimum_after_advance"]) == 0
    assert seen == set(expected)
    print(json.dumps({"status":"PASS", "frozen_metrics":len(metrics), "attempted_requests":len(traces), "traces":traces}, indent=2))

if __name__ == "__main__":
    if sys.argv[1:] == ["instrument"]:
        instrument()
    elif len(sys.argv) == 3 and sys.argv[1] == "audit":
        audit(sys.argv[2])
    else:
        raise SystemExit("usage: instrument | audit LOG")
