"""R24N-C prospective full native continuation pilot on disposable R24k fixture."""
import json
import sys
from pathlib import Path
import r24m_cost_estimate as base
ENTRY=Path("cl0/crates/world/tests/cl1b_c39_r22c_native_multislot_memory.rs")
PATCHES=[
  [
    "  assert_eq!(code.len(),2259);\n  let mut w=World::with_strict_capacity(768,2560,3328)",
    "  assert_eq!(code.len(),2259);\n  // Keep resource/settlement state live. All arms use fixed 2M budget.\n  code[2231]=Op::Const{dst:1,value:2_000_000,next:2232};\n  // Stop a successful restore at a unique, paid marker, then re-run\n  // the current resource gate for the still-unexecuted candidate.\n  let restored=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:2242});\n  let mismatch=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:2242});\n  let feedback_bad=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:1906});\n  let restore=r24n_continuation::append_restore(&mut code,arm,restored,2242,mismatch,feedback_bad);\n  code[2241]=Op::Write{address:3,value:0,next:restore};\n  // Native cap refusal only; preserve slot validity last. Ensure enough\n  // actual credit for the bounded save before starting it.\n  let save_begin=code.len();\n  let save=r24n_continuation::append_save(&mut code,1906);\n  let save_end=code.len();\n  let no_save=r24n_continuation::write_const(&mut code,r24n_continuation::VALID,0,1906);\n  let b=r24n_continuation::emit(&mut code,Op::Branch{test:2,nonzero:no_save,zero:save});\n  let cmp=r24n_continuation::emit(&mut code,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});\n  let limit=r24n_continuation::emit(&mut code,Op::Const{dst:1,value:10_000,next:cmp});\n  let save_gate=r24n_continuation::emit(&mut code,Op::SenseOwnCredits{dst:0,next:limit});\n  code[2193]=Op::Branch{test:2,nonzero:save_gate,zero:549};\n  // Retention ablation also invalidates at epoch entry, before cache lookup.\n  let entry_zero=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:497});\n  let invalidate=r24n_continuation::write_const(&mut code,r24n_continuation::VALID,0,entry_zero);\n  let preserve=r24n_continuation::emit(&mut code,Op::Write{address:3,value:0,next:entry_zero});\n  let preserve_read=r24n_continuation::emit(&mut code,Op::Read{dst:0,address:3,next:preserve});\n  let preserve_addr=r24n_continuation::emit(&mut code,Op::Const{dst:3,value:r24n_continuation::VALID,next:preserve_read});\n  code[2224]=Op::Const{dst:0,value:0,next:if arm==2{invalidate}else{preserve_addr}};\n  // Same graph/capacity all arms. Larger than historical R24M due to slot and code.\n  assert!(code.len()<4096);\n  let mut w=World::with_strict_capacity(1024,4096,5120)"
  ],
  [
    " for arm in 0..3{",
    " for arm in 0_u8..3{"
  ],
  [
    "let mut estimate_updates=0_u64;",
    "let mut estimate_updates=0_u64;let mut saved_slot=0_u64;let mut restored_slot=0_u64;let mut mismatch_slot=0_u64;let mut feedback_mismatch_slot=0_u64;let mut marker_count=0_u64;let mut restored_ordinal=0_i64;let mut replay_queries=0_u64;let mut restoring=false;let mut slot_writes=std::collections::BTreeSet::new();"
  ],
  [
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}",
    "     if ev.pc==2193&&w.process(1).unwrap().pc==save_gate{crossed=true;}\n     if ev.pc==417{marker_count+=1;}\n     if w.process(1).unwrap().pc==restore{restoring=true;}\n     if ev.pc==restored{\n      assert_eq!(arm,1);assert!(restoring);assert_eq!(restored_slot,0);\n      restored_slot+=1;restoring=false;restored_ordinal=w.cell(315).unwrap()+1;\n      assert!(restored_ordinal>=1);\n      assert_eq!(w.cell(304),Some(2096+4*queries.len() as i64));\n     }\n     if ev.pc==mismatch{assert!(restoring);mismatch_slot+=1;restoring=false;assert!(queries.is_empty());}\n     if ev.pc==feedback_bad{assert!(restoring);feedback_mismatch_slot+=1;restoring=false;}\n     if ev.pc==2242{restoring=false;}"
  ],
  [
    "     if ev.process==1&&*k==64{",
    "     if ev.process==1&&(r24n_continuation::SLOT..r24n_continuation::SLOT+r24n_continuation::SLOT_CELLS).contains(k){\n      assert!(crossed&&(save_begin..save_end).contains(&ev.pc));\n      assert!(slot_writes.insert(*k),\"duplicate slot save write\");\n     }\n     if ev.process==1&&*k==r24n_continuation::VALID&&*v==1{\n      if (save_begin..save_end).contains(&ev.pc){\n       assert!(crossed);assert_eq!(slot_writes.len(),r24n_continuation::SLOT_CELLS as usize);\n       saved_slot+=1;assert_eq!(saved_slot,1);\n      }else{\n       // A native preservation write is not a new publication.\n       assert!(!crossed&&slot_writes.is_empty());\n       assert!(ev.pc==preserve||restoring,\"unexpected valid-bit write at PC {}\",ev.pc);\n      }\n     }\n     if ev.process==1&&*k==64{if restoring{replay_queries+=1;}"
  ],
  [
    "R24M SALE arm={arm}",
    "R24N SALE arm={arm} saved={saved_slot} restored={restored_slot} mismatch={mismatch_slot} feedback_mismatch={feedback_mismatch_slot} markers={marker_count} restored_ordinal={restored_ordinal} replay_queries={replay_queries}"
  ],
  [
    "R24M CENSORED arm={arm}",
    "R24N CENSORED arm={arm}"
  ],
  [
    "R24M FULL arm={arm}",
    "R24N FULL arm={arm}"
  ],
  [
    "R24M LIFE arm={arm}",
    "R24N LIFE arm={arm}"
  ]
]
def instrument():
    base.instrument()
    s=base.SOURCE.read_text()
    for a,b in PATCHES:
        assert s.count(a)==1
        s=s.replace(a,b,1)
    base.SOURCE.write_text(s)
    t=ENTRY.read_text()
    assert 'mod r24n_continuation;' not in t
    ENTRY.write_text(t+'\n#[path="c39_multislot/r24n_continuation.rs"]\nmod r24n_continuation;\n')
def audit(path):
    lines=Path(path).read_text().splitlines()
    lives=[base.fields(x) for x in lines if x.startswith("R24N LIFE ")]
    full=[base.fields(x) for x in lines if x.startswith("R24N FULL ")]
    rows=[base.fields(x) for x in lines if x.startswith("R24N SALE ")]
    lost=[base.fields(x) for x in lines if x.startswith("R24N CENSORED ")]
    expected={(a,s,p) for a in range(3) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==12 and {base.key(x) for x in lives}=={base.key(x) for x in full}==expected
    fm={base.key(x):x for x in full}
    for life in lives:
        k=base.key(life)
        n=lambda f:int(life[f])
        rr=[x for x in rows if base.key(x)==k]
        cc=[x for x in lost if base.key(x)==k]
        assert len(rr)+len(cc)==n("attempted")
        assert len(cc)==n("stranded")
        assert n("attempted")+int(fm[k]["unserved"])==16
        assert n("sales")==n("correct_sales")==sum(x["sold"]=="true" for x in rr)
        assert n("refusals")==sum(x["sold"]=="false" for x in rr)
        assert n("seller_steps")+n("buyer_steps")==n("world_spent")
        for x in rr:
            assert base.opt(x["budget"]) in (None,2000000)
            assert int(x["restored"]) in (0,1) and int(x["saved"]) in (0,1)
            if k[0]!=1:
                assert all(int(x[f])==0 for f in ("restored","mismatch","feedback_mismatch","replay_queries"))
            if int(x["restored"]):
                assert int(x["restored_ordinal"])>=1
            if int(x["saved"]) or int(x["feedback_mismatch"]):
                assert x["sold"]=="false"
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
