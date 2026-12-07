"""R24N-D: demand horizon and retain-on-training-mismatch pilot.
Disposable transform of the verified R24N-C fixture. No host checkpoint.
"""
import json
import subprocess
import sys
from pathlib import Path
import r24nc_native_continuation as previous
BASE="b15d33de6a181ec5703c8149688e163b14c3f019"
HELPER=Path("cl0/crates/world/tests/c39_multislot/r24n_continuation.rs")
PATCHES=[
  [
    " for arm in 0_u8..3{",
    " for arm in 0_u8..4{"
  ],
  [
    " let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3]];",
    " let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,3,2,3]];"
  ],
  [
    "let customers=16_u64;",
    "let customers=demand.len() as u64;assert_eq!(customers,22);"
  ],
  [
    "assert_eq!(arm,1);assert!(restoring);",
    "assert!(arm==1||arm==3);assert!(restoring);"
  ],
  [
    "R24N SALE arm=",
    "R24ND SALE arm="
  ],
  [
    "R24N CENSORED arm=",
    "R24ND CENSORED arm="
  ],
  [
    "R24N FULL arm=",
    "R24ND FULL arm="
  ],
  [
    "R24N LIFE arm=",
    "R24ND LIFE arm="
  ],
  [
    "if ev.pc==mismatch{assert!(restoring);mismatch_slot+=1;restoring=false;assert!(queries.is_empty());}",
    "if ev.pc==mismatch{assert!(restoring);mismatch_slot+=1;restoring=false;assert!(queries.is_empty());assert_eq!(w.cell(r24n_continuation::VALID),Some(i64::from(arm==3)));}"
  ]
]
HELPER_PATCHES=[
  [
    "    assert!(arm<3);\n    let bad_training=write_const(code,VALID,0,training_bad);",
    "    assert!(arm<4);\n    // Equal-length paid mismatch path. Arm 3 keeps the slot on a different\n    // training context; all other arms clear it. Feedback mismatch still clears.\n    let mismatch_write=emit(code,Op::Write{address:3,value:0,next:training_bad});\n    let mismatch_value=emit(code,if arm==3{Op::Read{dst:0,address:3,next:mismatch_write}}\n        else{Op::Const{dst:0,value:0,next:mismatch_write}});\n    let bad_training=emit(code,Op::Const{dst:3,value:VALID,next:mismatch_value});"
  ]
]
def change(s,patches):
    for a,b in patches:
        assert s.count(a)==1
        s=s.replace(a,b,1)
    return s
def instrument():
    for p in [HELPER,previous.base.SOURCE,previous.ENTRY]:
        assert p.read_text()==subprocess.check_output(["git","show",BASE+":"+p.as_posix()],text=True)
    previous.instrument()
    p=previous.base.SOURCE
    p.write_text(change(p.read_text(),PATCHES))
    HELPER.write_text(change(HELPER.read_text(),HELPER_PATCHES))
def audit(path):
    lines=Path(path).read_text().splitlines()
    parse=previous.base.fields
    key=previous.base.key
    lives=[parse(x) for x in lines if x.startswith("R24ND LIFE ")]
    full=[parse(x) for x in lines if x.startswith("R24ND FULL ")]
    rows=[parse(x) for x in lines if x.startswith("R24ND SALE ")]
    lost=[parse(x) for x in lines if x.startswith("R24ND CENSORED ")]
    expected={(a,s,p) for a in range(4) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==16 and {key(x) for x in lives}=={key(x) for x in full}==expected
    fm={key(x):x for x in full}
    summary=[]
    for life in lives:
        k=key(life)
        n=lambda f:int(life[f])
        rr=sorted((x for x in rows if key(x)==k),key=lambda x:int(x["epoch"]))
        cc=[x for x in lost if key(x)==k]
        assert len(rr)+len(cc)==n("attempted")
        assert len(cc)==n("stranded")
        assert sorted(int(x["epoch"]) for x in rr+cc)==list(range(n("attempted")))
        assert n("attempted")+int(fm[k]["unserved"])==22
        assert n("sales")==n("correct_sales")==sum(x["sold"]=="true" for x in rr)
        assert n("refusals")==sum(x["sold"]=="false" for x in rr)
        assert n("seller_steps")+n("buyer_steps")==n("world_spent")
        assert n("sales")+n("refusals")+n("stranded")==n("attempted")
        for x in rr:
            assert previous.base.opt(x["budget"]) in (None,2000000)
            assert int(x["restored"]) in (0,1) and int(x["saved"]) in (0,1)
            if k[0] in (0,2):
                assert all(int(x[f])==0 for f in ("restored","mismatch","feedback_mismatch","replay_queries"))
            if int(x["restored"]): assert int(x["restored_ordinal"])>=1
            if int(x["saved"]) or int(x["feedback_mismatch"]): assert x["sold"]=="false"
        hard=[x for x in rr if x["target"]=="1"]
        first=next((int(x["epoch"]) for x in hard if x["sold"]=="true"),None)
        summary.append({"key":k,"planned":22,"hard_planned":10,"hard_correct_sales":sum(x["sold"]=="true" for x in hard),"first_hard_sale_epoch":first,"restores":sum(int(x["restored"]) for x in rr),"full_adjusted_world_saving":int(fm[k]["full_adjusted_world_saving"]),"seller_net":n("seller_net"),"world_spent":n("world_spent"),"sales":n("sales"),"unarrived":int(fm[k]["unserved"]),"stranded":n("stranded")})
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","summary":summary,"lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
