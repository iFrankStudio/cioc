"""U14a: observer-only paid-PC census after the U13 provisional-conflict fork."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu13_current_noise_reentry as u13
import r24nu11_provisional_reentry as u11
import r24nu6_restart as u6
import r24nt_factorial as t

def instrument(mode):
    u13.instrument(mode)
    p = u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(), [
        ("  w.load(Process::new(1,code,seller_initial)).unwrap();",
         """  let u14_ops:Vec<String>=code.iter().map(|op|format!("{op:?}")).collect();
  w.load(Process::new(1,code,seller_initial)).unwrap();"""),
        ("   let start=total;let mut crossed=false;",
         """   let mut u14_active=false;let mut u14_prefix=0_u64;let mut u14_buyer=0_u64;
   let mut u14_pcs=std::collections::BTreeMap::<usize,u64>::new();
   let start=total;let mut crossed=false;"""),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if ev.process==1&&ev.pc==provisional_bad{
     assert!(!u14_active);u14_active=true;u14_prefix=total-start-1;
    }
    if u14_active{
     if ev.process==1{*u14_pcs.entry(ev.pc).or_default()+=1;}
     else{u14_buyer+=1;}
    }"""),
        ("   if training{sunk+=total-start;",
         """   assert_eq!(u14_active,u11_exposed);
   if u14_active{
    let seller:u64=u14_pcs.values().sum();
    assert_eq!(u14_prefix+seller+u14_buyer,total-start);
    println!("R24NU14 TRACE arm={arm} stream={stream} advance={advance} epoch={epoch} prefix={u14_prefix} seller={seller} buyer={u14_buyer} total={}",total-start);
    for (pc,n) in u14_pcs{
     println!("R24NU14 PC arm={arm} stream={stream} advance={advance} epoch={epoch} pc={pc} count={n} initial_op={}",u14_ops[pc]);
    }
   }
   if training{sunk+=total-start;"""),
    ]))

def census(path):
    traces, pcs = {}, {}
    for line in Path(path).read_text().splitlines():
        if not line.startswith(("R24NU14 TRACE ", "R24NU14 PC ")):
            continue
        x = u6.BASE.previous.base.fields(line)
        k = (*u6.BASE.previous.base.key(x), int(x["epoch"]))
        if line.startswith("R24NU14 TRACE "):
            assert k not in traces
            traces[k] = {f:int(x[f]) for f in ("prefix","seller","buyer","total")}
        else:
            pc = int(x["pc"])
            d = pcs.setdefault(k,{})
            assert pc not in d and int(x["count"]) > 0
            d[pc] = {"count":int(x["count"]), "initial_op":line.split(" initial_op=",1)[1]}
    assert traces.keys() == pcs.keys() == u11.exposures(path).keys()
    assert len(traces) == 8
    rows,lives,queries,other,decisions,markers = t.load(path)
    for k,z in traces.items():
        assert k[-1] == 30
        assert sum(x["count"] for x in pcs[k].values()) == z["seller"]
        assert z["prefix"] + z["seller"] + z["buyer"] == z["total"]
        assert z["total"] == int(rows[k[:3]][30]["cumulative_world_cost"])-int(rows[k[:3]][29]["cumulative_world_cost"])
    return traces,pcs

def audit(path,mode,reference):
    with contextlib.redirect_stdout(io.StringIO()):
        u13.audit(path,mode)
    assert t.load(path)==t.load(reference), "observer changed frozen U13 behavior/accounting"
    for load in (u6.exposures,u11.exposures,u13.u10.publications):
        assert load(path)==load(reference)
    traces,pcs=census(path)
    print(json.dumps({"status":"OBSERVER_ONLY_REPRODUCTION","mode":mode,"exposures":len(traces),
                      "traces":[{"key":k,**z,"distinct_paid_pcs":len(pcs[k])} for k,z in sorted(traces.items())]},indent=2))

def compare(sham,resume):
    a,ap=census(sham)
    b,bp=census(resume)
    assert a.keys()==b.keys()
    pairs=[]
    for k in sorted(a):
        x,y=a[k],b[k]
        assert x["prefix"]==y["prefix"]
        ds=y["seller"]-x["seller"]
        db=y["buyer"]-x["buyer"]
        dt=y["total"]-x["total"]
        assert ds+db==dt==1932496
        histogram=[]
        for pc in sorted(ap[k].keys()|bp[k].keys()):
            l=ap[k].get(pc,{"count":0,"initial_op":None})
            r=bp[k].get(pc,{"count":0,"initial_op":None})
            delta=r["count"]-l["count"]
            if delta or l["initial_op"]!=r["initial_op"]:
                histogram.append({"pc":pc,"sham":l,"resume":r,"delta":delta})
        assert sum(z["delta"] for z in histogram)==ds
        pairs.append({"key":k,"sham":x,"resume":y,"seller_delta":ds,"buyer_delta":db,
                      "world_delta":dt,"pc_deltas":histogram})
    print(json.dumps({"status":"POST_FORK_NATIVE_PAID_PC_CENSUS_NOT_CAUSAL_DELETION",
                      "pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE FROZEN_LOG | compare SHAM RESUME")
