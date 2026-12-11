"""U7: change a world response only after the matched U6 restart decision."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu6_restart as u6
import r24nu2_matched_future as u2
import r24nt_factorial as t

CASE="clean27"
PROBE="9,1,-5"

def instrument(mode):
    u6.instrument(CASE,mode)
    p=u6.BASE.previous.base.SOURCE
    old=u2.NEW[CASE]
    new="let noise=fault_epoch&&input==(if epoch==27 {[9,1,-5]} else if epoch>=16 && epoch<24 {[-9,1,-9]} else {[9,1,-6]});"
    p.write_text(u6.BASE.change(p.read_text(),[(old,new)]))

def audit(path,mode):
    u6.audit(path,CASE,mode,post_conflict_fork=True)
    rows,lives,queries,other,decisions,markers=t.load(path)
    # The response law applies to ALL actors, not just the restart arm.
    counts={"epoch27_probes":0,"noisy_probes":0}
    for k,rr in rows.items():
        for q in queries.get((*k,27),[]):
            if q["input"]==PROBE:
                counts["epoch27_probes"]+=1
                counts["noisy_probes"]+=int(q["noisy"]=="true")
    print(json.dumps(counts))

def compare(sham,restart,old_sham,old_restart):
    # The historical sham is a DIFFERENT environment. Use U6's within-
    # environment matching gates, then independently match both policies
    # to their respective frozen U6 clean27 traces before the fork.
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        u6.compare(sham,restart,None,CASE)
    within=json.loads(buf.getvalue())
    data={}
    for mode,old,new in (("sham",old_sham,sham),("restart",old_restart,restart)):
        a=t.load(old);b=t.load(new)
        ar,al,aq,ao,ad,am=a
        br,bl,bq,bo,bd,bm=b
        ax,bx=u6.exposures(old),u6.exposures(new)
        assert al.keys()==bl.keys()
        for k in al:
            for e in range(27):
                kk=(*k,e)
                assert ar[k][e]==br[k][e] and aq.get(kk,[])==bq.get(kk,[]) and ad.get(kk)==bd.get(kk)
            # Even at epoch27 any first response divergence must occur
            # at the same requested input, due only to the new world law.
            kk=(*k,27)
            oldq=aq.get(kk,[]);newq=bq.get(kk,[])
            mismatch=next((i for i,(x,y) in enumerate(zip(oldq,newq)) if x!=y),None)
            if mismatch is None:
                assert oldq==newq
            else:
                x,y=oldq[mismatch],newq[mismatch]
                assert x["input"]==y["input"]==PROBE
                assert x["observed"]==x["truth"]==y["truth"]
                assert int(y["observed"])==int(x["observed"])+1
                assert x["noisy"]=="false" and y["noisy"]=="true"
                assert all(x[f]==y[f] for f in x if f not in ("observed","noisy"))
        data[mode]=(a,b,ax,bx)
    pairs=[]
    for p in within["pairs"]:
        k=tuple(p["key"]);kk=(*k,27)
        assert p["first"]==27 and p["prefix"]==2
        for mode in ("sham","restart"):
            a,b,ax,bx=data[mode]
            assert ax[kk]==bx[kk] and ax[kk]["prefix"]==2
            assert a[4][kk]==b[4][kk]
            assert a[2][kk][:2]==b[2][kk][:2]
        a,b,ax,bx=data["restart"]
        x,y=a[2][kk],b[2][kk]
        assert len(x)>=3 and len(y)>=3
        assert x[2]["input"]==y[2]["input"]==PROBE and x[2]["replay"]==y[2]["replay"]=="false"
        assert x[2]["noisy"]=="false" and y[2]["noisy"]=="true"
        old_sham_life=data["sham"][0][1][k]
        old_restart_life=a[1][k]
        old_delta={f:int(old_restart_life[f])-int(old_sham_life[f]) for f in ("correct_sales","world_spent","seller_net")}
        new_delta={f:p["restart"][f]-p["sham"][f] for f in ("correct_sales","world_spent","seller_net")}
        pairs.append({"key":k,"epoch":27,"matched_decision":a[4][kk],"old_delta":old_delta,
                      "new_delta":new_delta,"net_sign_reversal":old_delta["seller_net"]*new_delta["seller_net"]<0,
                      "old_probe":x[2],"new_probe":y[2],"fork_pair":p})
    assert len(pairs)==8
    print(json.dumps({"status":"MATCHED_POST_RESTART_RESPONSE_FORK_NOT_LEARNING",
                      "pairs":pairs,"net_sign_reversals":sum(x["net_sign_reversal"] for x in pairs)},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare SHAM RESTART OLD_SHAM OLD_RESTART")
