"""U24a: causal consumption of the request-local terminal scope in existing policy."""
import json
import sys
from pathlib import Path
import r24nu23da_terminal_scope as da
import r24nu6_restart as u6
import r24nu10_provisional as u10
import r24nt_factorial as t

MODES=("legacy","scoped","masked")
KEY=(6,0,0)

def instrument(mode):
    assert mode in MODES
    da.instrument()
    p=u6.BASE.previous.base.SOURCE
    patch=r"""
  if u21_treated{
   assert!(matches!(&code[1651],Op::Const{dst:3,value:r24n_continuation::ACTIVE,next} if *next==active_read));
   assert!(matches!(&code[active_read],Op::Read{dst:0,address:3,next} if *next==mark_branch));
   if "__MODE__"!="legacy"{
    code[1651]=Op::Const{dst:3,value:4232,next:active_read};
   }
   if "__MODE__"=="masked"{
    code[active_read]=Op::Const{dst:0,value:0,next:mark_branch};
   }
  }
""".replace("__MODE__",mode)
    p.write_text(u6.BASE.change(p.read_text(),[
        ("  let u10_pcs:Vec<usize>",patch+"  let u10_pcs:Vec<usize>"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     if ev.pc==1651{
      let legacy=w.cell(3103).unwrap_or(0);
      let scope=w.cell(4232).unwrap_or(0);
      let expected=match "__MODE__"{"legacy"=>legacy,"scoped"=>scope,"masked"=>0,_=>unreachable!()};
      println!("U24A GATE epoch={epoch} legacy={legacy} scope={scope} expected={expected}");
     }
     if ev.pc==mark_terminal{
      println!("U24A MARK epoch={epoch} scope={}",w.cell(4232).unwrap_or(0));
     }
     if ev.pc==paused_pc{
      println!("U24A PAUSE epoch={epoch}");
     }
    }""".replace("__MODE__",mode))
    ]))

def audit(mode,log,reference,baseline):
    assert mode in MODES
    a,b=t.load(log),t.load(reference)
    assert a[1].keys()==b[1].keys()
    for k in a[1]:
        if k==KEY:continue
        for i in (0,1,3,5):
            assert a[i][k]==b[i][k],(k,i)
        for e in a[0][k]:
            for i in (2,4):
                assert a[i].get((*k,e))==b[i].get((*k,e)),(k,e,i)
    for load in (u6.exposures,u10.publications):
        x,y=load(log),load(reference)
        assert {k:v for k,v in x.items() if k[:3]!=KEY}=={k:v for k,v in y.items() if k[:3]!=KEY}
    if mode=="legacy":
        assert a==t.load(baseline)
        for load in (u6.exposures,u10.publications):
            assert load(log)==load(baseline)
        def summaries(path):
            return [l for l in Path(path).read_text().splitlines()
                    if l.startswith(("U21C ","U21E ","U22A ","U23B ","U23C ","U23DA "))]
        assert summaries(log)==summaries(baseline)
    events={"GATE":[],"MARK":[],"PAUSE":[]};scope=[];resources=[]
    for line in Path(log).read_text().splitlines():
        if line.startswith("U24A "):
            _,tag,*fields=line.split()
            events[tag].append({k:int(v) for k,v in (s.split("=",1) for s in fields)})
        elif line.startswith("U23DA SCOPE "):
            scope.append({k:int(v) for k,v in (s.split("=",1) for s in line.split()[2:])})
        elif line.startswith("U22A RESOURCE "):
            resources.append({k:int(v) for k,v in (s.split("=",1) for s in line.split()[2:])})
    assert resources
    peaks={k:max(r[k] for r in resources) for k in ("peak_cells","peak_units","nodes")}
    assert peaks["peak_cells"]<=949 and peaks["peak_units"]<=5120 and peaks["nodes"]<=3865
    gates={r["epoch"]:r for r in events["GATE"]}
    assert len(gates)==len(events["GATE"])
    marks={r["epoch"] for r in events["MARK"]}
    assert marks=={e for e,r in gates.items() if r["expected"]!=0}
    if mode=="scoped":
        assert all(r["scope"]==1 for r in events["MARK"])
    if mode=="masked":assert not marks
    old=t.load(baseline)[1][KEY];new=a[1][KEY]
    assert int(new["sales"])==int(new["correct_sales"])
    assert int(new["world_spent"])==int(new["seller_steps"])+int(new["buyer_steps"])
    print(json.dumps({"status":"SCOPED_TERMINAL_POLICY_PILOT_NOT_EVOLUTION",
        "mode":mode,"events":events,"scope_commits":scope,"peak":peaks,
        "positive_gate_exposures":sum(r["scope"]==1 for r in events["GATE"]),
        "life_delta_vs_u23da":{f:int(new[f])-int(old[f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument(*args)
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument MODE | audit MODE LOG U17_LOG U23DA_LOG")
