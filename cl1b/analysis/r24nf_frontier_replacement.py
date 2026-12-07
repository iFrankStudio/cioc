"""R24N-F matched bounded replacement policy on interleaved demand."""
import json
import sys
from pathlib import Path
import r24ne_interleaved_order as prior
PATCHES=[
  [
    " for arm in 0_u8..4{",
    " for arm in 0_u8..5{"
  ],
  [
    "assert!(arm==1||arm==3);assert!(restoring);",
    "assert!(arm==1||arm==3||arm==4);assert!(restoring);"
  ],
  [
    "Some(i64::from(arm==3))",
    "Some(i64::from(arm==3||arm==4))"
  ],
  [
    "  let save_end=code.len();",
    "  let save_end=code.len();\n  // Protect a deeper valid frontier from replacement by a shallower one.\n  // Compare actual native count315, not task identity or future demand.\n  let kept=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:1906});\n  let replace_branch=r24n_continuation::emit(&mut code,Op::Branch{test:2,nonzero:kept,zero:save});\n  let deeper=r24n_continuation::emit(&mut code,if arm==4{Op::LessThan{dst:2,lhs:0,rhs:1,next:replace_branch}}else{Op::Const{dst:2,value:0,next:replace_branch}});\n  let old_read=r24n_continuation::emit(&mut code,Op::Read{dst:1,address:3,next:deeper});\n  let old_addr=r24n_continuation::emit(&mut code,Op::Const{dst:3,value:r24n_continuation::slot_for(315),next:old_read});\n  let new_read=r24n_continuation::emit(&mut code,Op::Read{dst:0,address:3,next:old_addr});\n  let new_addr=r24n_continuation::emit(&mut code,Op::Const{dst:3,value:315,next:new_read});\n  let valid_branch=r24n_continuation::emit(&mut code,Op::Branch{test:0,nonzero:new_addr,zero:save});\n  let valid_read=r24n_continuation::emit(&mut code,Op::Read{dst:0,address:3,next:valid_branch});\n  let choose=r24n_continuation::emit(&mut code,Op::Const{dst:3,value:r24n_continuation::VALID,next:valid_read});"
  ],
  [
    "nonzero:no_save,zero:save",
    "nonzero:no_save,zero:choose"
  ],
  [
    "let mut slot_writes=std::collections::BTreeSet::new();",
    "let mut slot_writes=std::collections::BTreeSet::new();let mut kept_slot=0_u64;let mut kept_depth=0_i64;let mut rejected_depth=0_i64;"
  ],
  [
    "     if ev.pc==417{marker_count+=1;}",
    "     if ev.pc==kept{assert_eq!(arm,4);assert!(crossed);assert_eq!(w.cell(r24n_continuation::VALID),Some(1));assert!(slot_writes.is_empty());assert_eq!(kept_slot,0);kept_slot+=1;kept_depth=w.cell(r24n_continuation::slot_for(315)).unwrap();rejected_depth=w.cell(315).unwrap();assert!(kept_depth>rejected_depth);}\n     if ev.pc==417{marker_count+=1;}"
  ],
  [
    "R24ND SALE arm={arm}",
    "R24NF SALE arm={arm} kept={kept_slot} kept_depth={kept_depth} rejected_depth={rejected_depth}"
  ],
  [
    "R24ND CENSORED arm=",
    "R24NF CENSORED arm="
  ],
  [
    "R24ND FULL arm=",
    "R24NF FULL arm="
  ],
  [
    "R24ND LIFE arm=",
    "R24NF LIFE arm="
  ]
]
HELPER_PATCHES=[
  [
    "assert!(arm<4);",
    "assert!(arm<5);"
  ],
  [
    "if arm==3{Op::Read",
    "if arm==3||arm==4{Op::Read"
  ]
]
def instrument():
    prior.instrument()
    d=prior.prior
    p=d.previous.base.SOURCE
    p.write_text(d.change(p.read_text(),PATCHES))
    p=d.HELPER
    p.write_text(d.change(p.read_text(),HELPER_PATCHES))
def audit(path):
    lines=Path(path).read_text().splitlines()
    parse=prior.prior.previous.base.fields
    key=prior.prior.previous.base.key
    lives=[parse(x) for x in lines if x.startswith("R24NF LIFE ")]
    full=[parse(x) for x in lines if x.startswith("R24NF FULL ")]
    rows=[parse(x) for x in lines if x.startswith("R24NF SALE ")]
    lost=[parse(x) for x in lines if x.startswith("R24NF CENSORED ")]
    expected={(a,s,p) for a in range(5) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==20 and {key(x) for x in lives}=={key(x) for x in full}==expected
    fm={key(x):x for x in full}
    streams=[[0,0,0,0,1,0,1,0,1,2,1,0,1,3,1,0,1,2,1,3,1,1],[1,0,0,0,0,1,0,1,0,2,1,0,1,3,1,0,1,2,1,3,1,1]]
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
        assert n("sales")+n("refusals")+n("stranded")==n("attempted")
        assert n("seller_steps")+n("buyer_steps")==n("world_spent")
        for x in rr:
            assert int(x["target"])==streams[k[1]][int(x["epoch"])]
            assert prior.prior.previous.base.opt(x["budget"]) in (None,2000000)
            assert all(int(x[f]) in (0,1) for f in ("saved","restored","kept"))
            if k[0] in (0,2):
                assert all(int(x[f])==0 for f in ("restored","mismatch","feedback_mismatch","replay_queries"))
            if int(x["restored"]): assert int(x["restored_ordinal"])>=1
            if int(x["saved"]) or int(x["feedback_mismatch"]): assert x["sold"]=="false"
            if int(x["kept"]):
                assert k[0]==4 and x["sold"]=="false" and int(x["saved"])==0
                assert int(x["kept_depth"])>int(x["rejected_depth"])
            else: assert int(x["kept_depth"])==int(x["rejected_depth"])==0
        hard=[x for x in rr if x["target"]=="1"]
        summary.append({"key":k,"planned":22,"hard_planned":10,"hard_sales":sum(x["sold"]=="true" for x in hard),"sales":n("sales"),"kept":sum(int(x["kept"]) for x in rr),"seller_net":n("seller_net"),"world_spent":n("world_spent"),"full_adjusted_world_saving":int(fm[k]["full_adjusted_world_saving"]),"stranded":n("stranded"),"unarrived":int(fm[k]["unserved"])})
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","summary":summary,"lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
