"""U15: bounded retention under two successive corrupted revalidations."""
import contextlib
import io
import json
import sys
import r24nu12_current_noise as u12
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

MODES=("control","provisional")

def instrument(mode):
    assert mode in MODES
    u12.instrument(mode)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("(!recovering_fault||epoch<31)","(!recovering_fault||epoch<34)")
    ]))

def audit(path,mode):
    assert mode in MODES
    u10.audit(path,"clean",mode,cutoff_override=34)
    rows,lives,queries,other,decisions,markers=t.load(path)
    keys={k for k,z in u10.publications(path).items() if z["provenance"] and k[-1]==27}
    ex=u6.exposures(path)
    assert len(keys)==8
    for kk in keys:
        k=kk[:3]
        q=queries[kk]
        assert len(q)==3 and all(x["observed"]==x["truth"] and x["noisy"]=="false" for x in q)
        q=queries[(*k,30)]
        assert len(q)==1 and q[0]["input"]=="9,1,-6" and q[0]["replay"]=="true" and q[0]["noisy"]=="true"
        x=rows[k][30]
        assert int(x["feedback_mismatch"])==1 and int(x["deferred"])==int(mode=="control")
        assert x["sold"]=="false" and int(x["restored"])==int(x["saved"])==0
        x=rows[k][33]
        assert x["fault_epoch"]=="true"
        if mode=="control":
            q=queries[(*k,33)]
            assert q[0]["input"]=="9,1,-6" and q[0]["replay"]=="true" and q[0]["noisy"]=="true"
            assert int(x["feedback_mismatch"])==1 and int(x["deferred"])==0
            assert int(x["restored"])==0
            # Second mismatch spends the existing bounded retry. General
            # native audit checks any subsequent paid restart and settlement.
            assert not int(x["saved"]) or (*k,33) in ex
    print(json.dumps({"status":"TWO_DEMAND_FAULT_ACCOUNTING","mode":mode,"exposures":len(keys)}))

def compare(control,provisional,clean_control,clean_provisional,first_control,first_provisional):
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        u12.compare(control,provisional,clean_control,clean_provisional)
    report=json.loads(buf.getvalue())
    a,b,c,d=map(t.load,(control,provisional,first_control,first_provisional))
    for new,old in ((a,c),(b,d)):
        assert new[1].keys()==old[1].keys()
        for k in new[1]:
            for e in range(33):
                kk=(*k,e)
                assert new[0][k][e]==old[0][k][e],(k,e,"pre-second-fault drift")
                assert new[2].get(kk,[])==old[2].get(kk,[])
                assert new[4].get(kk)==old[4].get(kk)
            kk=(*k,33)
            x,y=new[2].get(kk,[]),old[2].get(kk,[])
            first=next((i for i,(p,q) in enumerate(zip(x,y)) if p!=q),None)
            if first is None:
                assert x==y
            else:
                p,q=x[first],y[first]
                assert p["input"]==q["input"]=="9,1,-6"
                assert p["truth"]==q["truth"]==q["observed"]
                assert p["noisy"]=="true" and q["noisy"]=="false"
                assert int(p["observed"])==int(q["observed"])+1
                assert all(p[f]==q[f] for f in p if f not in ("observed","noisy"))
    for p in report["pairs"]:
        k=tuple(p["key"])
        fields=("correct_sales","world_spent","seller_net")
        p["single_fault_discard_minus_retain"]={f:int(d[1][k][f])-int(c[1][k][f]) for f in fields}
        for name,z in (("retention",a),("discard",b)):
            p[name+"_first_clean_hard_sale"]=next((e for e,x in sorted(z[0][k].items()) if e>=34 and x["target"]=="1" and x["sold"]=="true"),None)
            p[name+"_epoch33"]={f:z[0][k][33][f] for f in ("status","saved","restored","feedback_mismatch","deferred","sold")}
    report["status"]="MATCHED_TWO_DEMAND_FAULT_NOT_LEARNING"
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare RETAIN DISCARD CLEAN_RETAIN CLEAN_DISCARD SINGLE_RETAIN SINGLE_DISCARD")
