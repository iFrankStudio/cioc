"""U3: passive native restart-state preflight. No actor or world-law change."""
import json
import sys
from pathlib import Path
import r24nu2_matched_future as u
import r24nt_factorial as t

CASES=("baseline","clean27","move27")
VARIANT="01"
# Search cells, current query buffer, continuation flags. Not full state.
CELLS=list(range(99,105))+list(range(300,329))+list(range(399,405))+list(range(2096,2160))+list(range(3100,3106))

def instrument(case):
    assert case in CASES
    if case=="baseline": t.instrument("return24",VARIANT)
    else: u.instrument(case,VARIANT)
    d=t.s.r.l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    def snapshot(kind):
        cells=",".join(map(str,CELLS))
        return ('if affected '+('&&!gate_seen ' if kind=="gate" else "")+'{' + ('gate_seen=true;' if kind=="gate" else "") + 'let snapshot=['+cells+'].into_iter().map(|a|w.cell(a).map_or("_".to_string(),|v|v.to_string())).collect::<Vec<_>>().join(",");'
                'println!("R24NU3 STATE arm={arm} stream={stream} advance={advance} epoch={epoch} kind='+kind+
                ' restored={restored_slot} mismatch={mismatch_slot} queries={} credits={} cells={snapshot}",queries.len(),w.process(1).unwrap().credits);}')
    p.write_text(d.change(p.read_text(),[
        ("   let start=total;let mut crossed=false;", "   let mut gate_seen=false;let start=total;let mut crossed=false;"),
        ("if ev.pc==feedback_bad{assert!(restoring);","if ev.pc==feedback_bad{"+snapshot("conflict")+"assert!(restoring);"),
        ("if ev.pc==2242{restoring=false;}","if ev.pc==2242{"+snapshot("gate")+"restoring=false;}"),
    ]))

def audit(path,case,reference):
    assert case in CASES
    if case=="baseline": t.audit(path,"return24",VARIANT)
    else: u.audit(path,case,VARIANT)
    actual=t.load(path)
    assert actual==t.load(reference),"passive observer changed native trace"
    rows,lives,queries,other,decisions,markers=actual
    base=t.s.r.l.prior.prior.prior.prior.prior.prior.previous.base
    states={}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU3 STATE "): continue
        x=base.fields(line);k=base.key(x);e=int(x["epoch"]);kind=x["kind"]
        assert k[0] in (6,8) and kind in ("gate","conflict")
        key=(*k,e,kind)
        # Historical U3 emitted every visit to PC2242; use the first only.
        if key in states:
            assert kind=="gate"
            continue
        values=x["cells"].split(",")
        assert len(values)==len(CELLS)
        states[key]={"key":k,"epoch":e,"kind":kind,
                     "restored":int(x["restored"]),"mismatch":int(x["mismatch"]),
                     "queries":int(x["queries"]),"credits":int(x["credits"]),
                     "cells":dict(zip(CELLS,(None if v=="_" else int(v) for v in values)))}
    conflicts=[x for x in states.values() if x["kind"]=="conflict"]
    assert conflicts and any(x["kind"]=="gate" for x in states.values())
    expected={(*k,e,"conflict") for k,rr in rows.items() if k[0] in (6,8) for e,x in rr.items() if int(x["feedback_mismatch"])}
    assert {k for k in states if k[-1]=="conflict"}==expected
    for x in conflicts:
        assert x["queries"]==len(queries.get((*x["key"],x["epoch"]),[]))
        assert x["cells"][3100] in (0,1)
    # Record differences, not an assertion that jumping to the gate is safe.
    comparisons=[]
    for x in conflicts:
        k=tuple(x["key"]);e=x["epoch"]
        z=decisions.get((*k,e))
        if not z or z["retry"]!=1: continue
        assert x["cells"][3100]==0
        gates=[y for y in states.values() if y["key"]==k and y["kind"]=="gate" and y["epoch"]>e and y["restored"]==0 and y["queries"]==0 and rows[k][y["epoch"]]["target"]==rows[k][e]["target"]]
        y=min(gates,key=lambda y:y["epoch"],default=None)
        comparisons.append({"conflict":x,"next_fresh_gate":y,
            "different_cells":None if y is None else [a for a in CELLS if x["cells"][a]!=y["cells"][a]]})
    print(json.dumps({"status":"PASSIVE_RESTART_STATE_ONLY_NOT_RESTART_SAFETY",
                      "case":case,"snapshots":len(states),"conflicts":len(conflicts),
                      "spent_retry_comparisons":comparisons},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument CASE | audit LOG CASE REFERENCE")
