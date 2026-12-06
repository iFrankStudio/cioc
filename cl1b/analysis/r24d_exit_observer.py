"""Read-only instrumentation of the existing R24d refusal suffix.
No new treatment, native code, world inputs, or world mutation.
"""
import json
import subprocess
import sys
from pathlib import Path

SOURCE=Path("cl0/crates/world/tests/c39_multislot/r24d.rs")
FROZEN="c42a53e416f534a1b081adda71897449b755bc0a"
LEDGER=Path("cl1b/results/CL1B-C39-R24D-EXIT-FROZEN.json")
PATCHES=[
  [
    "   loop{\n    // Drain the training acknowledgement",
    "   let mut obs_exit_balance=None;\n   let mut obs_exit_step=None;\n   let mut obs_exit_floor=None;\n   let mut obs_exit_wakes=0_u64;\n   loop{\n    // Drain the training acknowledgement"
  ],
  [
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}",
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{\n      assert!(obs_exit_balance.is_none());\n      obs_exit_balance=Some(w.process(1).unwrap().credits);\n      obs_exit_step=Some(seller_steps);\n      obs_exit_floor=epoch_floor;\n      obs_exit_wakes=wakes;\n      crossed=true;\n     }"
  ],
  [
    "     break 'life;\n    }\n    let before=",
    "     if let Some(b)=obs_exit_balance {\n      println!(\"R24D EXIT stream={stream} policy={policy} epoch={epoch} outcome=censored opening={b} closing={} floor={:?} steps={} wakes={} status={status:?} decision={decision:?} next_pc={}\",w.process(1).unwrap().credits,obs_exit_floor,seller_steps-obs_exit_step.unwrap(),wakes-obs_exit_wakes,w.process(1).unwrap().pc);\n     }\n     break 'life;\n    }\n    let before="
  ],
  [
    "   if training{sunk+=total-start;",
    "   if let Some(b)=obs_exit_balance {\n    println!(\"R24D EXIT stream={stream} policy={policy} epoch={epoch} outcome=complete opening={b} closing={} floor={:?} steps={} wakes={} status={status:?} decision={decision:?} next_pc={}\",w.process(1).unwrap().credits,obs_exit_floor,seller_steps-obs_exit_step.unwrap(),wakes-obs_exit_wakes,w.process(1).unwrap().pc);\n   }\n   if training{sunk+=total-start;"
  ]
]

def instrument():
    old=subprocess.check_output(["git","show",FROZEN+":"+SOURCE.as_posix()],text=True)
    assert SOURCE.read_text()==old
    for a,b in PATCHES:
        assert old.count(a)==1
        old=old.replace(a,b,1)
    SOURCE.write_text(old)

def fields(line):
    return dict(x.split("=",1) for x in line.split()[2:] if "=" in x)

def key(row):
    return tuple(row[x] for x in ("stream","policy","epoch"))

def audit(path):
    lines=Path(path).read_text().splitlines()
    frozen=json.loads(LEDGER.read_text())["records"]
    metrics=[x.rstrip() for x in lines if x.startswith(("R24D SALE ","R24D CENSORED ","R24D FULL ","R24D LIFE "))]
    assert len(metrics)==93 and sorted(metrics)==sorted(frozen)
    refusals={key(fields(x)):fields(x) for x in metrics if x.startswith("R24D SALE ") and "sold=false" in x}
    exits=[fields(x) for x in lines if x.startswith("R24D EXIT ")]
    assert len(exits)==len(refusals)==12
    seen=set()
    for x in exits:
        k=key(x)
        assert k not in seen and k in refusals
        seen.add(k)
        assert x["outcome"]=="complete" and x["status"]=="Some(4)" and x["decision"]=="Some(0)" and x["next_pc"]=="496"
        assert int(x["wakes"])==1
        assert int(x["opening"])-int(x["closing"])==int(x["steps"])+1
        assert int(x["closing"])==int(refusals[k]["seller_remaining"])>0
        assert x["floor"]==refusals[k]["floor"]
    assert seen==set(refusals)
    print(json.dumps({"status":"PASS","metrics":len(metrics),"refusals":len(exits),"max_observed_refusal_debit":max(int(x["steps"])+1 for x in exits),"exits":exits},indent=2))

if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
