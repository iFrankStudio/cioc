"""U13: immediate re-entry with correct stored evidence and corrupt current evidence.

Combine accepted U11 actor intervention with U12 environment. No extra
actor information, resources, or change to the paid query protocol.
"""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu11_provisional_reentry as u11
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

CASE="current_noise"

def instrument(mode):
    u11.instrument("clean",mode)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("(!recovering_fault||epoch<30)","(!recovering_fault||epoch<31)")
    ]))

def audit(path,mode):
    u11.audit(path,"clean",mode,cutoff_override=31)
    rows,lives,queries,other,decisions,markers=t.load(path)
    pub=u10.publications(path);ex=u11.exposures(path)
    keys={k for k,z in pub.items() if z["provenance"] and k[-1]==27}
    assert len(keys)==8 and set(ex)=={(*k[:3],30) for k in keys}
    for kk in keys:
        k=kk[:3]
        q=queries[kk]
        assert len(q)==3 and all(x["observed"]==x["truth"] and x["noisy"]=="false" for x in q)
        q=queries[(*k,30)]
        assert ex[(*k,30)]["prefix"]==1 and len(q)>=1
        assert q[0]["input"]=="9,1,-6" and q[0]["replay"]=="true"
        assert q[0]["noisy"]=="true" and int(q[0]["observed"])==int(q[0]["truth"])+1
        assert int(rows[k][30]["feedback_mismatch"])==1
        assert int(rows[k][30]["deferred"])==0
    print(json.dumps({"status":"CURRENT_NOISE_REENTRY_ACCOUNTING_ONLY","mode":mode,
                      "matched_exposures":len(ex)}))

def compare(sham,resume,reference,retain,old_sham,old_resume):
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        u11.compare(sham,resume,reference,CASE)
    paired=json.loads(buf.getvalue())
    # Before the changed response, compare each exact policy against
    # its frozen U11 clean run, including paid provenance operations.
    for new,old in ((sham,old_sham),(resume,old_resume)):
        a,b=t.load(new),t.load(old)
        assert a[1].keys()==b[1].keys()
        for k in a[1]:
            for e in range(30):
                kk=(*k,e)
                assert a[0][k][e]==b[0][k][e]
                assert a[2].get(kk,[])==b[2].get(kk,[])
                assert a[4].get(kk)==b[4].get(kk)
            kk=(*k,30)
            x,y=a[2].get(kk,[]),b[2].get(kk,[])
            first=next((i for i,(p,q) in enumerate(zip(x,y)) if p!=q),None)
            if first is None:
                assert x==y
            else:
                p,q=x[first],y[first]
                assert p["input"]==q["input"]=="9,1,-6"
                assert p["truth"]==q["truth"]==q["observed"]
                assert int(p["observed"])==int(q["observed"])+1
                assert p["noisy"]=="true" and q["noisy"]=="false"
                assert all(p[f]==q[f] for f in p if f not in ("observed","noisy"))
        for load in (u6.exposures,u10.publications,u11.exposures):
            assert {k:v for k,v in load(new).items() if k[-1]<30}=={
                k:v for k,v in load(old).items() if k[-1]<30}
    # Retention is a different policy and has different overhead. Report
    # absolute historical comparison, not an equal-cost treatment effect.
    a,b,keep,old=map(t.load,(sham,resume,retain,reference))
    pairs=[]
    for p in paired["pairs"]:
        k=tuple(p["key"]);assert p["epoch"]==30 and p["prefix"]==1
        fields=("correct_sales","seller_net","world_spent")
        def delta(x,y):
            return {f:int(x[1][k][f])-int(y[1][k][f]) for f in fields}
        assert delta(b,a)==p["deltas"]
        pairs.append({**p,"sham_vs_u12_provisional":delta(a,old),
                      "resume_vs_u12_provisional":delta(b,old),
                      "resume_vs_u12_retention":delta(b,keep)})
    assert len(pairs)==8
    print(json.dumps({"status":"MATCHED_CURRENT_NOISE_REENTRY_NOT_LEARNING",
                      "pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare SHAM RESUME U12_PROVISIONAL U12_CONTROL U11_CLEAN_SHAM U11_CLEAN_RESUME")
