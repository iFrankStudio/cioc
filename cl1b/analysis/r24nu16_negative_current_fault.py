"""U16: reverse current-response corruption direction at the third replay."""
import contextlib
import io
import json
import sys
import r24nu14c_third_conflict_retention as u14c
import r24nu14b_third_conflict as u14b
import r24nu12_current_noise as u12
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

MODES=("control","provisional")
def instrument(mode):
    assert mode in MODES
    if mode=="control": u14c.instrument()
    else: u14b.instrument("reference")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("let response=target(p,input)+i64::from(noise);",
         "let response=target(p,input)+i64::from(noise)*if epoch==30{-1}else{1};")
    ]))

def audit(path,mode):
    u10.audit(path,"clean",mode,cutoff_override=31,epoch30_fault_input=u14b.PROBE,epoch30_fault_sign=-1)
    rows,lives,queries,other,decisions,markers=t.load(path)
    keys={k for k,z in u10.publications(path).items() if z["provenance"] and k[-1]==27}
    assert len(keys)==8
    for kk in keys:
        k=kk[:3]
        q=queries[kk]
        assert len(q)==3 and all(x["observed"]==x["truth"] and x["noisy"]=="false" for x in q)
        q=queries[(*k,30)]
        assert [x["input"] for x in q]==["9,1,-6","-9,1,-9",u14b.PROBE]
        assert all(x["replay"]=="true" for x in q)
        assert all(x["noisy"]=="false" and x["observed"]==x["truth"] for x in q[:2])
        assert q[2]["noisy"]=="true" and int(q[2]["observed"])==int(q[2]["truth"])-1
        x=rows[k][30]
        assert int(x["feedback_mismatch"])==1 and int(x["deferred"])==int(mode=="control")
        assert x["sold"]=="false" and int(x["restored"])==int(x["saved"])==0
    print(json.dumps({"status":"NEGATIVE_CURRENT_RESPONSE_ACCOUNTING","mode":mode,"exposures":len(keys)}))

def compare(control,provisional,clean_control,clean_provisional,positive_control,positive_provisional):
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        u12.compare(control,provisional,clean_control,clean_provisional,probe=u14b.PROBE,sign=-1)
    report=json.loads(buf.getvalue())
    a,b,c,d=map(t.load,(control,provisional,positive_control,positive_provisional))
    for new,old in ((a,c),(b,d)):
        assert new[1].keys()==old[1].keys()
        for k in new[1]:
            for e in range(30):
                kk=(*k,e)
                assert new[0][k][e]==old[0][k][e]
                assert new[2].get(kk,[])==old[2].get(kk,[])
                assert new[4].get(kk)==old[4].get(kk)
            kk=(*k,30)
            x,y=new[2].get(kk,[]),old[2].get(kk,[])
            first=next((i for i,(p,q) in enumerate(zip(x,y)) if p!=q),None)
            if first is None: assert x==y
            else:
                p,q=x[first],y[first]
                assert p["input"]==q["input"]==u14b.PROBE
                assert p["truth"]==q["truth"] and p["noisy"]==q["noisy"]=="true"
                assert int(p["observed"])==int(p["truth"])-1
                assert int(q["observed"])==int(q["truth"])+1
                assert all(p[f]==q[f] for f in p if f!="observed")
    for p in report["pairs"]:
        k=tuple(p["key"])
        fields=("correct_sales","world_spent","seller_net")
        p["positive_fault_discard_minus_retain"]={f:int(d[1][k][f])-int(c[1][k][f]) for f in fields}
    report["status"]="MATCHED_NEGATIVE_CURRENT_FAULT_NOT_LEARNING"
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare RETAIN DISCARD CLEAN_RETAIN CLEAN_DISCARD POSITIVE_RETAIN POSITIVE_DISCARD")
