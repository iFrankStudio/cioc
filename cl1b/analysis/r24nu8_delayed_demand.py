"""U8: reorder only demand after the first matched restart exposure.
No actor change, no extra resource, no future task information.
"""
import json
import sys
from pathlib import Path
import r24nu6_restart as u6
import r24nt_factorial as t
from r24nu1_demand_decoupling import streams, render
from r24nu6_horizon_value import trajectory

CASE="clean27"
FORK=28

def delayed_streams():
    ss=streams("baseline")
    out=[]
    for s in ss:
        tail=s[FORK:]
        assert len(tail)==36 and tail.count(1)==12 and set(tail)=={0,1}
        d=s[:FORK]+sorted(tail)
        assert d[:FORK]==s[:FORK] and sorted(d)==sorted(s)
        assert d[28:52]==[0]*24 and d[52:]==[1]*12
        out.append(d)
    return out

def instrument(mode):
    u6.instrument(CASE,mode)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        (render(streams("baseline")),render(delayed_streams()))
    ]))

def audit(path,mode):
    u6.audit(path,CASE,mode,streams_override=delayed_streams())
    rows,lives,queries,other,decisions,markers=t.load(path)
    for k,rr in rows.items():
        assert [int(rr[e]["target"]) for e in range(64)]==delayed_streams()[k[1]]
    print(json.dumps({"status":"DEMAND_ORDER_AUDIT_ONLY","mode":mode,"lives":len(lives)}))

def compare(sham,restart,old_sham,old_restart):
    a,b=t.load(sham),t.load(restart)
    x,y=t.load(old_sham),t.load(old_restart)
    for old,new in ((x,a),(y,b)):
        assert old[1].keys()==new[1].keys()
        for k in old[1]:
            for e in range(FORK):
                kk=(*k,e)
                assert old[0][k][e]==new[0][k][e],(k,e,"row prefix drift")
                assert old[2].get(kk,[])==new[2].get(kk,[]),(k,e,"query prefix drift")
                assert old[4].get(kk)==new[4].get(kk),(k,e,"decision prefix drift")
    for old,new in ((old_sham,sham),(old_restart,restart)):
        assert {k:v for k,v in u6.exposures(old).items() if k[-1]<FORK}=={
            k:v for k,v in u6.exposures(new).items() if k[-1]<FORK}
    # The matched comparator accepts changed future effects, never drift
    # before the causal intervention. Record all individual trajectories;
    # do not assume arms stay identical or later exposures cannot occur.
    u6.compare(sham,restart,None,CASE)
    rows,lives,queries,other,decisions,markers=a
    br,bl,bq,bo,bd,bm=b
    pairs=[]
    for kk,z in sorted(u6.exposures(sham).items()):
        if kk[-1]!=27: continue
        k=kk[:3]
        sales=0;series=[]
        for e in range(27,64):
            ar,rr=rows[k][e],br[k][e]
            sales+=int(rr["sold"]=="true")-int(ar["sold"]=="true")
            series.append({"epoch":e,"offset":e-27,"sales":sales,
                           "seller_net":int(rr["seller_remaining"])-int(ar["seller_remaining"]),
                           "world_saving":int(ar["cumulative_world_cost"])-int(rr["cumulative_world_cost"])})
        assert series[-1]["seller_net"]==int(bl[k]["seller_net"])-int(lives[k]["seller_net"])
        assert series[-1]["world_saving"]==int(lives[k]["world_spent"])-int(bl[k]["world_spent"])
        assert series[-1]["sales"]==int(bl[k]["correct_sales"])-int(lives[k]["correct_sales"])
        pairs.append({"key":k,"first_positive_seller":next((s["offset"] for s in series if s["seller_net"]>0),None),
                      "first_positive_world":next((s["offset"] for s in series if s["world_saving"]>0),None),
                      "series":series})
    assert len(pairs)==8
    baseline=trajectory(old_sham,old_restart)
    print(json.dumps({"status":"MATCHED_DEMAND_DELAY_NOT_LEARNING","baseline":baseline,"delayed_pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare SHAM RESTART OLD_SHAM OLD_RESTART")
