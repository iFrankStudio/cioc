"""U14b: cross conflict position with current rather than stored corruption."""
import contextlib
import io
import json
import sys
import r24nu13_current_noise_reentry as u13
import r24nu12_current_noise as u12
import r24nu11_provisional_reentry as u11
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nu2_matched_future as u2
import r24nt_factorial as t

MODES=("reference","sham","resume")
PROBE="9,1,-5"

def instrument(mode):
    assert mode in MODES
    if mode=="reference": u12.instrument("provisional")
    else: u13.instrument(mode)
    p=u6.BASE.previous.base.SOURCE
    old=u2.NEW["clean27"]
    new=old.replace("if epoch>=16", "if epoch==30 {[9,1,-5]} else if epoch>=16")
    assert old!=new
    p.write_text(u6.BASE.change(p.read_text(),[(old,new)]))

def audit(path,mode):
    assert mode in MODES
    kwargs=dict(cutoff_override=31,epoch30_fault_input=PROBE)
    if mode=="reference": u10.audit(path,"clean","provisional",**kwargs)
    else: u11.audit(path,"clean",mode,**kwargs)
    rows,lives,queries,other,decisions,markers=t.load(path)
    keys={k for k,z in u10.publications(path).items() if z["provenance"] and k[-1]==27}
    assert len(keys)==8
    if mode!="reference":
        ex=u11.exposures(path)
        assert set(ex)=={(*k[:3],30) for k in keys}
    for kk in keys:
        k=kk[:3]
        old=queries[kk]
        assert len(old)==3 and all(x["observed"]==x["truth"] and x["noisy"]=="false" for x in old)
        q=queries[(*k,30)]
        assert len(q)>=3
        assert [x["input"] for x in q[:3]]==["9,1,-6","-9,1,-9",PROBE]
        assert all(x["replay"]=="true" for x in q[:3])
        assert all(x["noisy"]=="false" and x["observed"]==x["truth"] for x in q[:2])
        assert q[2]["noisy"]=="true" and int(q[2]["observed"])==int(q[2]["truth"])+1
        assert int(rows[k][30]["feedback_mismatch"])==1
        if mode!="reference": assert ex[(*k,30)]["prefix"]==3
        else: assert len(q)==3
    print(json.dumps({"status":"CURRENT_THIRD_RESPONSE_CONFLICT_ACCOUNTING","mode":mode,"exposures":len(keys)}))

def compare(sham,resume,reference,clean_sham,clean_resume,old_sham,old_resume):
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        u11.compare(sham,resume,reference,"current_noise")
    report=json.loads(buf.getvalue())
    for new,old in ((sham,clean_sham),(resume,clean_resume)):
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
            if first is None: assert x==y
            else:
                p,q=x[first],y[first]
                assert p["input"]==q["input"]==PROBE
                assert p["truth"]==q["truth"]==q["observed"]
                assert int(p["observed"])==int(q["observed"])+1
                assert p["noisy"]=="true" and q["noisy"]=="false"
                assert all(p[f]==q[f] for f in p if f not in ("observed","noisy"))
        for load in (u6.exposures,u10.publications,u11.exposures):
            assert {k:v for k,v in load(new).items() if k[-1]<30}=={k:v for k,v in load(old).items() if k[-1]<30}
    a,b,oa,ob=map(t.load,(sham,resume,old_sham,old_resume))
    fields=("correct_sales","seller_net","world_spent")
    old_ex=u11.exposures(old_sham)
    pairs=[]
    for p in report["pairs"]:
        k=tuple(p["key"]);kk=(*k,30)
        assert p["epoch"]==30 and p["prefix"]==old_ex[kk]["prefix"]==3
        old_delta={f:int(ob[1][k][f])-int(oa[1][k][f]) for f in fields}
        def cost(d):
            return int(d[0][k][30]["cumulative_world_cost"])-int(d[0][k][29]["cumulative_world_cost"])
        def details(d):
            return {"cost":cost(d),"saved":int(d[0][k][30]["saved"]),
                    "queries":len(d[2][kk]),"status":d[0][k][30]["status"]}
        pairs.append({**p,"old_corruption_delta":old_delta,
                      "old_sham":details(oa),"old_resume":details(ob),
                      "current_sham":details(a),"current_resume":details(b)})
    assert len(pairs)==8
    print(json.dumps({"status":"MATCHED_THIRD_CONFLICT_POSITION_NOT_LEARNING","pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare SHAM RESUME REFERENCE CLEAN_SHAM CLEAN_RESUME OLD_SHAM OLD_RESUME")
