"""R24N-L: revalidate a terminal frontier without re-executing it."""
import json
import sys
from pathlib import Path
import r24nk_recovery_horizon as k
from r24nk_recovery_horizon import SUFFIX, prior

# Arm8 duplicates arm7 except it reads the sticky history at the pause
# decision. Every request still pays for normal training/feedback validation.
PATCHES=[
    (" for arm in 0_u8..8{"," for arm in 0_u8..9{"),
    ("assert!(arm==1||arm==3||arm==4||arm==5||arm==6||arm==7);","assert!(arm==1||arm==3||arm==4||arm==5||arm==6||arm==7||arm==8);"),
    ("Some(i64::from(arm==3||arm==4||arm==5||arm==6||arm==7))","Some(i64::from(arm==3||arm==4||arm==5||arm==6||arm==7||arm==8))"),
    ("if arm==4||arm==5||arm==6||arm==7{Op::LessThan","if arm==4||arm==5||arm==6||arm==7||arm==8{Op::LessThan"),
    ("assert!(arm==4||arm==5||arm==6||arm==7);","assert!(arm==4||arm==5||arm==6||arm==7||arm==8);"),
    ("((arm==5||arm==6||arm==7)&&valid==1)","((arm==5||arm==6||arm==7||arm==8)&&valid==1)"),
    ("if arm==6||arm==7{Op::Read","if arm==6||arm==7||arm==8{Op::Read"),
    ("value:r24n_continuation::TERMINAL,next:pause_read","value:if arm==8{r24n_continuation::TERMINAL_SEEN}else{r24n_continuation::TERMINAL},next:pause_read"),
    ("if ev.pc==paused_pc{assert!(arm==6||arm==7);assert_eq!(restored_slot,1);assert_eq!(w.cell(r24n_continuation::TERMINAL),Some(1));","if ev.pc==paused_pc{assert!(arm==6||arm==7||arm==8);assert_eq!(restored_slot,1);assert_eq!(w.cell(if arm==8{r24n_continuation::TERMINAL_SEEN}else{r24n_continuation::TERMINAL}),Some(1));"),
    ("if arm==7{assert_eq!(valid,0);}","if arm==7||arm==8{assert_eq!(valid,0);}"),
]
HELPER_PATCHES=[
    ("assert!(arm<8);","assert!(arm<9);"),
    ("if arm==3||arm==4||arm==5||arm==6||arm==7{Op::Read","if arm==3||arm==4||arm==5||arm==6||arm==7||arm==8{Op::Read"),
    ("if arm==5||arm==6||arm==7{Op::Read","if arm==5||arm==6||arm==7||arm==8{Op::Read"),
    ("if arm==7{Op::Read{dst:0,address:3,next:history_branch}}","if arm==7||arm==8{Op::Read{dst:0,address:3,next:history_branch}}"),
]

def instrument():
    k.instrument()
    d=prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    patches=PATCHES+[( "R24NK "+tag+" arm=", "R24NL "+tag+" arm=") for tag in ("SALE","CENSORED","FULL","LIFE")]
    p.write_text(d.change(p.read_text(),patches))
    p=d.HELPER
    p.write_text(d.change(p.read_text(),HELPER_PATCHES))

def audit(path, mode, recovery_epoch=16, extra_cycles=0, flipped_deferral=False, factorial=False, streams_override=None, restart_keys=frozenset()):
    assert isinstance(extra_cycles,int) and 0 <= extra_cycles <= 6
    horizon=46+3*extra_cycles
    assert mode in ('persistent', 'recovering') and 0 <= recovery_epoch <= horizon
    lines=Path(path).read_text().splitlines()
    parse=prior.prior.prior.prior.prior.prior.previous.base.fields
    key=prior.prior.prior.prior.prior.prior.previous.base.key
    lives=[parse(x) for x in lines if x.startswith("R24NL LIFE ")]
    full=[parse(x) for x in lines if x.startswith("R24NL FULL ")]
    rows=[parse(x) for x in lines if x.startswith("R24NL SALE ")]
    lost=[parse(x) for x in lines if x.startswith("R24NL CENSORED ")]
    expected={(a,s,p) for a in range(9) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    assert len(lives)==len(full)==36 and {key(x) for x in lives}=={key(x) for x in full}==expected
    fm={key(x):x for x in full}
    streams=[[0,0,0,0,1,0,1,0,1,2,1,0,1,3,1,0,1,2,1,3,1,1],[1,0,0,0,0,1,0,1,0,2,1,0,1,3,1,0,1,2,1,3,1,1]]
    streams=[s+SUFFIX+[0,0,1]*extra_cycles for s in streams]
    if streams_override is not None:
        assert len(streams_override)==len(streams)
        assert all(sorted(a)==sorted(b) for a,b in zip(streams,streams_override))
        streams=streams_override
    assert all(len(s)==horizon for s in streams)
    summary=[]
    for life in lives:
        k=key(life)
        n=lambda f:int(life[f])
        rr=sorted((x for x in rows if key(x)==k),key=lambda x:int(x["epoch"]))
        cc=[x for x in lost if key(x)==k]
        assert len(rr)+len(cc)==n("attempted")
        assert len(cc)==n("stranded")
        assert sorted(int(x["epoch"]) for x in rr+cc)==list(range(n("attempted")))
        assert n("attempted")+int(fm[k]["unserved"])==horizon
        assert n("sales")==n("correct_sales")==sum(x["sold"]=="true" for x in rr)
        assert n("refusals")==sum(x["sold"]=="false" for x in rr)
        assert n("sales")+n("refusals")+n("stranded")==n("attempted")
        assert n("seller_steps")+n("buyer_steps")==n("world_spent")
        for x in rr:
            assert int(x["target"])==streams[k[1]][int(x["epoch"])]
            assert prior.prior.prior.prior.prior.prior.previous.base.opt(x["budget"]) in (None,2000000)
            assert all(int(x[f]) in (0,1) for f in ("saved","restored","kept"))
            if k[0] in (0,2):
                assert all(int(x[f])==0 for f in ("restored","mismatch","feedback_mismatch","replay_queries"))
            if int(x["restored"]): assert int(x["restored_ordinal"])>=1
            if int(x["saved"]) or (int(x["feedback_mismatch"]) and (*k,int(x["epoch"])) not in restart_keys): assert x["sold"]=="false"
            assert int(x["status"]) in (-1,1,2,3,4)
            assert (int(x["status"])==1)==(x["sold"]=="true")
            assert int(x["deferred"]) in (0,1)
            if int(x["deferred"]):
                assert k[0] in (5,6,7,8) and int(x["feedback_mismatch"])==1 and int(x["restored"])==0 and int(x["saved"])==0
            if int(x["feedback_mismatch"]): assert int(x["restored"])==0
            designated=x["target"]=="1" and int(x["epoch"])>=(6 if k[1]==0 else 5) and (mode=="persistent" or int(x["epoch"])<recovery_epoch)
            assert x["fault_epoch"]==str(designated).lower()
            assert int(x["noisy"]) in (0,1)
            if int(x["noisy"]): assert designated and x["target"]=="1"
            assert int(x["paused"]) in (0,1) and int(x["terminal_marked"]) in (0,1)
            if int(x["paused"]): assert k[0] in (6,7,8) and int(x["restored"])==1 and int(x["status"])==4 and int(x["saved"])==0 and int(x["markers"])==1
            if int(x["terminal_marked"]): assert int(x["status"])==3 and int(x["restored"])==1
            assert int(x["terminal_conflict"]) in (0,1)
            if int(x["terminal_conflict"]):
                assert int(x["feedback_mismatch"])==1 and int(x["restored"])==0
                if k[0] in ((7,) if factorial else ((6,7) if flipped_deferral else (7,8))): assert int(x["deferred"])==0
            if int(x["kept"]):
                assert k[0] in (4,5,6,7,8) and x["sold"]=="false" and int(x["saved"])==0
                assert int(x["kept_depth"])>int(x["rejected_depth"])
            else: assert int(x["kept_depth"])==int(x["rejected_depth"])==0
        hard=[x for x in rr if x["target"]=="1"]
        # With no feedback conflict or new publication, a terminal history remains
        # latched. Every subsequent successful restoration must pause in arm8.
        if k[0]==8:
            latched=False
            for x in rr:
                if int(x["terminal_conflict"]):
                    assert latched
                    if not int(x["deferred"]): latched=False
                if int(x["restored"]) and latched:
                    assert int(x["paused"])==1
                if int(x["terminal_marked"]):
                    assert not latched
                    latched=True
                if int(x["saved"]):
                    latched=False
        clean_epochs=[i for i,t in enumerate(streams[k[1]]) if t==1 and mode=="recovering" and i>=recovery_epoch]
        clean_rows=[x for x in hard if int(x["epoch"]) in clean_epochs]
        first_clean_sale=next((int(x["epoch"]) for x in clean_rows if x["sold"]=="true"),None)
        summary.append({"key":k,"post_recovery_hard_planned":len(clean_epochs),"post_recovery_hard_completed":len(clean_rows),"post_recovery_hard_sales":sum(x["sold"]=="true" for x in clean_rows),"first_clean_sale_epoch":first_clean_sale,"clean_opportunities_to_sale":None if first_clean_sale is None else clean_epochs.index(first_clean_sale)+1,"clean_search_markers":sum(int(x["markers"]) for x in clean_rows),"planned":horizon,"hard_planned":18+extra_cycles,"first_hard_sale":next((int(x["epoch"]) for x in hard if x["sold"]=="true"),None),"suffix_hard_sales":sum(x["sold"]=="true" and int(x["epoch"])>=22 for x in hard),"suffix_hard_attempted":sum(int(x["epoch"])>=22 for x in hard),"suffix_hard_censored":sum(int(x["epoch"])>=22 and streams[k[1]][int(x["epoch"])]==1 for x in cc),"hard_sales":sum(x["sold"]=="true" for x in hard),"sales":n("sales"),"kept":sum(int(x["kept"]) for x in rr),"terminal_conflicts":sum(int(x["terminal_conflict"]) for x in rr),"paused":sum(int(x["paused"]) for x in rr),"terminal_marked":sum(int(x["terminal_marked"]) for x in rr),"deferred":sum(int(x["deferred"]) for x in rr),"feedback_mismatches":sum(int(x["feedback_mismatch"]) for x in rr),"noisy_responses":sum(int(x["noisy"]) for x in rr),"seller_net":n("seller_net"),"world_spent":n("world_spent"),"full_adjusted_world_saving":int(fm[k]["full_adjusted_world_saving"]),"stranded":n("stranded"),"unarrived":int(fm[k]["unserved"])})
    print(json.dumps({"status":"ACCOUNTING_PASS_NOT_SCIENTIFIC_ACCEPTANCE","mode":mode,"recovery_epoch":recovery_epoch if mode=="recovering" else None,"summary":summary,"lives":lives,"full":full,"requests":rows,"censored":lost},indent=2))



if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==4 and sys.argv[1]=="audit" and sys.argv[3] in ("persistent","recovering"): audit(sys.argv[2],sys.argv[3])
    else: raise SystemExit("usage: instrument | audit LOG MODE")
