"""U14c: bounded retention versus discard under third-response corruption."""
import contextlib
import io
import json
import sys
import r24nu12_current_noise as u12
import r24nu14b_third_conflict as u14b
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nu2_matched_future as u2
import r24nt_factorial as t

def instrument():
    u12.instrument("control")
    p=u6.BASE.previous.base.SOURCE
    old=u2.NEW["clean27"]
    new=old.replace("if epoch>=16","if epoch==30 {[9,1,-5]} else if epoch>=16")
    assert old!=new
    p.write_text(u6.BASE.change(p.read_text(),[(old,new)]))

def audit(path):
    u10.audit(path,"clean","control",cutoff_override=31,epoch30_fault_input=u14b.PROBE)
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
        assert all(x["observed"]==x["truth"] and x["noisy"]=="false" for x in q[:2])
        assert q[2]["noisy"]=="true" and int(q[2]["observed"])==int(q[2]["truth"])+1
        x=rows[k][30]
        assert int(x["feedback_mismatch"])==int(x["deferred"])==1
        assert x["sold"]=="false" and int(x["restored"])==int(x["saved"])==0
    print(json.dumps({"status":"THIRD_CONFLICT_BOUNDED_RETENTION_ACCOUNTING","exposures":len(keys)}))

def compare(retain,discard,old_retain,old_discard,first_retain,first_discard):
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        u12.compare(retain,discard,old_retain,old_discard,probe=u14b.PROBE)
    report=json.loads(buf.getvalue())
    a,b,c,d=map(t.load,(retain,discard,first_retain,first_discard))
    for p in report["pairs"]:
        k=tuple(p["key"]);kk=(*k,30)
        assert len(a[2][kk])==len(b[2][kk])==3
        assert len(c[2][kk])==len(d[2][kk])==1
        # No behavior drift before epoch30 within each fixed policy.
        for x,y in ((a,c),(b,d)):
            for e in range(30):
                assert x[0][k][e]==y[0][k][e]
                assert x[2].get((*k,e),[])==y[2].get((*k,e),[])
        fields=("correct_sales","world_spent","seller_net")
        p["first_conflict_discard_minus_retain"]={f:int(d[1][k][f])-int(c[1][k][f]) for f in fields}
        for name,z in (("retention",a),("discard",b)):
            p[name+"_first_later_hard_sale"]=next((e for e,x in sorted(z[0][k].items()) if e>30 and x["target"]=="1" and x["sold"]=="true"),None)
            p[name+"_epoch33_restored"]=int(z[0][k][33]["restored"])
    report["status"]="MATCHED_THIRD_CONFLICT_RETENTION_NOT_LEARNING"
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument | audit LOG | compare RETAIN DISCARD CLEAN_RETAIN CLEAN_DISCARD FIRST_RETAIN FIRST_DISCARD")
