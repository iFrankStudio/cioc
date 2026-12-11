"""R24N-U2: fork only the environment response at epoch 27, after the
effective later decision at epoch 24. Fixed policies, no learner."""
import contextlib
import io
import json
import sys
from collections import Counter
from pathlib import Path
import r24nt_factorial as t
from r24nu1_demand_decoupling import observation

FUTURES=("clean27","move27")
OLD="let noise=fault_epoch&&input==(if epoch>=16 && epoch<24 {[-9,1,-9]} else {[9,1,-6]});"
NEW={
    "clean27": OLD.replace("fault_epoch&&","fault_epoch&&epoch!=27&&"),
    "move27": OLD.replace("epoch>=16 && epoch<24","(epoch>=16 && epoch<24)||epoch==27"),
}

def instrument(future,variant):
    assert future in FUTURES and variant in t.VARIANTS
    t.instrument("return24",variant)
    d=t.s.r.l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    p.write_text(d.change(p.read_text(),[(OLD,NEW[future])]))

def audit(path,future,variant,restart_keys=frozenset()):
    assert future in FUTURES and variant in t.VARIANTS
    t.audit(path,"return24",variant,restart_keys=restart_keys)
    rows,lives,queries,other,decisions,markers=t.load(path)
    assert all(len(rows[k])==64 and int(v["stranded"])==0 for k,v in lives.items())
    actual=Counter()
    for k,rr in rows.items():
        for e,x in rr.items():
            qq=queries.get((*k,e),[])
            assert [int(q["seq"]) for q in qq]==list(range(len(qq)))
            assert len({q["input"] for q in qq})==len(qq)<=16
            assert sum(q["replay"]=="true" for q in qq)==int(x["replay_queries"])
            assert sum(q["noisy"]=="true" for q in qq)==int(x["noisy"])
            fault_input="-9,1,-9" if 16<=e<24 or (future=="move27" and e==27) else "9,1,-6"
            for q in qq:
                assert q["target"]==x["target"]
                assert q["replay"] in ("true","false") and q["noisy"] in ("true","false")
                noisy=x["fault_epoch"]=="true" and q["input"]==fault_input and not (future=="clean27" and e==27)
                assert (q["noisy"]=="true")==noisy
                assert int(q["observed"])-int(q["truth"])==int(noisy)
                if e==27:
                    actual["queries"]+=1
                    actual["noisy"]+=int(noisy)
    print(json.dumps({"status":"FUTURE_RESPONSE_AUDIT_ONLY","future":future,"variant":variant,"epoch27":actual}))

def load(root,tag):
    return {v:t.load(Path(root)/f"r24nt-{tag}-{v}"/"native.log") for v in t.VARIANTS}

def paired(root,tag):
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        t.compare(root,tag)
    r=json.loads(buf.getvalue())
    assert r["status"]=="FACTORIAL_GATES_PASS_NOT_AUTONOMOUS_LEARNING"
    return {(tuple(p["key"]),p["a"],p["b"]):p for p in r["pairs"]}

def compare(folder,baseline):
    old=load(baseline,"return24")
    base_pairs=paired(baseline,"return24")
    assert len(base_pairs)==32
    result=[]
    for future in FUTURES:
        tag=f"u2-{future}"
        new=load(folder,tag)
        pairs=paired(folder,tag)
        assert pairs.keys()==base_pairs.keys()
        # Compare each fixed policy against its historical identical policy.
        # Environment response law is identical before epoch 27, including
        # the entire request at the effective later decision.
        for v in t.VARIANTS:
            ar,al,aq,ao,ad,am=old[v]
            br,bl,bq,bo,bd,bm=new[v]
            assert al.keys()==bl.keys()
            for k in al:
                for e in range(27):
                    assert ar[k][e]==br[k][e],(future,v,k,e,"row prefix")
                    assert aq.get((*k,e),[])==bq.get((*k,e),[]),(future,v,k,e,"query prefix")
                    assert ad.get((*k,e))==bd.get((*k,e)),(future,v,k,e,"decision prefix")
        for (k,a,b),p in pairs.items():
            before=base_pairs[k,a,b]
            e=before["exposure"]
            assert e==(24 if (a,b) in (("00","01"),("10","11")) else 16)
            assert p["exposure"]==e
            obs=observation(old[a],k,e)
            assert obs==observation(old[b],k,e)==observation(new[a],k,e)==observation(new[b],k,e)
            def delta(p):
                return {f:p["b_metrics"][f]-p["a_metrics"][f] for f in ("hard_sales","world_spent","correct_sales")}
            x,y=delta(before),delta(p)
            result.append({"future":future,"key":k,"edge":a+"->"+b,"exposure":e,"count":obs[1],
                           "baseline_delta":x,"future_delta":y,
                           "hard_sale_sign_reversal":x["hard_sales"]*y["hard_sales"]<0,
                           "baseline":before,"counterfactual":p})
    assert len(result)==64
    print(json.dumps({"status":"MATCHED_FUTURE_GATES_PASS_NOT_LEARNING","pairs":result,
                      "hard_sale_sign_reversals":sum(x["hard_sale_sign_reversal"] for x in result)},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument FUTURE VARIANT | audit LOG FUTURE VARIANT | compare NEW BASELINE")
