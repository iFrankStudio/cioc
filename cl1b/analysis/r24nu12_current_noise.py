"""U12: correctly observed provisional publication meets a bad later response.

Use accepted U10 policies unchanged. Extend the existing recovery cutoff
from 30 to 31, thereby changing only the world response law at epoch30.
This is a counterexample to treating conflict as proof of stale memory.
"""
import json
import sys
from pathlib import Path
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

def instrument(mode):
    u10.instrument("clean",mode)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("(!recovering_fault||epoch<30)","(!recovering_fault||epoch<31)")
    ]))

def audit(path,mode):
    u10.audit(path,"clean",mode,cutoff_override=31)
    rows,lives,queries,other,decisions,markers=t.load(path)
    pub=u10.publications(path);ex=u6.exposures(path)
    assert len(lives)==36
    keys=[k for k,z in pub.items() if z["provenance"] and k[-1]==27]
    assert len(keys)==8
    for kk in keys:
        k=kk[:3]
        q=queries[kk]
        assert len(q)==3 and all(x["observed"]==x["truth"] and x["noisy"]=="false" for x in q)
        x=rows[k][30];q=queries[(*k,30)]
        assert x["fault_epoch"]=="true" and int(x["feedback_mismatch"])==1
        assert int(x["deferred"])==int(mode=="control")
        assert len(q)==1 and q[0]["input"]=="9,1,-6" and q[0]["replay"]=="true"
        assert q[0]["noisy"]=="true" and int(q[0]["observed"])==int(q[0]["truth"])+1
    print(json.dumps({"status":"VALID_EVIDENCE_CURRENT_NOISE_AUDIT","mode":mode,"matched_exposures":len(keys)}))

def compare(control,provisional,old_control,old_provisional,probe="9,1,-6",sign=1):
    assert sign in (-1,1)
    assert probe in ("9,1,-6","9,1,-5")
    data={}
    for mode,new,old in (("control",control,old_control),("provisional",provisional,old_provisional)):
        a,b=t.load(new),t.load(old)
        ar,al,aq,ao,ad,am=a
        br,bl,bq,bo,bd,bm=b
        assert al.keys()==bl.keys()
        for k in al:
            for e in range(30):
                kk=(*k,e)
                assert ar[k][e]==br[k][e] and aq.get(kk,[])==bq.get(kk,[]) and ad.get(kk)==bd.get(kk),(mode,k,e,"pre-fork drift")
            kk=(*k,30)
            x,y=aq.get(kk,[]),bq.get(kk,[])
            first=next((i for i,(p,q) in enumerate(zip(x,y)) if p!=q),None)
            if first is None:
                assert x==y
            else:
                p,q=x[first],y[first]
                assert p["input"]==q["input"]==probe
                assert p["truth"]==q["truth"]==q["observed"]
                assert int(p["observed"])==int(q["observed"])+sign
                assert p["noisy"]=="true" and q["noisy"]=="false"
                assert all(p[f]==q[f] for f in p if f not in ("observed","noisy"))
        assert {k:v for k,v in u6.exposures(new).items() if k[-1]<30}=={k:v for k,v in u6.exposures(old).items() if k[-1]<30}
        assert {k:v for k,v in u10.publications(new).items() if k[-1]<30}=={k:v for k,v in u10.publications(old).items() if k[-1]<30}
        data[mode]=(a,b)
    a,x=data["control"];b,y=data["provisional"]
    ar,al,aq,ao,ad,am=a
    br,bl,bq,bo,bd,bm=b
    pairs=[]
    for k in sorted(al):
        if k[0] not in (6,8):
            assert ar[k]==br[k] and al[k]==bl[k] and ao[k]==bo[k] and am[k]==bm[k]
            assert all(aq.get((*k,e),[])==bq.get((*k,e),[]) and ad.get((*k,e))==bd.get((*k,e)) for e in ar[k])
            continue
        for e in range(30):
            kk=(*k,e)
            assert ar[k][e]==br[k][e] and aq.get(kk,[])==bq.get(kk,[]) and ad.get(kk)==bd.get(kk)
        kk=(*k,30)
        assert aq[kk]==bq[kk]
        assert int(ar[k][30]["feedback_mismatch"])==int(br[k][30]["feedback_mismatch"])==1
        assert int(ar[k][30]["deferred"])==1 and int(br[k][30]["deferred"])==0
        assert int(x[0][k][30]["restored"])==int(y[0][k][30]["restored"])==1
        series=[]
        for e in range(30,64):
            p,q=ar[k][e],br[k][e]
            series.append({"epoch":e,"net":int(q["seller_remaining"])-int(p["seller_remaining"]),
                           "world_saving":int(p["cumulative_world_cost"])-int(q["cumulative_world_cost"])})
        delta={f:int(bl[k][f])-int(al[k][f]) for f in ("correct_sales","world_spent","seller_net")}
        assert series[-1]["net"]==delta["seller_net"] and series[-1]["world_saving"]==-delta["world_spent"]
        pairs.append({"key":k,"old_clean_delta":{f:int(y[1][k][f])-int(x[1][k][f]) for f in delta},
                      "new_delta":delta,"series":series})
    assert len(pairs)==8
    print(json.dumps({"status":"MATCHED_FALSE_INVALIDATION_PILOT_NOT_LEARNING","pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare CONTROL PROVISIONAL OLD_CONTROL OLD_PROVISIONAL")
