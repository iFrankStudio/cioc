"""Retrospective U6 horizon audit, not an actor policy or probability estimate.

Usage: python3 cl1b/analysis/r24nu6_horizon_value.py ARTIFACT_DIR
ARTIFACT_DIR contains the six original r24nu6-CASE-MODE/native.log files.
"""
import contextlib
import io
import json
import sys
from fractions import Fraction
from pathlib import Path
import r24nu6_restart as u6
import r24nt_factorial as t

CASES=("baseline","clean27","move27")

def trajectory(sham,restart):
    with contextlib.redirect_stdout(io.StringIO()):
        u6.compare(sham,restart,None,"horizon")
    ar,al,aq,ao,ad,am=t.load(sham)
    br,bl,bq,bo,bd,bm=t.load(restart)
    ax,bx=u6.exposures(sham),u6.exposures(restart)
    pairs=[]
    for k in sorted(al):
        exposures=sorted(e for *key,e in ax if tuple(key)==k)
        if not exposures: continue
        assert len(exposures)==1
        first=exposures[0]
        assert first>0 and (*k,first) in bx
        assert ar[k].keys()==br[k].keys()==set(range(64))
        assert ar[k][first-1]==br[k][first-1]
        assert int(al[k]["stranded"])==int(bl[k]["stranded"])==0
        initial_credit_delta=int(br[k][first-1]["seller_remaining"])-int(ar[k][first-1]["seller_remaining"])
        initial_world_delta=int(br[k][first-1]["cumulative_world_cost"])-int(ar[k][first-1]["cumulative_world_cost"])
        assert initial_credit_delta==initial_world_delta==0
        sales=0
        series=[]
        for e in range(first,64):
            a,b=ar[k][e],br[k][e]
            assert a["target"]==b["target"]
            sales+=int(b["sold"]=="true")-int(a["sold"]=="true")
            series.append({"offset":e-first,
                "sales":sales,
                "seller_net":int(b["seller_remaining"])-int(a["seller_remaining"])-initial_credit_delta,
                "world_saving":int(a["cumulative_world_cost"])-int(b["cumulative_world_cost"])+initial_world_delta})
        assert series[-1]["sales"]==int(bl[k]["correct_sales"])-int(al[k]["correct_sales"])
        assert series[-1]["seller_net"]==int(bl[k]["seller_net"])-int(al[k]["seller_net"])
        assert series[-1]["world_saving"]==int(al[k]["world_spent"])-int(bl[k]["world_spent"])
        pairs.append({"key":k,"first":first,"series":series})
    assert len(pairs)==8
    assert all(x["first"]==pairs[0]["first"] and x["series"]==pairs[0]["series"] for x in pairs)
    return {"pairs":len(pairs),"first":pairs[0]["first"],"series":pairs[0]["series"]}

def threshold(good,bad,overhead=0):
    """p required for strictly positive expected gain in a TWO-point model.
    None means even p=1 cannot yield strict positive value. No p estimated.
    overhead is a hypothetical extra paid policy cost, not measured U6 cost.
    """
    assert bad<0 and overhead>=0
    if good<=overhead: return None
    p=Fraction(overhead-bad,good-bad)
    return {"numerator":p.numerator,"denominator":p.denominator,"decimal":float(p)}

def analyze(root):
    out={}
    for case in CASES:
        paths=[root/f"r24nu6-{case}-{mode}"/"native.log" for mode in ("sham","restart")]
        out[case]=trajectory(*paths)
    n=min(len(v["series"]) for v in out.values())
    a,b,c=[out[k]["series"][:n] for k in CASES]
    assert b==c
    envelope=[]
    for x,y in zip(a,b):
        assert x["offset"]==y["offset"]
        envelope.append({"offset":x["offset"],"seller_threshold":threshold(y["seller_net"],x["seller_net"]),
                         "world_threshold":threshold(y["world_saving"],x["world_saving"])})
    return {"status":"RETROSPECTIVE_HORIZON_ENVELOPE_NOT_LEARNER",
            "cases":out,"common_horizon_envelope":envelope,
            "interpretation":"Hypothetical mixture of two observed trajectory types. No empirical prevalence, IID assumption, or policy efficacy claim."}

if __name__=="__main__":
    if len(sys.argv)!=2: raise SystemExit("usage: r24nu6_horizon_value.py ARTIFACT_DIR")
    print(json.dumps(analyze(Path(sys.argv[1])),indent=2))
