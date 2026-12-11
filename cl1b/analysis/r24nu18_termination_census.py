"""U18: observer-only search termination provenance, not a completeness proof."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu17_correlated_agreement as u17
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

CASES=("correlated","clean")

def instrument(case):
    assert case in CASES
    if case=="correlated": u17.instrument("control")
    else: u10.instrument("clean","control")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("   let start=total;let mut crossed=false;",
         """   let mut u18_markers=0_u64;let mut u18_admitted=0_u64;
   let mut u18_gate_pass=0_u64;let mut u18_gate_stop=0_u64;
   let mut u18_search_stop=0_u64;let mut u18_terminal=0_u64;
   let start=total;let mut crossed=false;"""),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if ev.process==1{
     let next=w.process(1).unwrap().pc;
     match ev.pc{
      417=>u18_markers+=1,
      549=>u18_admitted+=1,
      2193=>{if next==549{u18_gate_pass+=1;}else{assert_eq!(next,save_gate);u18_gate_stop+=1;}},
      1575|1614=>{if next==1906{u18_search_stop+=1;}},
      1650=>{if next==1651{
       u18_terminal+=1;
       println!("R24NU18 TERMINAL arm={arm} stream={stream} advance={advance} epoch={epoch} counter308={:?} count315={:?} phase300={:?} phase301={:?} phase302={:?} phase324={:?} phase325={:?} query_end={:?}",w.cell(308),w.cell(315),w.cell(300),w.cell(301),w.cell(302),w.cell(324),w.cell(325),w.cell(304));
      }},
      _=>{}
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   println!("R24NU18 TRACE arm={arm} stream={stream} advance={advance} epoch={epoch} markers={u18_markers} admitted={u18_admitted} gate_pass={u18_gate_pass} gate_stop={u18_gate_stop} search_stop={u18_search_stop} terminal={u18_terminal} counter308={:?} count315={:?} query_end={:?}",w.cell(308),w.cell(315),w.cell(304));
   if training{sunk+=total-start;"""),
    ]))

def read(path):
    trace,term={},{}
    for line in Path(path).read_text().splitlines():
        if not line.startswith(("R24NU18 TRACE ","R24NU18 TERMINAL ")): continue
        x=u6.BASE.previous.base.fields(line)
        k=(*u6.BASE.previous.base.key(x),int(x["epoch"]))
        d=trace if line.startswith("R24NU18 TRACE ") else term
        assert k not in d
        d[k]={f:v for f,v in x.items() if f not in ("arm","stream","advance","epoch")}
    return trace,term

def audit(path,case,reference):
    assert case in CASES
    with contextlib.redirect_stdout(io.StringIO()):
        if case=="correlated": u17.audit(path,"control")
        else: u10.audit(path,"clean","control")
    assert t.load(path)==t.load(reference),"observer changed original behavior or costs"
    for load in (u6.exposures,u10.publications):
        assert load(path)==load(reference)
    rows,lives,queries,other,decisions,markers=t.load(path)
    trace,term=read(path)
    assert trace.keys()=={(*k,e) for k,rr in rows.items() for e in rr}
    assert len(trace)==2304
    terminal_rows=[]
    for k,z in sorted(trace.items()):
        x=rows[k[:3]][k[3]]
        assert int(z["markers"])==int(x["markers"])
        assert int(z["terminal"])==int(k in term)
        # The terminal status must be attributable to the native path,
        # not to the host observer or a resource-gate refusal.
        assert int(z["terminal"])==int(x["status"]=="3"),(k,z,x)
        if k in term:
            terminal_rows.append({"key":k,"trace":z,"terminal":term[k],
                                  "status":x["status"],"restored":x["restored"],
                                  "queries":len(queries.get(k,[]))})
    print(json.dumps({"status":"NATIVE_TERMINATION_CENSUS_NOT_EXHAUSTION_PROOF",
                      "case":case,"terminal_requests":len(term),"rows":terminal_rows},indent=2))

def compare(correlated,clean):
    a,b=map(t.load,(correlated,clean))
    at,ap=read(correlated)
    bt,bp=read(clean)
    assert at.keys()==bt.keys()
    keys={k for k,z in u10.publications(correlated).items() if z["provenance"] and k[-1]==27}
    assert len(keys)==8
    pairs=[]
    for k in sorted(keys):
        kk=(*k[:3],30)
        assert kk in ap
        assert a[0][k[:3]][30]["status"]=="3"
        # Expose the counter values without treating any count as a
        # proof of coverage of the 9,331 mathematical recipes.
        pairs.append({"key":kk,"correlated":{"trace":at[kk],"terminal":ap[kk],
                                            "row":a[0][k[:3]][30]},
                      "clean":{"trace":bt[kk],"terminal":bp.get(kk),
                               "row":b[0][k[:3]][30]}})
    print(json.dumps({"status":"TERMINATION_PROVENANCE_ONLY_NOT_MATCHED_CAUSAL_EFFECT",
                      "pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE | audit LOG CASE FROZEN | compare CORRELATED CLEAN")
