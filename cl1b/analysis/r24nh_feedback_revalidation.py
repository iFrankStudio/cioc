"""R24N-H: one bounded deferred revalidation vs immediate invalidation."""
import json
import sys
from pathlib import Path
import r24ng_feedback_perturbation as prior
PATCHES=[
  [
    " for arm in 0_u8..5{",
    " for arm in 0_u8..6{"
  ],
  [
    "assert!(arm==1||arm==3||arm==4);assert!(restoring);",
    "assert!(arm==1||arm==3||arm==4||arm==5);assert!(restoring);"
  ],
  [
    "Some(i64::from(arm==3||arm==4))",
    "Some(i64::from(arm==3||arm==4||arm==5))"
  ],
  [
    "if arm==4{Op::LessThan",
    "if arm==4||arm==5{Op::LessThan"
  ],
  [
    "if ev.pc==kept{assert_eq!(arm,4);",
    "if ev.pc==kept{assert!(arm==4||arm==5);"
  ],
  [
    "let fault_epoch=(stream==0&&epoch==6)||(stream==1&&epoch==5);",
    "let fault_start=if stream==0{6}else{5};let fault_epoch=if persistent_fault{index==1&&epoch>=fault_start}else{epoch==fault_start};let mut deferred=0_u64;"
  ],
  [
    "fn c39_r24k_customer_financed_cold_start(){",
    "fn c39_r24k_customer_financed_cold_start(){\n let persistent_fault=match std::env::var(\"R24NH_FAULT\").unwrap().as_str(){\"transient\"=>false,\"persistent\"=>true,_=>panic!(\"bad fault mode\")};"
  ],
  [
    "assert_eq!(w.cell(r24n_continuation::VALID),Some(0));assert_eq!(restored_slot,0);feedback_mismatch_slot+=1;",
    "let valid=w.cell(r24n_continuation::VALID).unwrap();assert!(valid==0||(arm==5&&valid==1));assert_eq!(w.cell(r24n_continuation::RETRY),Some(valid));assert!(slot_writes.is_empty());assert_eq!(restored_slot,0);deferred+=valid as u64;feedback_mismatch_slot+=1;"
  ],
  [
    "R24NF SALE arm={arm} fault_epoch={fault_epoch} noisy={noisy_responses}",
    "R24NH SALE arm={arm} fault_epoch={fault_epoch} noisy={noisy_responses} deferred={deferred}"
  ],
  [
    "R24NF CENSORED arm=",
    "R24NH CENSORED arm="
  ],
  [
    "R24NF FULL arm=",
    "R24NH FULL arm="
  ],
  [
    "R24NF LIFE arm=",
    "R24NH LIFE arm="
  ],
  [
    "assert!(*v==1||*v==4);if *v==1{",
    "assert!(matches!((ev.pc,*v),(809,1)|(812,-1)|(1617,2)|(1653,3)|(1908,4)),\"unexpected native terminal pc={} status={} arm={arm} stream={stream} advance={advance} epoch={epoch}\",ev.pc,*v);if *v==1{"
  ],
  [
    "else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}",
    "else{assert!(matches!(status,Some(-1|2|3|4)));refusals+=1;fallback+=cold[index];}"
  ],
  [
    "R24NH SALE arm={arm}",
    "R24NH SALE arm={arm} status={}"
  ],
  [
    "w.cell(3002).unwrap(),cold[index],w.process(1).unwrap().credits);",
    "status.unwrap(),w.cell(3002).unwrap(),cold[index],w.process(1).unwrap().credits);"
  ]
]
HELPER_PATCHES=[
  [
    "pub const VALID: i64 = 3100;",
    "pub const VALID: i64 = 3100;\npub const RETRY: i64 = 3101;"
  ],
  [
    "assert!(arm<5);",
    "assert!(arm<6);"
  ],
  [
    "if arm==3||arm==4{Op::Read",
    "if arm==3||arm==4||arm==5{Op::Read"
  ],
  [
    "let mut save=write_const(code,VALID,1,next);",
    "let published=write_const(code,VALID,1,next);\n    let mut save=write_const(code,RETRY,0,published);"
  ],
  [
    "let bad_feedback=write_const(code,VALID,0,feedback_bad);\n    let mut restore=success;",
    "// A conflict is always a refusal. Only arm 5 permits one later\n    // independently revalidated attempt; a second conflict discards.\n    let discard=write_const(code,VALID,0,feedback_bad);\n    let discard=write_const(code,RETRY,0,discard);\n    let defer=write_const(code,RETRY,1,feedback_bad);\n    let branch=emit(code,Op::Branch{test:0,nonzero:discard,zero:defer});\n    let read=emit(code,if arm==5{Op::Read{dst:0,address:3,next:branch}}\n        else{Op::Const{dst:0,value:1,next:branch}});\n    let bad_feedback=emit(code,Op::Const{dst:3,value:RETRY,next:read});\n    let mut restore=write_const(code,RETRY,0,success);"
  ]
]
def instrument():
    prior.instrument()
    d=prior.prior.prior.prior
    p=d.previous.base.SOURCE
    p.write_text(d.change(p.read_text(),PATCHES))
    p=d.HELPER
    p.write_text(d.change(p.read_text(),HELPER_PATCHES))
def audit(path, mode):
    lines=Path(path).read_text().splitlines()
    parse=prior.prior.prior.prior.previous.base.fields
    key=prior.prior.prior.prior.previous.base.key
    lives=[parse(x) for x in lines if x.startswith("R24NH LIFE ")]
    full=[parse(x) for x in lines if x.startswith("R24NH FULL ")]
    rows=[parse(x) for x in lines if x.startswith("R24NH SALE ")]
    lost=[parse(x) for x in lines if x.startswith("R24NH CENSORED ")]
    expected={(a,s,p) for a in range(6) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==24 and {key(x) for x in lives}=={key(x) for x in full}==expected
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
            assert prior.prior.prior.prior.previous.base.opt(x["budget"]) in (None,2000000)
            assert all(int(x[f]) in (0,1) for f in ("saved","restored","kept"))
            if k[0] in (0,2):
                assert all(int(x[f])==0 for f in ("restored","mismatch","feedback_mismatch","replay_queries"))
            if int(x["restored"]): assert int(x["restored_ordinal"])>=1
            if int(x["saved"]) or int(x["feedback_mismatch"]): assert x["sold"]=="false"
            assert int(x["status"]) in (-1,1,2,3,4)
            assert (int(x["status"])==1)==(x["sold"]=="true")
            assert int(x["deferred"]) in (0,1)
            if int(x["deferred"]):
                assert k[0]==5 and int(x["feedback_mismatch"])==1 and int(x["restored"])==0 and int(x["saved"])==0
            if int(x["feedback_mismatch"]): assert int(x["restored"])==0
            designated=(int(x["epoch"])==(6 if k[1]==0 else 5)) if mode=="transient" else (x["target"]=="1" and int(x["epoch"])>=(6 if k[1]==0 else 5))
            assert x["fault_epoch"]==str(designated).lower()
            assert int(x["noisy"]) in (0,1)
            if int(x["noisy"]): assert designated and x["target"]=="1"
            if int(x["kept"]):
                assert k[0] in (4,5) and x["sold"]=="false" and int(x["saved"])==0
                assert int(x["kept_depth"])>int(x["rejected_depth"])
            else: assert int(x["kept_depth"])==int(x["rejected_depth"])==0
        hard=[x for x in rr if x["target"]=="1"]
        summary.append({"key":k,"planned":22,"hard_planned":10,"hard_sales":sum(x["sold"]=="true" for x in hard),"sales":n("sales"),"kept":sum(int(x["kept"]) for x in rr),"deferred":sum(int(x["deferred"]) for x in rr),"feedback_mismatches":sum(int(x["feedback_mismatch"]) for x in rr),"noisy_responses":sum(int(x["noisy"]) for x in rr),"seller_net":n("seller_net"),"world_spent":n("world_spent"),"full_adjusted_world_saving":int(fm[k]["full_adjusted_world_saving"]),"stranded":n("stranded"),"unarrived":int(fm[k]["unserved"])})
    if mode=="transient":
        frozen=json.loads(Path("cl1b/results/CL1B-C39-R24NH-INITIAL-RUN.json").read_text())["records"]["transient"]
        actual=[x for x in lines if x.startswith(("R24NH SALE ","R24NH CENSORED ","R24NH FULL ","R24NH LIFE "))]
        import re
        assert sorted(re.sub(r" status=-?\d+","",x.rstrip()) for x in actual)==sorted(frozen),"observer-only retry changed transient outcome"
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","summary":summary,"lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))

if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==4 and sys.argv[1]=="audit" and sys.argv[3] in ("transient","persistent"): audit(sys.argv[2],sys.argv[3])
    else: raise SystemExit("usage: instrument | audit LOG MODE")
