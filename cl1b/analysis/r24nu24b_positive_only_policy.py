"""U24b: exposure-preserving positive-only ablation of terminal scope."""
import json
import sys
from pathlib import Path
import r24nu23da_terminal_scope as da
import r24nu6_restart as u6
import r24nu10_provisional as u10
import r24nt_factorial as t

MODES=("enabled","masked")
KEY=(6,0,0)

def instrument(mode):
    assert mode in MODES
    da.instrument()
    p=u6.BASE.previous.base.SOURCE
    patch=r"""
  if u21_treated{
   assert!(matches!(&code[1651],Op::Const{dst:3,value:r24n_continuation::ACTIVE,next} if *next==active_read));
   let old=code[1651].clone();
   let fallback=r24n_continuation::emit(&mut code,old);
   let positive=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:__VALUE__,next:mark_branch});
   let choose=r24n_continuation::emit(&mut code,Op::Branch{test:0,nonzero:positive,zero:fallback});
   let read_scope=r24n_continuation::emit(&mut code,Op::Read{dst:0,address:3,next:choose});
   code[1651]=Op::Const{dst:3,value:4232,next:read_scope};
   assert!(code.len()<=3865);
  }
""".replace("__VALUE__","1" if mode=="enabled" else "0")
    p.write_text(u6.BASE.change(p.read_text(),[
        ("  let u10_pcs:Vec<usize>",patch+"  let u10_pcs:Vec<usize>"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     if ev.pc==1651{
      let legacy=w.cell(3103).unwrap_or(0);
      let scope=w.cell(4232).unwrap_or(0);
      let expected=if scope==1{__VALUE__}else{legacy};
      println!("U24B GATE epoch={epoch} legacy={legacy} scope={scope} expected={expected}");
     }
     if ev.pc==mark_terminal{
      println!("U24B MARK epoch={epoch} scope={}",w.cell(4232).unwrap_or(0));
     }
     if ev.pc==paused_pc{
      println!("U24B PAUSE epoch={epoch}");
     }
    }""".replace("__VALUE__","1" if mode=="enabled" else "0"))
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
    events={"GATE":[],"MARK":[],"PAUSE":[]};scope=[];resources=[]
    for line in Path(log).read_text().splitlines():
        if line.startswith("U24B "):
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
    positives=[r for r in events["GATE"] if r["scope"]==1]
    assert all(any(s["epoch"]==r["epoch"] for s in scope) for r in positives)
    old=t.load(baseline)[1][KEY];new=a[1][KEY]
    assert int(new["sales"])==int(new["correct_sales"])
    assert int(new["world_spent"])==int(new["seller_steps"])+int(new["buyer_steps"])
    print(json.dumps({"status":"POSITIVE_ONLY_SCOPE_ABLATION_ARM",
        "mode":mode,"events":events,"scope_commits":scope,"peak":peaks,
        "positive_gate_exposures":len(positives),
        "life_delta_vs_u23da":{f:int(new[f])-int(old[f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

def paired(enabled,masked):
    a,b=(json.loads(Path(p).read_text()) for p in (enabled,masked))
    assert a["mode"]=="enabled" and b["mode"]=="masked"
    first=lambda r:next((g["epoch"] for g in r["events"]["GATE"] if g["scope"]==1),None)
    x,y=first(a),first(b)
    if x is None or y is None:
        print(json.dumps({"status":"UNEXPOSED_POSITIVE_CONTRAST","first":[x,y]},indent=2))
        return
    assert x==y
    def prefix(r):
        return {tag:[z for z in rows if z["epoch"]<x] for tag,rows in r["events"].items()}
    assert prefix(a)==prefix(b)
    assert [s for s in a["scope_commits"] if s["epoch"]<=x]==[s for s in b["scope_commits"] if s["epoch"]<=x]
    assert any(r["epoch"]==x and r["scope"]==1 for r in a["events"]["MARK"])
    assert not any(r["epoch"]==x for r in b["events"]["MARK"])
    def downstream(r):return [z for z in r["events"]["PAUSE"] if z["epoch"]>x]
    delta={k:a["life_delta_vs_u23da"][k]-b["life_delta_vs_u23da"][k] for k in a["life_delta_vs_u23da"]}
    print(json.dumps({"status":"EXPOSED_PROXIMAL_CAUSAL_CONSUMPTION",
        "first_positive":x,"matched_prepositive":True,"enabled_mark":1,"masked_mark":0,
        "downstream_pauses":{"enabled":downstream(a),"masked":downstream(b)},
        "enabled_minus_masked":delta},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument(*args)
    elif cmd=="audit":audit(*args)
    elif cmd=="paired":paired(*args)
    else:raise SystemExit("instrument MODE | audit MODE LOG U17_LOG U23DA_LOG | paired ENABLED MASKED")
