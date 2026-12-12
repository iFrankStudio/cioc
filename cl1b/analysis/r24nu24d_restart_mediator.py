"""U24d: one external spent-retry successor ablation after an endogenous scope commit."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu24b_positive_only_policy as b
import r24nu6_restart as u6
import r24nu10_provisional as u10
import r24nt_factorial as t

MODES=("restart","refuse")
KEY=(6,0,0)

def instrument(mode):
    assert mode in MODES
    b.instrument("enabled")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("  'life:",
         """  let mut u24d_scope_seen=false;let mut u24d_used=false;
  'life:"""),
        ("let mut u23d_exhausted=false;",
         "let mut u24d_patched=false;let mut u24d_blocked=false;let mut u23d_exhausted=false;"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     if let EventKind::CellWritten{key,value}=&ev.kind{
      if *key==4232&&*value==1{u24d_scope_seen=true;}
     }
     if u24d_scope_seen&&!u24d_used&&w.process(1).unwrap().pc==spent_bad{
      assert_eq!(decision_read.map(|x|x.1),Some(1));
      assert_eq!(w.cell(3100),Some(0));assert_eq!(w.cell(3101),Some(0));
      assert_eq!(w.cell(3104),Some(1));
      assert!(matches!(&w.process(1).unwrap().code.nodes[spent_bad],Op::Const{dst:0,value:0,next} if *next==restart_mark));
      let dest=if "__MODE__"=="refuse"{1906}else{restart_mark};
      let inventory=w.total_compute_inventory();let units=w.occupied_units();
      w.intervene(Intervention::PatchEdge{process:1,node:spent_bad,next:dest}).unwrap();
      assert_eq!(w.total_compute_inventory(),inventory);assert_eq!(w.occupied_units(),units);
      u24d_patched=true;u24d_used=true;u24d_blocked=dest==1906;
      println!("U24D EXPOSE epoch={epoch} prefix={} credits={} blocked={}",queries.len(),w.process(1).unwrap().credits,u24d_blocked as u8);
     }
     if ev.pc==spent_bad&&u24d_patched{
      assert_eq!(w.process(1).unwrap().pc,if u24d_blocked{1906}else{restart_mark});
      let inventory=w.total_compute_inventory();let units=w.occupied_units();
      w.intervene(Intervention::PatchEdge{process:1,node:spent_bad,next:restart_mark}).unwrap();
      assert_eq!(w.total_compute_inventory(),inventory);assert_eq!(w.occupied_units(),units);
      u24d_patched=false;
      println!("U24D RETURN epoch={epoch} blocked={}",u24d_blocked as u8);
     }
    }""".replace("__MODE__",mode)),
        ("assert_eq!(w.process(1).unwrap().pc,restart_mark);u10_exposed=true;",
         "assert_eq!(w.process(1).unwrap().pc,if u24d_blocked{1906}else{restart_mark});u10_exposed=!u24d_blocked;"),
        ("   if training{sunk+=total-start;",
         """   assert!(!u24d_patched);
   if training{sunk+=total-start;""")
    ]))

def events(log):
    out={"EXPOSE":[],"RETURN":[]}
    for line in Path(log).read_text().splitlines():
        if line.startswith("U24D "):
            _,tag,*fields=line.split()
            out[tag].append({k:int(v) for k,v in (s.split("=",1) for s in fields)})
    return out

def audit(mode,log,reference,baseline):
    assert mode in MODES
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        b.audit("enabled",log,reference,baseline)
    arm=json.loads(buf.getvalue())
    ev=events(log)
    assert len(ev["EXPOSE"])==len(ev["RETURN"])==1
    x,y=ev["EXPOSE"][0],ev["RETURN"][0]
    assert x["epoch"]==y["epoch"] and x["blocked"]==y["blocked"]==int(mode=="refuse")
    assert any(r["epoch"]<x["epoch"] and r["scope"]==1 for r in arm["events"]["MARK"])
    data=t.load(log);r=data[0][KEY][x["epoch"]]
    assert int(r["terminal_conflict"])==1 and int(r["deferred"])==0
    if mode=="refuse":
        assert r["sold"]=="false" and int(r["saved"])==0
        assert len(data[2].get((*KEY,x["epoch"]),[]))==x["prefix"]
    print(json.dumps({"status":"SPENT_RETRY_EDGE_INTERVENTION_ARM","mode":mode,
        "events":ev,"policy":arm,"exposure_row":r},indent=2))

def paired(restart,refuse,reference):
    a,z=map(t.load,(restart,refuse))
    x,y=events(restart)["EXPOSE"][0],events(refuse)["EXPOSE"][0]
    e=x["epoch"];assert {k:v for k,v in x.items() if k!="blocked"}=={k:v for k,v in y.items() if k!="blocked"}
    assert (x["blocked"],y["blocked"])==(0,1)
    ar,br=a[0][KEY],z[0][KEY];kk=(*KEY,e)
    for i in sorted(set(ar)|set(br)):
        if i>=e:break
        assert ar.get(i)==br.get(i)
        for k in (2,4):assert a[k].get((*KEY,i))==z[k].get((*KEY,i))
    for load in (u6.exposures,u10.publications):
        aa,bb=load(restart),load(refuse)
        assert {k:v for k,v in aa.items() if k[:3]==KEY and k[3]<e}=={k:v for k,v in bb.items() if k[:3]==KEY and k[3]<e}
    assert a[4][kk]==z[4][kk]
    assert a[2][kk][:x["prefix"]]==z[2][kk] and len(z[2][kk])==x["prefix"]
    frozen=t.load(reference)
    assert a==frozen,"sham restart must reproduce U24b enabled accounting"
    for load in (u6.exposures,u10.publications):
        assert load(restart)==load(reference)
    def metrics(d):
        return {"sales":[i for i,r in sorted(d[0][KEY].items()) if r["sold"]=="true"],
            "life":{k:int(d[1][KEY][k]) for k in ("world_spent","seller_net","correct_sales","stranded")},
            "exposure":t.behavior(d[0][KEY][e])}
    am,bm=metrics(a),metrics(z)
    print(json.dumps({"status":"MATCHED_RESTART_MEDIATOR_ABLATION_NOT_GENERALIZATION",
        "exposure":e,"matched_prefix":True,"sham_exact":True,
        "restart":am,"refuse":bm,"restart_minus_refuse":{k:am["life"][k]-bm["life"][k] for k in am["life"]}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument(*args)
    elif cmd=="audit":audit(*args)
    elif cmd=="paired":paired(*args)
    else:raise SystemExit("instrument MODE | audit MODE LOG U17_LOG U23DA_LOG | paired RESTART REFUSE U24B_ENABLED")
