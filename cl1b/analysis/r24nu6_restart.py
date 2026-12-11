"""U6: same-request fresh-search pilot after a spent terminal retry.
The paid sham and restart differ only in the spent-conflict successor.
"""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu4_paid_prefix as u4
import r24nu2_matched_future as u2
import r24nt_factorial as t

BASE=t.s.r.l.prior.prior.prior.prior.prior.prior
MODES=("sham","restart")

def instrument(case,mode):
    assert case in u4.CASES and mode in MODES
    u4.instrument(case,"promote")
    h=BASE.HELPER
    h.write_text(BASE.change(h.read_text(),[
        ("feedback_bad:usize)->usize","feedback_bad:usize,spent_bad:usize)->usize"),
        ("let retry_branch=emit(code,Op::Branch{test:0,nonzero:discard,zero:policy_branch});",
         """// The same paid invalidation as discard; only the successor differs.
        let spent_discard=write_const(code,VALID,0,spent_bad);
        let spent_discard=write_const(code,RETRY,0,spent_discard);
        let retry_branch=emit(code,Op::Branch{test:0,nonzero:spent_discard,zero:policy_branch});"""),
    ]))
    p=BASE.previous.base.SOURCE
    dest=2242 if mode=="restart" else 1906
    p.write_text(BASE.change(p.read_text(),[
        ("let restore=r24n_continuation::append_restore(&mut code,arm,restored,2242,mismatch,feedback_bad);",
         "let spent_bad=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:"+str(dest)+"});\n  "
         "let restore=r24n_continuation::append_restore(&mut code,arm,restored,2242,mismatch,feedback_bad,spent_bad);"),
        ("if ev.pc==feedback_bad{",
         """if ev.pc==feedback_bad||ev.pc==spent_bad{
       if ev.pc==spent_bad{
        assert!(affected&&restoring);
        assert_eq!(decision_read.map(|x|x.1),Some(1));
        assert_eq!(w.cell(r24n_continuation::VALID),Some(0));
        assert_eq!(w.cell(r24n_continuation::RETRY),Some(0));
        assert_eq!(w.cell(304),Some(2096+4*queries.len() as i64));
        assert_eq!(w.process(1).unwrap().pc,"""+str(dest)+""");
        println!("R24NU6 EXPOSE arm={arm} stream={stream} advance={advance} epoch={epoch} prefix={} credits={}",queries.len(),w.process(1).unwrap().credits);
       }"""),
    ]))

def exposures(path):
    out={}
    for line in Path(path).read_text().splitlines():
        if line.startswith("R24NU6 EXPOSE "):
            x=BASE.previous.base.fields(line)
            k=(*BASE.previous.base.key(x),int(x["epoch"]))
            assert k not in out
            out[k]={f:int(x[f]) for f in ("prefix","credits")}
    return out

def audit(path,case,mode,post_conflict_fork=False,streams_override=None,extra_restart_keys=frozenset(),cutoff_override=None,epoch30_fault_input=None,epoch30_fault_sign=1):
    assert epoch30_fault_sign in (-1,1) and (epoch30_fault_sign==1 or epoch30_fault_input=="9,1,-5")
    assert not post_conflict_fork or case=="clean27"
    assert epoch30_fault_input is None or (cutoff_override==31 and epoch30_fault_input=="9,1,-5")
    assert cutoff_override is None or (case=="clean27" and streams_override is None and cutoff_override in (31,34) and (not post_conflict_fork or (cutoff_override==31 and epoch30_fault_input=="9,1,-5")))
    assert streams_override is None or case=="clean27"
    assert case in u4.CASES and mode in MODES
    rows,lives,queries,other,decisions,markers=t.load(path)
    seen=exposures(path)
    expected={k for k,z in decisions.items() if z["retry"]==1}
    assert set(seen)==expected and seen
    # The existing refusal-only hypothesis is changed only for measured
    # restart exposures. All settlement and accounting checks remain.
    assert not (set(extra_restart_keys)&set(seen))
    assert mode=="restart" or not extra_restart_keys
    allowed=(frozenset(seen)|frozenset(extra_restart_keys)) if mode=="restart" else frozenset()
    with contextlib.redirect_stdout(io.StringIO()):
        if case=="baseline" or post_conflict_fork or streams_override is not None or cutoff_override is not None:
            t.audit(path,"return24","01",restart_keys=allowed,streams_override=streams_override,cutoff_override=cutoff_override)
        else: u2.audit(path,case,"01",restart_keys=allowed)
    assert len(lives)==36
    for k,rr in rows.items():
        assert len(rr)==64 and int(lives[k]["stranded"])==0
        for e,x in rr.items():
            kk=(*k,e)
            q=queries.get(kk,[])
            assert len({v["input"] for v in q})==len(q)<=16
            assert [int(v["seq"]) for v in q]==list(range(len(q)))
            assert sum(v["replay"]=="true" for v in q)==int(x["replay_queries"])
            assert sum(v["noisy"]=="true" for v in q)==int(x["noisy"])
            for v in q:
                assert v["target"]==x["target"] and v["replay"] in ("true","false")
                fault_input="-9,1,-9" if 16<=e<24 or (case=="move27" and e==27) else "9,1,-6"
                if e==30 and epoch30_fault_input is not None:
                    fault_input=epoch30_fault_input
                noisy=x["fault_epoch"]=="true" and v["input"]==fault_input and not (case=="clean27" and e==27)
                if post_conflict_fork and e==27:
                    noisy=x["fault_epoch"]=="true" and v["input"]=="9,1,-5"
                assert v["noisy"]==str(noisy).lower()
                assert int(v["observed"])-int(v["truth"])==int(noisy)*(epoch30_fault_sign if e==30 else 1)
            if kk in seen:
                n=seen[kk]["prefix"]
                assert 0<n<=len(q) and seen[kk]["credits"]>0
                assert all(v["replay"]=="true" for v in q[:n])
                assert all(v["replay"]=="false" for v in q[n:])
                assert int(x["feedback_mismatch"])==1 and int(x["terminal_conflict"])==1
                assert int(x["restored"])==int(x["deferred"])==0
                if mode=="sham": assert len(q)==n and x["sold"]=="false"
    print(json.dumps({"status":"NATIVE_RESTART_PILOT_ACCOUNTING_ONLY","case":case,"mode":mode,
                      "exposures":len(seen),"same_request_sales":sum(rows[k[:3]][k[3]]["sold"]=="true" for k in seen),
                      "additional_queries":sum(len(queries[k])-v["prefix"] for k,v in seen.items())}))

def compare(sham,restart,reference,case):
    a=t.load(sham);b=t.load(restart)
    if reference is not None:
        assert a==t.load(reference),"same-cost sham drifted from U4"
    ar,al,aq,ao,ad,am=a
    br,bl,bq,bo,bd,bm=b
    ax,bx=exposures(sham),exposures(restart)
    assert al.keys()==bl.keys()
    pairs=[]
    for k in sorted(al):
        epochs=sorted(ar[k])
        assert epochs==sorted(br[k])
        first=next((e for e in epochs if (*k,e) in ax),None)
        other_first=next((e for e in epochs if (*k,e) in bx),None)
        assert first==other_first,(k,"first exposure drift")
        if first is None:
            assert ar[k]==br[k] and al[k]==bl[k] and ao[k]==bo[k] and am[k]==bm[k]
            assert all(aq.get((*k,e),[])==bq.get((*k,e),[]) and ad.get((*k,e))==bd.get((*k,e)) for e in epochs)
            continue
        assert k[0] in (6,8)
        for e in epochs:
            if e>=first: break
            kk=(*k,e)
            assert ar[k][e]==br[k][e] and aq.get(kk,[])==bq.get(kk,[]) and ad.get(kk)==bd.get(kk),(k,e,"pre-exposure drift")
        kk=(*k,first);n=ax[kk]["prefix"]
        assert ax[kk]==bx[kk] and ad[kk]==bd[kk]
        assert aq[kk]==bq[kk][:n] and len(aq[kk])==n
        def metrics(rr,ll,qq,ex):
            hard=[x for e,x in rr.items() if e>=30 and x["target"]=="1"]
            return {"exposures":sum(z[:3]==k for z in ex),
                    "first_outcome":rr[first]["status"],"first_sold":rr[first]["sold"],
                    "first_queries":len(qq[kk]),"first_request_cost":int(rr[first]["cumulative_world_cost"])-int(rr[first-1]["cumulative_world_cost"]) if first else int(rr[first]["cumulative_world_cost"]),
                    "hard_sales":sum(x["sold"]=="true" for x in hard),
                    "correct_sales":int(ll["correct_sales"]),"world_spent":int(ll["world_spent"]),
                    "seller_net":int(ll["seller_net"])}
        pairs.append({"key":k,"first":first,"prefix":n,"sham":metrics(ar[k],al[k],aq,ax),
                      "restart":metrics(br[k],bl[k],bq,bx)})
    assert len(pairs)==8
    print(json.dumps({"status":"MATCHED_RESTART_PILOT_NOT_LEARNING","case":case,"pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE MODE | audit LOG CASE MODE | compare SHAM RESTART REFERENCE CASE")
