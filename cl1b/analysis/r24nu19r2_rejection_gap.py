"""U19-R2: diagnose unclosed rejection witnesses from frozen native trace.

No native runs, no actor-visible information. Offline counterexamples are
not counted as paid native rejections.
"""
import json
import sys
from collections import Counter
from pathlib import Path
import r24nu17r1_recipe_consistency as recipe
import r24nu18r1_source_grammar as grammar

def audit(log,coverage):
    d=json.loads(Path(coverage).read_text())
    assert d["universe"]==d["distinct_admitted"]==3739
    assert d["distinct_verified_rejections"]==3678
    missing={tuple(p) for p in d["missing"]}
    assert len(missing)==61 and not d["excluded"] and not d["other"]
    starts={};passes={};rejections={}
    for line in Path(log).read_text().splitlines():
        if not line.startswith("R24NU19 "): continue
        x=dict(s.split("=",1) for s in line.split()[2:] if "=" in s)
        tag=line.split()[1]
        if tag not in ("CANDIDATE","PASS","REJECT"): continue
        k=(int(x["epoch"]),int(x["id"]))
        if tag=="CANDIDATE":
            assert k not in starts
            starts[k]=tuple(json.loads(line.split(" recipe=",1)[1]))
        else:
            table=passes if tag=="PASS" else rejections
            assert k in starts and k not in passes and k not in rejections
            table[k]=x
    assert len(starts)==3739 and len(set(starts.values()))==3739
    assert set(starts)==set(passes)|set(rejections)
    assert set(starts[k] for k in passes)==missing
    _,_,universe=grammar.grammar()
    assert set(starts.values())==set(universe)
    train,target=recipe.fixture()
    evidence=[(v,recipe.eval_recipe(target,v)) for v in train]+list(zip(recipe.PROBES,(1,1,2)))
    histogram=Counter();failures=Counter();rows=[]
    for k,x in sorted(passes.items()):
        p=starts[k]
        end=int(x["query_end"][5:-1])
        assert 2096<=end<=2108 and (end-2096)%4==0
        n=(end-2096)//4
        # Recompute all evidence. This is deliberately separate from
        # verified native rejection: the host is doing this calculation.
        diffs=[{"index":i,"input":v,"observed":y,"prediction":recipe.eval_recipe(p,v)}
               for i,(v,y) in enumerate(evidence) if recipe.eval_recipe(p,v)!=y]
        earlier=[q for q in diffs if q["index"]<24+n]
        later=[q for q in diffs if q["index"]>=24+n]
        histogram[(k[0],n,bool(earlier),bool(later))]+=1
        failures[tuple(q["index"] for q in diffs)]+=1
        rows.append({"epoch":k[0],"id":k[1],"recipe":p,"paid_pass_query_count":n,
                     "offline_earlier_contradictions":earlier,"offline_later_contradictions":later})
    print(json.dumps({"status":"OFFLINE_GAP_DIAGNOSIS_NOT_PAID_CERTIFICATE",
                      "native_rejections":len(rejections),"native_passes":len(passes),
                      "pass_histogram":[{"epoch":k[0],"queries":k[1],"earlier_contradiction":k[2],"later_contradiction":k[3],"count":v} for k,v in sorted(histogram.items())],
                      "offline_failure_indices":[{"indices":k,"count":v} for k,v in sorted(failures.items())],
                      "rows":rows},indent=2))

if __name__=="__main__":
    assert len(sys.argv)==3
    audit(*sys.argv[1:])
