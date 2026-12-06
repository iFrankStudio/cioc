"""Prospective R24L engineering pilot in a disposable checkout.
Frozen R24k world, seller/buyer task fixture and accounting assertions retained.
Only declared paid guard changes; no host decision or resource injection.
"""
import json
import subprocess
import sys
from pathlib import Path

SOURCE=Path("cl0/crates/world/tests/c39_multislot/r24k.rs")
FROZEN="ccde6746d8925e4fdae0028c636008389827ff1a"
PATCHES=[
  [
    " let policy=0_i64;\n  let mut code=actor();",
    " for (arm,candidate_floor,entry_floor) in [(0,0_i64,0_i64),(1,50_000,0),(2,400_000,0),(3,400_000,10_000)]{\n let policy=0_i64;\n let mut code=actor();"
  ],
  [
    "  assert_eq!(code.len(),2215);\n  let mut w=",
    "  assert_eq!(code.len(),2215);\n  // Same paid entry guard topology in every arm. r0 and r3 are\n  // overwritten at original PC496/497, so successful continuation\n  // preserves original live registers. No future payment is sensed.\n  code[496]=Op::SenseOwnCredits{dst:0,next:2215};\n  code.extend([\n   Op::Const{dst:3,value:entry_floor,next:2216},\n   Op::LessThan{dst:0,lhs:0,rhs:3,next:2217},\n   Op::Branch{test:0,nonzero:1906,zero:2218},\n   Op::Const{dst:0,value:0,next:497},\n  ]);\n  assert_eq!(code.len(),2219);\n  let mut w="
  ],
  [
    "(345,if policy==1{1_000_000}else{0})",
    "(345,candidate_floor)"
  ],
  [
    "let mut lost_advances=0_u64;",
    "let mut lost_advances=0_u64;let mut entry_refusals=0_u64;"
  ],
  [
    "let start=total;let mut crossed=false;",
    "let start=total;let mut crossed=false;let mut entry_crossed=false;"
  ],
  [
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}",
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}\n     if ev.pc==2217&&w.process(1).unwrap().pc==1906{entry_crossed=true;}"
  ],
  [
    "    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}",
    "    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}\n    if entry_crossed{assert!(!crossed);assert_eq!(status,Some(4));entry_refusals+=1;}"
  ],
  [
    "R24K CENSORED stream=",
    "R24L CENSORED arm={arm} stream="
  ],
  [
    "R24K SALE stream=",
    "R24L SALE arm={arm} entry_refusal={entry_crossed} candidate_refusal={crossed} stream="
  ],
  [
    "R24K FULL stream=",
    "R24L FULL arm={arm} stream="
  ],
  [
    "R24K LIFE stream=",
    "R24L LIFE arm={arm} candidate_floor={candidate_floor} entry_floor={entry_floor} entry_refusals={entry_refusals} stream="
  ],
  [
    " }\n }\n }\n}\n\n",
    " }\n }\n }\n }\n}\n\n"
  ]
]

def instrument():
    source=subprocess.check_output(["git","show",FROZEN+":"+SOURCE.as_posix()],text=True)
    assert SOURCE.read_text()==source
    for a,b in PATCHES:
        assert source.count(a)==1
        source=source.replace(a,b,1)
    SOURCE.write_text(source)

def parse(line):
    # Cold-array words have spaces; only key=value tokens are used here.
    return dict(x.split("=",1) for x in line.split()[2:] if "=" in x)

def key(x):
    return tuple(int(x[k]) for k in ("arm","stream","advance"))

def audit(path):
    lines=Path(path).read_text().splitlines()
    lives=[parse(x) for x in lines if x.startswith("R24L LIFE ")]
    full=[parse(x) for x in lines if x.startswith("R24L FULL ")]
    sales=[parse(x) for x in lines if x.startswith("R24L SALE ")]
    censored=[parse(x) for x in lines if x.startswith("R24L CENSORED ")]
    expected={(a,s,p) for a in range(4) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==len(expected)==16
    assert {key(x) for x in lives}=={key(x) for x in full}==expected
    fmap={key(x):x for x in full}
    for x in lives:
        k=key(x)
        arm=k[0]
        n=lambda f:int(x[f])
        assert (n("candidate_floor"),n("entry_floor"))==[(0,0),(50000,0),(400000,0),(400000,10000)][arm]
        rows=[y for y in sales if key(y)==k]
        lost=[y for y in censored if key(y)==k]
        assert len(rows)+len(lost)==n("attempted")
        assert len(lost)==n("stranded")
        assert len({int(y["epoch"]) for y in rows+lost})==n("attempted")
        assert n("sales")==n("correct_sales")==sum(y["sold"]=="true" for y in rows)
        assert n("refusals")==sum(y["sold"]=="false" for y in rows)
        assert n("entry_refusals")==sum(y["entry_refusal"]=="true" for y in rows)
        assert n("reserve_yields")==sum(y["candidate_refusal"]=="true" for y in rows)
        assert n("attempted")+int(fmap[k]["unserved"])==16
        assert n("seller_steps")+n("buyer_steps")==n("world_spent")
        assert n("sales")+n("refusals")+n("stranded")==n("attempted")
        assert n("wakes")==n("deposits")-n("stranded")==n("draws")==len(rows)
        for y in rows:
            if y["entry_refusal"]=="true" or y["candidate_refusal"]=="true":
                assert y["sold"]=="false"
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","lives":lives,"full":full,"requests":sales,"censored":censored},indent=2))

if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
