"""U21c: actual paid pass capture, one prespecified treated life."""
import json
import sys
from pathlib import Path
import r24nu17_correlated_agreement as u17
import r24nu6_restart as u6
import r24nu10_provisional as u10
import r24nt_factorial as t

# Generated graph is appended to the materialized helper, not the frozen source.
RUST = r"""
const U21_READY:i64=4022;
const U21_ACTIVE:i64=4023;
const U21_COUNT:i64=4020;
const U21_OVERFLOW:i64=4021;
const U21_BASE:i64=4032;
const U21_CAP:i64=96;

pub fn u21_init(c:&mut Vec<Op>,next:usize)->usize {
    let active=write_const(c,U21_ACTIVE,1,next);
    let commit=write_const(c,U21_READY,1,active);
    let head=emit(c,Op::Halt);
    let b=emit(c,Op::Branch{test:2,nonzero:head,zero:commit});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:1,rhs:3,next:b});
    let end=emit(c,Op::Const{dst:3,value:U21_BASE+2*U21_CAP,next:cmp});
    let inc=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:end});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc});
    c[head]=Op::Write{address:1,value:0,next:one};
    let ptr=emit(c,Op::Const{dst:1,value:U21_BASE,next:head});
    let zero=emit(c,Op::Const{dst:0,value:0,next:ptr});
    let overflow=write_const(c,U21_OVERFLOW,0,zero);
    let count=write_const(c,U21_COUNT,0,overflow);
    write_const(c,U21_READY,0,count)
}

pub fn u21_hook(c:&mut Vec<Op>){
    assert!(matches!(&c[623],Op::Branch{test:0,nonzero:651,zero:624}));
    let old=c[623].clone();
    let branch=emit(c,old);
    let read=emit(c,Op::Read{dst:0,address:3,next:branch});
    let resume=emit(c,Op::Const{dst:3,value:300,next:read});
    let count_write=emit(c,Op::Write{address:3,value:0,next:resume});
    let count_addr=emit(c,Op::Const{dst:3,value:U21_COUNT,next:count_write});
    let inc_count=emit(c,Op::Add{dst:0,lhs:0,rhs:3,next:count_addr});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc_count});
    let version_write=emit(c,Op::Write{address:1,value:2,next:one});
    let version_read=emit(c,Op::Read{dst:2,address:3,next:version_write});
    let version_addr=emit(c,Op::Const{dst:3,value:304,next:version_read});
    let inc_addr=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:version_addr});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc_addr});
    let id_write=emit(c,Op::Write{address:1,value:2,next:one});
    let id_read=emit(c,Op::Read{dst:2,address:3,next:id_write});
    let id_addr=emit(c,Op::Const{dst:3,value:4000,next:id_read});
    let offset=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:id_addr});
    let base=emit(c,Op::Const{dst:3,value:U21_BASE,next:offset});
    let addr=emit(c,Op::Add{dst:1,lhs:0,rhs:0,next:base});
    let count_read=emit(c,Op::Read{dst:0,address:3,next:addr});
    let count_addr=emit(c,Op::Const{dst:3,value:U21_COUNT,next:count_read});
    let id_store=emit(c,Op::Write{address:3,value:0,next:count_addr});
    let mut enc=emit(c,Op::Const{dst:3,value:4000,next:id_store});
    for i in (0..5).rev(){
        let add=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:enc});
        let rd=emit(c,Op::Read{dst:1,address:3,next:add});
        let a=emit(c,Op::Const{dst:3,value:400+i,next:rd});
        let mut scale=a;
        for _ in 0..3{scale=emit(c,Op::Add{dst:0,lhs:0,rhs:0,next:scale});}
        let b=emit(c,Op::Branch{test:2,nonzero:scale,zero:enc});
        let cmp=emit(c,Op::LessThan{dst:2,lhs:2,rhs:1,next:b});
        let idx=emit(c,Op::Const{dst:2,value:i,next:cmp});
        let length=emit(c,Op::Read{dst:1,address:3,next:idx});
        enc=emit(c,Op::Const{dst:3,value:310,next:length});
    }
    let encode=emit(c,Op::Const{dst:0,value:1,next:enc});
    let overflow=write_const(c,U21_OVERFLOW,1,resume);
    let b=emit(c,Op::Branch{test:2,nonzero:encode,zero:overflow});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let cap=emit(c,Op::Const{dst:1,value:U21_CAP,next:cmp});
    let rd=emit(c,Op::Read{dst:0,address:3,next:cap});
    let check=emit(c,Op::Const{dst:3,value:U21_COUNT,next:rd});
    let ready=emit(c,Op::Branch{test:0,nonzero:check,zero:resume});
    let rd=emit(c,Op::Read{dst:0,address:3,next:ready});
    let ready_addr=emit(c,Op::Const{dst:3,value:U21_READY,next:rd});
    let active=emit(c,Op::Branch{test:0,nonzero:ready_addr,zero:resume});
    let rd=emit(c,Op::Read{dst:0,address:3,next:active});
    c[623]=Op::Const{dst:3,value:U21_ACTIVE,next:rd};
}
"""

def instrument():
    u17.instrument("control")
    h=u6.BASE.HELPER
    h.write_text(h.read_text()+"\n"+RUST)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("let restart_mark=if arm==6||arm==8{r24n_continuation::write_const(&mut code,3106,1,2242)}else{2242};",
         """let u21_treated=arm==6&&stream==0&&advance==0;
  let u21_restart=if u21_treated{r24n_continuation::u21_init(&mut code,2242)}else{2242};
  let restart_mark=if arm==6||arm==8{r24n_continuation::write_const(&mut code,3106,1,u21_restart)}else{2242};"""),
        ("let entry_zero=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,0,reset_zero);",
         """let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4023,0,reset_zero)}else{reset_zero};
  let entry_zero=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,0,reset_zero);"""),
        ("  let u10_pcs:Vec<usize>",
         """  if u21_treated{r24n_continuation::u21_hook(&mut code);assert!(code.len()<=3165+700);}
  let u10_pcs:Vec<usize>"""),
        ("   let start=total;let mut crossed=false;",
         """   let mut u21_passes:Vec<(i64,i64)>=Vec::new();
   let mut u21_cells=w.used_cells();let mut u21_units=w.occupied_units();
   let start=total;let mut crossed=false;"""),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated{
     u21_cells=u21_cells.max(w.used_cells());u21_units=u21_units.max(w.occupied_units());
     if ev.process==1&&ev.pc==623&&w.cell(4023)==Some(1)&&w.cell(4022)==Some(1){
      let n=w.cell(310).unwrap();assert!((0..=5).contains(&n));
      let mut packed=1_i64;
      for i in 0..n{let d=w.cell(400+i).unwrap();assert!((0..=5).contains(&d));packed=8*packed+d;}
      u21_passes.push((packed,w.cell(304).unwrap()));
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   if u21_treated{
    u21_cells=u21_cells.max(w.used_cells());u21_units=u21_units.max(w.occupied_units());
    assert!(u21_cells<=1024&&u21_units<=5120);
    if u10_exposed{
     let ready=w.cell(4022)==Some(1)&&w.cell(4023)==Some(1);
     let count=w.cell(4020).unwrap_or(0);
     let overflow=w.cell(4021)==Some(1);
     if ready{
      assert!((0..=96).contains(&count));
      assert!((count as usize)<=u21_passes.len());
      for i in 0..count{
       assert_eq!((w.cell(4032+2*i).unwrap(),w.cell(4033+2*i).unwrap()),u21_passes[i as usize]);
      }
      if overflow{assert_eq!(count,96);assert!(u21_passes.len()>96);}
     }
     let distinct:u64=u21_passes.iter().map(|x|x.0).collect::<std::collections::BTreeSet<_>>().len() as u64;
     println!("U21C CAPTURE epoch={epoch} ready={ready} count={count} passes={} distinct={distinct} overflow={overflow} peak_cells={u21_cells} peak_units={u21_units} nodes={}",u21_passes.len(),w.process(1).unwrap().code.nodes.len());
    }
   }
   if training{sunk+=total-start;"""),
    ]))

def audit(path, reference):
    actual, frozen = t.load(path), t.load(reference)
    assert actual[1].keys()==frozen[1].keys()
    treated=(6,0,0)
    for k in actual[1]:
        if k==treated: continue
        for i in (0,1,3,5):
            assert actual[i][k]==frozen[i][k],(k,i)
        for e in actual[0][k]:
            for i in (2,4):
                assert actual[i].get((*k,e))==frozen[i].get((*k,e)),(k,e,i)
    for load in (u6.exposures,u10.publications):
        a,b=load(path),load(reference)
        assert {k:v for k,v in a.items() if k[:3]!=treated}=={k:v for k,v in b.items() if k[:3]!=treated}
    life=actual[1][treated]
    assert int(life["sales"])==int(life["correct_sales"])
    assert int(life["seller_steps"])+int(life["buyer_steps"])==int(life["world_spent"])
    full=[x for x in actual[3][treated] if "unserved" in x]
    assert len(full)==1
    assert int(life["attempted"])+int(full[0]["unserved"])==64
    records=[]
    for line in Path(path).read_text().splitlines():
        if line.startswith("U21C CAPTURE "):
            x=dict(kv.split("=",1) for kv in line.split()[2:])
            for key in ("epoch","count","passes","distinct","peak_cells","peak_units","nodes"):
                x[key]=int(x[key])
            x["uncommitted"]=x["passes"]-x["count"] if x["ready"]=="true" else None
            x["duplicate_passes"]=x["passes"]-x["distinct"]
            records.append(x)
    assert records,"no restart capture observed"
    assert any(int(x["count"])>0 and x["ready"]=="true" for x in records),"no committed capture"
    assert len({x["epoch"] for x in records})==len(records)
    print(json.dumps({"status":"NATIVE_PASS_CAPTURE_PILOT_NOT_CLOSURE","records":records,
                      "treated_life":treated,"untreated_lives":len(actual[1])-1,
                      "life_delta":{f:int(life[f])-int(frozen[1][treated][f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument()
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument | audit LOG FROZEN")
