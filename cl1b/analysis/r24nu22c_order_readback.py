"""U22c observer readback: is admission order a compact coverage witness?

No world execution or actor state change. Read the original U21f trace.
"""
import json
import sys
from pathlib import Path
from r24nu21f_combined_witness import pack
from r24nu18r1_source_grammar import grammar

def audit(log, coverage):
    frozen=json.loads(Path(coverage).read_text())
    assert frozen["status"]=="OBSERVER_COMBINED_WITNESS_AUDIT_NOT_ACTOR_CERTIFICATE"
    assert frozen["duplicate_admissions"]==0 and not frozen["missing_witnesses"]
    assert frozen["grammar"]==frozen["distinct_admitted"]==3739
    rows,_,recipes=grammar()
    assert all(row[:6]==sorted(row[:6]) for row in rows)
    expected=sorted(pack(p) for p in recipes)
    ids=[]; stages={27:[],30:[]}
    for line in Path(log).read_text().splitlines():
        if not line.startswith("U21F ADMIT "):continue
        _,_,epoch,serial,id=line.split()
        epoch,serial,id=map(int,(epoch,serial,id))
        assert serial==len(stages[epoch])+1
        stages[epoch].append(id);ids.append(id)
    assert len(ids)==len(expected) and set(ids)==set(expected)
    inversions=[{"position":i,"previous":a,"current":b} for i,(a,b) in enumerate(zip(ids,ids[1:]),1) if a>=b]
    report={"status":"OBSERVER_ORDER_ONLY_NOT_NATIVE_COVERAGE",
            "admissions":len(ids),"strictly_increasing":not inversions,"exact_sorted_grammar":ids==expected,
            "inversions":inversions,
            "stages":{e:{"count":len(v),"first":v[0],"last":v[-1]} for e,v in stages.items()},
            "first_order_mismatch":next((i for i,(a,b) in enumerate(zip(ids,expected)) if a!=b),None)}
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    audit(*sys.argv[1:])
