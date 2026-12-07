"""R24M: paid cold-cost estimate revision; exact frozen R24k fixture transformation."""
import json
import subprocess
import sys
from pathlib import Path
SOURCE=Path("cl0/crates/world/tests/c39_multislot/r24k.rs")
FROZEN="57b2de2bcd218954fb96d926172e118bb26fcfe2"
PATCHES=[
  [
    " let policy=0_i64;\n  let mut code=actor();",
    " for arm in 0..3{\n let policy=0_i64;\n  let mut code=actor();"
  ],
  [
    "  assert_eq!(code.len(),2215);\n  let mut w=",
    "  assert_eq!(code.len(),2215);\n  code[496]=Op::SenseOwnCredits{dst:0,next:2215};\n  code[2189]=Op::Const{dst:3,value:3001,next:2225};\n  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2243};}\n  code.extend([\n   Op::Const{dst:3,value:10_000,next:2216},\n   Op::LessThan{dst:0,lhs:0,rhs:3,next:2217},\n   Op::Branch{test:0,nonzero:1906,zero:2218},\n   Op::Const{dst:3,value:3001,next:2219},\n   Op::Const{dst:0,value:0,next:2220},\n   Op::Write{address:3,value:0,next:2221},\n   Op::Const{dst:3,value:3002,next:2222},\n   if arm==2{Op::Const{dst:0,value:2_000_000,next:2223}}else{Op::Read{dst:0,address:3,next:2223}},\n   Op::Write{address:3,value:0,next:2224},\n   Op::Const{dst:0,value:0,next:497},\n   Op::Read{dst:0,address:3,next:2226},\n   Op::Branch{test:0,nonzero:2242,zero:2227},\n   Op::SenseOwnCredits{dst:0,next:2228},\n   Op::Const{dst:3,value:3000,next:2229},\n   Op::Write{address:3,value:0,next:2230},\n   Op::Const{dst:3,value:3002,next:2231},\n   if arm==0{Op::Const{dst:1,value:2_000_000,next:2232}}else{Op::Read{dst:1,address:3,next:2232}},\n   Op::Sub{dst:0,lhs:0,rhs:1,next:2233},\n   Op::Const{dst:1,value:400_000,next:2234},\n   Op::LessThan{dst:2,lhs:0,rhs:1,next:2235},\n   Op::Branch{test:2,nonzero:2236,zero:2237},\n   Op::Const{dst:0,value:400_000,next:2237},\n   Op::Const{dst:3,value:345,next:2238},\n   Op::Write{address:3,value:0,next:2239},\n   Op::Const{dst:3,value:3001,next:2240},\n   Op::Const{dst:0,value:1,next:2241},\n   Op::Write{address:3,value:0,next:2242},\n   Op::SenseOwnCredits{dst:0,next:2190},\n   Op::Const{dst:3,value:65,next:2244},\n   Op::Read{dst:0,address:3,next:2245},\n   Op::Const{dst:1,value:1,next:2246},\n   Op::Sub{dst:0,lhs:0,rhs:1,next:2247},\n   Op::Branch{test:0,nonzero:2184,zero:2248},\n   Op::Const{dst:3,value:3001,next:2249},\n   Op::Read{dst:0,address:3,next:2250},\n   Op::Branch{test:0,nonzero:2251,zero:2184},\n   Op::SenseOwnCredits{dst:0,next:2252},\n   Op::Const{dst:3,value:3000,next:2253},\n   Op::Read{dst:1,address:3,next:2254},\n   Op::Sub{dst:0,lhs:1,rhs:0,next:2255},\n   Op::Const{dst:1,value:400_000,next:2256},\n   Op::Add{dst:0,lhs:0,rhs:1,next:2257},\n   Op::Const{dst:3,value:3002,next:2258},\n   Op::Write{address:3,value:0,next:2184},\n  ]);\n  assert_eq!(code.len(),2259);\n  let mut w="
  ],
  [
    "(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy)",
    "(345,400_000),(346,0),(347,policy),(3000,0),(3001,0),(3002,2_000_000)"
  ],
  [
    "let start=total;let mut crossed=false;",
    "let start=total;let mut crossed=false;let mut first_sense=None;let mut finish_sense=None;let mut used_budget=None;let mut estimate_updates=0_u64;"
  ],
  [
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}",
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}\n     if ev.pc==2227{assert!(first_sense.is_none());assert_eq!(advances-prev_advances,upfront as u64);first_sense=Some(w.process(1).unwrap().credits);}\n     if ev.pc==2231{assert!(used_budget.is_none());used_budget=Some(w.process(1).unwrap().registers[1]);}\n     if ev.pc==2251{assert!(status==Some(1)&&first_sense.is_some());finish_sense=Some(w.process(1).unwrap().credits);}"
  ],
  [
    "     if ev.process==1&&*k==345{assert_eq!(policy,2);assert!(!training);assert!(transfers>0);assert_eq!(*v,1_000_000);reserve_activations+=1;assert_eq!(reserve_activations,1);}",
    "     if ev.process==1&&*k==345{assert_eq!(ev.pc,2238);assert_eq!(*v,400_000_i64.max(first_sense.unwrap() as i64-used_budget.unwrap()));}\n     if ev.process==1&&*k==3000{assert_eq!(ev.pc,2229);assert_eq!(*v,first_sense.unwrap() as i64);}\n     if ev.process==1&&*k==3001{assert!(ev.pc==2220||ev.pc==2241);}\n     if ev.process==1&&*k==3002{if ev.pc==2258{assert_eq!(*v,(first_sense.unwrap()-finish_sense.unwrap()) as i64+400_000);estimate_updates+=1;assert_eq!(estimate_updates,1);}else{assert_eq!(ev.pc,2223);if arm==2{assert_eq!(*v,2_000_000);}}}"
  ],
  [
    "R24K CENSORED stream=",
    "R24M CENSORED arm={arm} stream="
  ],
  [
    "R24K SALE stream=",
    "R24M SALE arm={arm} budget={used_budget:?} start_sense={first_sense:?} finish_sense={finish_sense:?} updates={estimate_updates} estimate={} stream="
  ],
  [
    "cold[index],w.process(1).unwrap().credits);",
    "w.cell(3002).unwrap(),cold[index],w.process(1).unwrap().credits);"
  ],
  [
    "R24K FULL stream=",
    "R24M FULL arm={arm} stream="
  ],
  [
    "R24K LIFE stream=",
    "R24M LIFE arm={arm} stream="
  ],
  [
    " }\n }\n }\n}\n\n",
    " }\n }\n }\n }\n}\n\n"
  ]
]

def instrument():
    s=subprocess.check_output(["git","show",FROZEN+":"+SOURCE.as_posix()],text=True)
    assert SOURCE.read_text()==s
    for a,b in PATCHES:
        assert s.count(a)==1
        s=s.replace(a,b,1)
    SOURCE.write_text(s)

def fields(line):
    return dict(x.split("=",1) for x in line.split()[2:] if "=" in x)
def key(x):
    return tuple(int(x[k]) for k in ("arm","stream","advance"))
def opt(x):
    return None if x=="None" else int(x[5:-1])
def audit(path):
    lines=Path(path).read_text().splitlines()
    lives=[fields(x) for x in lines if x.startswith("R24M LIFE ")]
    full=[fields(x) for x in lines if x.startswith("R24M FULL ")]
    rows=[fields(x) for x in lines if x.startswith("R24M SALE ")]
    lost=[fields(x) for x in lines if x.startswith("R24M CENSORED ")]
    expected={(a,s,p) for a in range(3) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==len(expected)==12
    assert {key(x) for x in lives}=={key(x) for x in full}==expected
    fmap={key(x):x for x in full}
    for life in lives:
        k=key(life)
        a=k[0]
        n=lambda f:int(life[f])
        completed=sorted((x for x in rows if key(x)==k),key=lambda x:int(x["epoch"]))
        censored=[x for x in lost if key(x)==k]
        assert len(completed)+len(censored)==n("attempted")
        assert len(censored)==n("stranded")
        assert n("sales")==n("correct_sales")==sum(x["sold"]=="true" for x in completed)
        assert n("refusals")==sum(x["sold"]=="false" for x in completed)
        assert n("attempted")+int(fmap[k]["unserved"])==16
        assert n("seller_steps")+n("buyer_steps")==n("world_spent")
        assert n("sales")+n("refusals")+n("stranded")==n("attempted")
        prior=2000000
        for x in completed:
            budget=opt(x["budget"])
            start=opt(x["start_sense"])
            finish=opt(x["finish_sense"])
            if budget is not None:
                assert budget==(prior if a==1 else 2000000)
            expected_update=int(x["sold"]=="true" and start is not None)
            assert int(x["updates"])==expected_update
            if expected_update:
                assert finish is not None
                assert int(x["estimate"])==start-finish+400000
            else:
                assert finish is None
                assert int(x["estimate"])==(2000000 if a==2 else prior)
            prior=int(x["estimate"])
    print(json.dumps({"status":"ACCOUNTING_AND_NATIVE_COST_UPDATE_ONLY","lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
