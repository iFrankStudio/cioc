"""U17: correlated stored and current error; agreement is not truth."""
import json
import sys
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t
import r24nu14b_third_conflict as u14b

MODES=("control","provisional")
PROBE=u14b.PROBE

def instrument(mode):
    assert mode in MODES
    u10.instrument("corrupt",mode)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("(!recovering_fault||epoch<30)","(!recovering_fault||epoch<31)"),
        ("if epoch==27 {[9,1,-5]}","if epoch==27||epoch==30 {[9,1,-5]}")
    ]))

def audit(path,mode):
    assert mode in MODES
    u10.audit(path,"corrupt",mode,cutoff_override=31,epoch30_fault_input=PROBE)
    rows,lives,queries,other,decisions,markers=t.load(path)
    keys={k for k,z in u10.publications(path).items() if z["provenance"] and k[-1]==27}
    assert len(keys)==8
    result=[]
    for kk in sorted(keys):
        k=kk[:3]
        q=queries[kk]
        assert len(q)==3 and [x["input"] for x in q]==["9,1,-6","-9,1,-9",PROBE]
        assert all(x["noisy"]=="false" and x["observed"]==x["truth"] for x in q[:2])
        assert q[2]["noisy"]=="true" and int(q[2]["observed"])==int(q[2]["truth"])+1
        r=queries[(*k,30)]
        assert len(r)>=3 and all(x["replay"]=="true" for x in r[:3])
        for x,y in zip(q,r[:3]):
            assert all(x[f]==y[f] for f in ("input","observed","truth","noisy"))
        x=rows[k][30]
        assert int(x["feedback_mismatch"])==0
        assert int(x["restored"])==1
        result.append({"key":k,"restored":int(x["restored"]),"saved":int(x["saved"]),
                       "sold":x["sold"],"status":x["status"]})
    print(json.dumps({"status":"CORRELATED_WRONG_AGREEMENT_ACCOUNTING","mode":mode,"exposures":result},indent=2))

def compare(control,provisional,clean_control,clean_provisional):
    a,b,c,d=map(t.load,(control,provisional,clean_control,clean_provisional))
    for new,old in ((a,c),(b,d)):
        assert new[1].keys()==old[1].keys()
        for k in new[1]:
            for e in range(30):
                kk=(*k,e)
                assert new[0][k][e]==old[0][k][e],(k,e,"prefix")
                assert new[2].get(kk,[])==old[2].get(kk,[])
                assert new[4].get(kk)==old[4].get(kk)
            kk=(*k,30)
            x,y=new[2].get(kk,[]),old[2].get(kk,[])
            first=next((i for i,(p,q) in enumerate(zip(x,y)) if p!=q),None)
            if first is None: assert x==y
            else:
                p,q=x[first],y[first]
                assert p["input"]==q["input"]==PROBE
                assert p["truth"]==q["truth"]==q["observed"]
                assert int(p["observed"])==int(p["truth"])+1
                assert p["noisy"]=="true" and q["noisy"]=="false"
                assert all(p[f]==q[f] for f in p if f not in ("observed","noisy"))
    keys={k for k,z in u10.publications(control).items() if z["provenance"] and k[-1]==27}
    assert len(keys)==8
    for k in a[1]:
        if k[0] not in (6,8):
            assert a[0][k]==b[0][k] and a[1][k]==b[1][k]
            assert a[3][k]==b[3][k] and a[5][k]==b[5][k]
            assert all(a[2].get((*k,e),[])==b[2].get((*k,e),[]) and a[4].get((*k,e))==b[4].get((*k,e)) for e in a[0][k])
    result=[]
    for kk in sorted(keys):
        k=kk[:3]
        for e in range(30):
            assert a[0][k][e]==b[0][k][e]
            assert a[2].get((*k,e),[])==b[2].get((*k,e),[])
        assert a[2][(*k,30)][:3]==b[2][(*k,30)][:3]
        fields=("correct_sales","world_spent","seller_net")
        row={"key":k,"retention_minus_discard":{f:int(a[1][k][f])-int(b[1][k][f]) for f in fields}}
        for name,new,old in (("retain",a,c),("discard",b,d)):
            row[name+"_repeated_minus_single"]={f:int(new[1][k][f])-int(old[1][k][f]) for f in fields}
            row[name+"_events"]=[{f:x[f] for f in ("epoch","status","restored","saved","feedback_mismatch","deferred","sold","noisy")} for e,x in sorted(new[0][k].items()) if e>=30 and x["target"]=="1"]
        result.append(row)
    print(json.dumps({"status":"MATCHED_CORRELATED_WRONG_AGREEMENT_NOT_LEARNING","pairs":result},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare RETAIN DISCARD SINGLE_RETAIN SINGLE_DISCARD")
