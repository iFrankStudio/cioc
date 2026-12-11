"""U5: verify retained paid records, not just the end pointer.
Passive observer on U4 promote; no fresh-search intervention yet.
"""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu4_paid_prefix as u4
import r24nt_factorial as t

CELLS=sorted(set([*range(10,24),*range(50,66),*range(99,105),
                  *range(300,361),*range(399,416),*range(706,710),
                  *range(2000,2160),*range(3000,3003),*range(3100,3106)]))
BASE=t.s.r.l.prior.prior.prior.prior.prior.prior

def instrument(case):
    u4.instrument(case,"promote")
    p=BASE.previous.base.SOURCE
    addresses=",".join(map(str,CELLS))
    def snapshot(kind):
        guard="&&!u5_gate_seen" if kind=="gate" else ""
        mark="u5_gate_seen=true;" if kind=="gate" else ""
        return ('if affected'+guard+'{'+mark+
                'let cells=['+addresses+'].into_iter().map(|a|w.cell(a).map_or("_".to_string(),|v|v.to_string())).collect::<Vec<_>>().join(",");'
                'let actor=w.process(1).unwrap();'
                'println!("R24NU5 STATE arm={arm} stream={stream} advance={advance} epoch={epoch} kind='+kind+
                ' restored={restored_slot} queries={} credits={} regs={},{},{},{} cells={cells}",queries.len(),actor.credits,actor.registers[0],actor.registers[1],actor.registers[2],actor.registers[3]);}')
    p.write_text(BASE.change(p.read_text(),[
        ("   let start=total;let mut crossed=false;",
         "   let mut u5_gate_seen=false;let start=total;let mut crossed=false;"),
        ("if ev.pc==feedback_bad{","if ev.pc==feedback_bad{"+snapshot("conflict")),
        ("if ev.pc==2242{restoring=false;}","if ev.pc==2242{"+snapshot("gate")+"restoring=false;}"),
    ]))

def audit(path,case,reference):
    # Preserve the original U4 audit, and independently require all
    # historical parsed behavior, costs, queries and decisions to match.
    with contextlib.redirect_stdout(io.StringIO()):
        u4.audit(path,case,"promote")
    actual=t.load(path)
    assert actual==t.load(reference),"passive observer changed U4 trace"
    rows,lives,queries,other,decisions,markers=actual
    assert len(lives)==36
    parse=BASE.previous.base.fields
    states={}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU5 STATE "): continue
        x=parse(line)
        k=tuple(int(x[f]) for f in ("arm","stream","advance"))
        e=int(x["epoch"]);kind=x["kind"]
        key=(*k,e,kind)
        assert k[0] in (6,8) and kind in ("gate","conflict") and key not in states
        values=x["cells"].split(",")
        assert len(values)==len(CELLS)
        states[key]={"key":k,"epoch":e,"kind":kind,
                     "restored":int(x["restored"]),"queries":int(x["queries"]),
                     "credits":int(x["credits"]),
                     "regs":[int(v) for v in x["regs"].split(",")],
                     "cells":dict(zip(CELLS,(None if v=="_" else int(v) for v in values)))}
    expected={(*k,e,"conflict") for k,rr in rows.items() if k[0] in (6,8)
              for e,x in rr.items() if int(x["feedback_mismatch"])}
    assert {key for key in states if key[-1]=="conflict"}==expected and expected
    conflicts=[];spent=[]
    for key in sorted(expected):
        s=states[key];k=tuple(s["key"]);e=s["epoch"];q=queries[(*k,e)]
        n=s["queries"]
        assert 0<n<=16 and n==len(q)
        assert s["cells"][304]==2096+4*n
        assert [int(x["seq"]) for x in q]==list(range(n))
        assert len({x["input"] for x in q})==n
        for i,x in enumerate(q):
            assert x["replay"]=="true"
            record=[int(v) for v in x["input"].split(",")]+[int(x["observed"])]
            assert len(record)==4
            assert [s["cells"][2096+4*i+j] for j in range(4)]==record,(key,i,"buffer differs from paid ledger")
        noisy=sum(x["noisy"]=="true" for x in q)
        entry={"key":k,"epoch":e,"paid":n,"noisy":noisy}
        conflicts.append(entry)
        if decisions.get((*k,e),{}).get("retry")!=1: continue
        assert s["cells"][3100]==0
        candidates=[v for v in states.values() if v["kind"]=="gate" and v["key"]==k
                    and v["epoch"]>e and v["restored"]==0 and v["queries"]==0
                    and rows[k][v["epoch"]]["target"]==rows[k][e]["target"]]
        next_gate=min(candidates,key=lambda v:v["epoch"],default=None)
        assert next_gate is not None
        future=queries.get((*k,next_gate["epoch"]),[])
        spent.append({**entry,"conflict":s,"next_fresh_gate":next_gate,
                      "different_cells":[a for a in CELLS if s["cells"][a]!=next_gate["cells"][a]],
                      "next_sale":rows[k][next_gate["epoch"]]["sold"],
                      "query_overlap":len({x["input"] for x in q}&{x["input"] for x in future})})
    print(json.dumps({"status":"PAID_BUFFER_FIDELITY_ONLY_NOT_RESTART_SAFETY",
                      "case":case,"snapshots":len(states),"conflicts":conflicts,
                      "noisy_conflicts":sum(x["noisy"]>0 for x in conflicts),
                      "spent_retry":spent},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument CASE | audit LOG CASE REFERENCE")
