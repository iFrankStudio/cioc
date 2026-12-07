"""R24N-I: bounded pause after a revalidated terminal search failure."""
import json
import sys
from pathlib import Path
import r24nh_feedback_revalidation as prior
PATCHES=[
  [
    " for arm in 0_u8..6{",
    " for arm in 0_u8..7{"
  ],
  [
    "assert!(arm==1||arm==3||arm==4||arm==5);",
    "assert!(arm==1||arm==3||arm==4||arm==5||arm==6);"
  ],
  [
    "Some(i64::from(arm==3||arm==4||arm==5))",
    "Some(i64::from(arm==3||arm==4||arm==5||arm==6))"
  ],
  [
    "if arm==4||arm==5{Op::LessThan",
    "if arm==4||arm==5||arm==6{Op::LessThan"
  ],
  [
    "assert!(arm==4||arm==5);",
    "assert!(arm==4||arm==5||arm==6);"
  ],
  [
    "(arm==5&&valid==1)",
    "((arm==5||arm==6)&&valid==1)"
  ],
  [
    "let fault_epoch=if persistent_fault{index==1&&epoch>=fault_start}else{epoch==fault_start};",
    "let fault_epoch=index==1&&epoch>=fault_start&&(!recovering_fault||epoch<16);"
  ],
  [
    " let persistent_fault=match std::env::var(\"R24NH_FAULT\").unwrap().as_str(){\"transient\"=>false,\"persistent\"=>true,_=>panic!(\"bad fault mode\")};",
    " let recovering_fault=match std::env::var(\"R24NI_FAULT\").unwrap().as_str(){\"persistent\"=>false,\"recovering\"=>true,_=>panic!(\"bad fault mode\")};"
  ],
  [
    "let mut deferred=0_u64;",
    "let mut deferred=0_u64;let mut paused=0_u64;let mut terminal_marked=0_u64;"
  ],
  [
    "  let restored=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:2242});",
    "  // Once per matched status3, permit one paid, fully revalidated pause.\n  // The flag is consumed, so the next matching request can search again.\n  let paused_pc=r24n_continuation::write_const(&mut code,r24n_continuation::TERMINAL,0,1906);\n  let pause_branch=r24n_continuation::emit(&mut code,Op::Branch{test:0,nonzero:paused_pc,zero:2242});\n  let pause_read=r24n_continuation::emit(&mut code,if arm==6{Op::Read{dst:0,address:3,next:pause_branch}}else{Op::Const{dst:0,value:0,next:pause_branch}});\n  let pause_addr=r24n_continuation::emit(&mut code,Op::Const{dst:3,value:r24n_continuation::TERMINAL,next:pause_read});\n  let restored=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,1,pause_addr);\n  // Mark only a genuine native status3 after a successful same-epoch restore.\n  let terminal_value=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:3,next:1652});\n  let mark_terminal=r24n_continuation::write_const(&mut code,r24n_continuation::TERMINAL,1,terminal_value);\n  let mark_branch=r24n_continuation::emit(&mut code,Op::Branch{test:0,nonzero:mark_terminal,zero:terminal_value});\n  let active_read=r24n_continuation::emit(&mut code,Op::Read{dst:0,address:3,next:mark_branch});\n  code[1651]=Op::Const{dst:3,value:r24n_continuation::ACTIVE,next:active_read};"
  ],
  [
    "  let entry_zero=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:497});",
    "  let reset_zero=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:497});\n  let entry_zero=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,0,reset_zero);"
  ],
  [
    "     if ev.pc==417{marker_count+=1;}",
    "     if ev.pc==paused_pc{assert_eq!(arm,6);assert_eq!(restored_slot,1);assert_eq!(w.cell(r24n_continuation::TERMINAL),Some(1));paused+=1;assert_eq!(paused,1);}\n     if ev.pc==mark_terminal{assert_eq!(restored_slot,1);terminal_marked+=1;assert_eq!(terminal_marked,1);}\n     if ev.pc==417{marker_count+=1;}"
  ],
  [
    "R24NH SALE arm={arm} status={}",
    "R24NI SALE arm={arm} status={} paused={paused} terminal_marked={terminal_marked}"
  ],
  [
    "R24NH CENSORED arm=",
    "R24NI CENSORED arm="
  ],
  [
    "R24NH FULL arm=",
    "R24NI FULL arm="
  ],
  [
    "R24NH LIFE arm=",
    "R24NI LIFE arm="
  ]
]
HELPER_PATCHES=[
  [
    "pub const RETRY: i64 = 3101;",
    "pub const RETRY: i64 = 3101;\npub const TERMINAL: i64 = 3102;\npub const ACTIVE: i64 = 3103;"
  ],
  [
    "assert!(arm<6);",
    "assert!(arm<7);"
  ],
  [
    "if arm==3||arm==4||arm==5{Op::Read",
    "if arm==3||arm==4||arm==5||arm==6{Op::Read"
  ],
  [
    "if arm==5{Op::Read",
    "if arm==5||arm==6{Op::Read"
  ],
  [
    "let mut save=write_const(code,RETRY,0,published);",
    "let terminal_reset=write_const(code,TERMINAL,0,published);\n    let mut save=write_const(code,RETRY,0,terminal_reset);"
  ]
]
def instrument():
    prior.instrument()
    d=prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    p.write_text(d.change(p.read_text(),PATCHES))
    p=d.HELPER
    p.write_text(d.change(p.read_text(),HELPER_PATCHES))
def audit(path, mode):
    lines=Path(path).read_text().splitlines()
    parse=prior.prior.prior.prior.prior.previous.base.fields
    key=prior.prior.prior.prior.prior.previous.base.key
    lives=[parse(x) for x in lines if x.startswith("R24NI LIFE ")]
    full=[parse(x) for x in lines if x.startswith("R24NI FULL ")]
    rows=[parse(x) for x in lines if x.startswith("R24NI SALE ")]
    lost=[parse(x) for x in lines if x.startswith("R24NI CENSORED ")]
    expected={(a,s,p) for a in range(7) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==28 and {key(x) for x in lives}=={key(x) for x in full}==expected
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
            assert prior.prior.prior.prior.prior.previous.base.opt(x["budget"]) in (None,2000000)
            assert all(int(x[f]) in (0,1) for f in ("saved","restored","kept"))
            if k[0] in (0,2):
                assert all(int(x[f])==0 for f in ("restored","mismatch","feedback_mismatch","replay_queries"))
            if int(x["restored"]): assert int(x["restored_ordinal"])>=1
            if int(x["saved"]) or int(x["feedback_mismatch"]): assert x["sold"]=="false"
            assert int(x["status"]) in (-1,1,2,3,4)
            assert (int(x["status"])==1)==(x["sold"]=="true")
            assert int(x["deferred"]) in (0,1)
            if int(x["deferred"]):
                assert k[0] in (5,6) and int(x["feedback_mismatch"])==1 and int(x["restored"])==0 and int(x["saved"])==0
            if int(x["feedback_mismatch"]): assert int(x["restored"])==0
            designated=x["target"]=="1" and int(x["epoch"])>=(6 if k[1]==0 else 5) and (mode=="persistent" or int(x["epoch"])<16)
            assert x["fault_epoch"]==str(designated).lower()
            assert int(x["noisy"]) in (0,1)
            if int(x["noisy"]): assert designated and x["target"]=="1"
            assert int(x["paused"]) in (0,1) and int(x["terminal_marked"]) in (0,1)
            if int(x["paused"]): assert k[0]==6 and int(x["restored"])==1 and int(x["status"])==4 and int(x["saved"])==0 and int(x["markers"])==1
            if int(x["terminal_marked"]): assert int(x["status"])==3 and int(x["restored"])==1
            if int(x["kept"]):
                assert k[0] in (4,5,6) and x["sold"]=="false" and int(x["saved"])==0
                assert int(x["kept_depth"])>int(x["rejected_depth"])
            else: assert int(x["kept_depth"])==int(x["rejected_depth"])==0
        hard=[x for x in rr if x["target"]=="1"]
        summary.append({"key":k,"planned":22,"hard_planned":10,"hard_sales":sum(x["sold"]=="true" for x in hard),"sales":n("sales"),"kept":sum(int(x["kept"]) for x in rr),"paused":sum(int(x["paused"]) for x in rr),"terminal_marked":sum(int(x["terminal_marked"]) for x in rr),"deferred":sum(int(x["deferred"]) for x in rr),"feedback_mismatches":sum(int(x["feedback_mismatch"]) for x in rr),"noisy_responses":sum(int(x["noisy"]) for x in rr),"seller_net":n("seller_net"),"world_spent":n("world_spent"),"full_adjusted_world_saving":int(fm[k]["full_adjusted_world_saving"]),"stranded":n("stranded"),"unarrived":int(fm[k]["unserved"])})
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","summary":summary,"lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))


if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==4 and sys.argv[1]=="audit" and sys.argv[3] in ("persistent","recovering"): audit(sys.argv[2],sys.argv[3])
    else: raise SystemExit("usage: instrument | audit LOG MODE")
