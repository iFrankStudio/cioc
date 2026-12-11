"""U4: paid promotion of the current replay prefix, without restart.
Both variants still refuse. The only difference is the pointer value."""
import json
import sys
from pathlib import Path
import r24nt_factorial as t
import r24nu2_matched_future as u

CASES=("baseline","clean27","move27")
MODES=("sham","promote")
VARIANT="01"

def instrument(case,mode):
    assert case in CASES and mode in MODES
    if case=="baseline": t.instrument("return24",VARIANT)
    else: u.instrument(case,VARIANT)
    d=t.s.r.l.prior.prior.prior.prior.prior.prior
    h=d.HELPER
    old="let check=compare_range(code,b+3,slot_for(b+3),1,replay,bad_feedback);"
    value="b+4" if mode=="promote" else "QUERIES"
    new=f"""// A failed comparison follows an actual paid query. Retain only
        // its current-request prefix length, never the stale checkpoint PC.
        let failed=if affected{{write_const(code,QUERY_END,{value},bad_feedback)}}else{{bad_feedback}};
        let check=compare_range(code,b+3,slot_for(b+3),1,replay,failed);"""
    h.write_text(d.change(h.read_text(),[(old,new)]))
    p=d.previous.base.SOURCE
    expected="2096+4*queries.len() as i64" if mode=="promote" else "2096"
    marker=f"""if affected{{
       let ptr=w.cell(304).unwrap();assert_eq!(ptr,{expected});
       assert!(!queries.is_empty()&&queries.len()<=16);
       println!("R24NU4 PREFIX arm={{arm}} stream={{stream}} advance={{advance}} epoch={{epoch}} ptr={{ptr}} queries={{}}",queries.len());
      }}"""
    p.write_text(d.change(p.read_text(),[("if ev.pc==feedback_bad{assert!(restoring);",
                                          "if ev.pc==feedback_bad{"+marker+"assert!(restoring);")]))

def audit(path,case,mode):
    assert case in CASES and mode in MODES
    if case=="baseline": t.audit(path,"return24",VARIANT)
    else: u.audit(path,case,VARIANT)
    rows,lives,queries,other,decisions,markers=t.load(path)
    base=t.s.r.l.prior.prior.prior.prior.prior.prior.previous.base
    actual={}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU4 PREFIX "): continue
        x=base.fields(line);k=(*base.key(x),int(x["epoch"]))
        assert k not in actual and k[0] in (6,8)
        count=int(x["queries"])
        assert 0<count<=16 and count==len(queries[k])
        assert int(x["ptr"])==2096+(4*count if mode=="promote" else 0)
        actual[k]=count
    expected={(*k,e) for k,rr in rows.items() if k[0] in (6,8) for e,x in rr.items() if int(x["feedback_mismatch"])}
    assert set(actual)==expected and actual
    print(json.dumps({"status":"PAID_PREFIX_POINTER_ONLY_NOT_RESTART","case":case,"mode":mode,
                      "conflicts":len(actual),"queries":sum(actual.values())}))

def compare(folder,reference,case):
    assert case in CASES
    old=t.load(reference)
    a,b=[t.load(Path(folder)/f"r24nu4-{case}-{m}"/"native.log") for m in MODES]
    # Same paid path, same refusal behavior. No difference in subsequent
    # execution, resource accounting, or query/decision trace is accepted.
    assert a==b,"pointer promotion changed behavior before restart"
    rr,ll,qq,oo,dd,mm=a
    ar,al,aq,ao,ad,am=old
    assert ll.keys()==al.keys() and dd==ad and mm==am
    summary=[]
    for k in ll:
        assert rr[k].keys()==ar[k].keys()
        if k[0] not in (6,8):
            assert rr[k]==ar[k] and ll[k]==al[k] and oo[k]==ao[k]
        extra=0
        for e,x in sorted(rr[k].items()):
            y=ar[k][e]
            assert t.behavior(x)==t.behavior(y)
            assert qq.get((*k,e),[])==aq.get((*k,e),[])
            if k[0] in (6,8): extra+=3*int(x["feedback_mismatch"])
            assert int(x["cumulative_world_cost"])-int(y["cumulative_world_cost"])==extra
        assert int(ll[k]["world_spent"])-int(al[k]["world_spent"])==extra
        assert all(ll[k][f]==al[k][f] for f in ("sales","correct_sales","attempted","stranded","refusals"))
        summary.append({"key":k,"paid_extra":extra})
    print(json.dumps({"status":"PAID_PREFIX_GATES_PASS_NOT_RESTART","case":case,"lives":summary},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE MODE | audit LOG CASE MODE | compare FOLDER REFERENCE CASE")
