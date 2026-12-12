"""U23c-B: observer-only exact witness and terminal audit of U23c-A."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu23ca_bound_coverage as ca
import r24nu21f_combined_witness as f
import r24nu6_restart as u6
import r24nu18r1_source_grammar as grammar

def instrument():
    ca.instrument()
    # Reuse the existing observer injection without re-materializing U21e.
    original=f.e.instrument
    try:
        f.e.instrument=lambda:None
        f.instrument()
    finally:
        f.e.instrument=original
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("if u21f_active&&ev.pc==610&&next==526{",
         "if u21f_active&&ev.pc==610&&next!=611{"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1&&(epoch==27||epoch==30)&&[485,1648,1651,1653].contains(&ev.pc){
     println!("U23CB TERMINAL epoch={epoch} pc={} next={} len={} remaining={} ordinal={} marker={} count={} ok={} pending={} active={} end={}",ev.pc,w.process(1).unwrap().pc,w.cell(310).unwrap_or(-99),w.cell(308).unwrap_or(-99),w.cell(315).unwrap_or(-99),w.cell(360).unwrap_or(-99),w.cell(4226).unwrap_or(-99),w.cell(4224).unwrap_or(-99),w.cell(4227).unwrap_or(-99),w.cell(4230).unwrap_or(-99),w.cell(304).unwrap_or(-99));
    }""")
    ]))

def audit(log,reference,baseline,historical,u22d_log):
    with contextlib.redirect_stdout(io.StringIO()):
        ca.audit(log,baseline,u22d_log)
    # Independent witness audit, with U23c-A as the frozen reference.
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        f.audit(log,reference,baseline,historical)
    witness=json.loads(buf.getvalue())
    assert witness["union_verified"]==3739
    assert not witness["missing_witnesses"] and not witness["invalid_original"]
    assert witness["distinct_admitted"]==3739 and witness["missing_outcomes"]==0
    def summaries(path):
        return [l for l in Path(path).read_text().splitlines() if l.startswith(("U22A ","U23B ACCOUNT ","U23C "))]
    assert summaries(log)==summaries(reference)
    ids=[]; terminal=[]
    for line in Path(log).read_text().splitlines():
        if line.startswith("U21F ADMIT "):
            ids.append(int(line.split()[-1]))
        elif line.startswith("U23CB TERMINAL "):
            terminal.append({k:int(v) for k,v in (s.split("=",1) for s in line.split()[2:])})
    _,_,recipes=grammar.grammar()
    assert ids==sorted(f.pack(p) for p in recipes)
    full=[r for r in terminal if r["epoch"]==30 and r["count"]==3739 and r["ok"]==1 and r["pending"]==0 and r["active"]==1]
    assert any(r["pc"]==1651 or r["pc"]==1653 for r in full),"no terminal path with completed coverage"
    print(json.dumps({"status":"EXACT_NATIVE_WITNESSES_AND_TERMINAL_READBACK_NOT_CERTIFICATE",
        "witness":witness,"ordered_admissions":len(ids),
        "terminal":terminal,"generator_exhaustion_seen":any(r["pc"]==485 for r in full)},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG U23CA_LOG U17_LOG U19_COVERAGE U22D_LOG")
