"""U17-R1: independent finite recipe consistency, not a native actor/oracle.

Read the frozen fixture training inputs and task recipe from source.
Enumerate the mathematical superset of all 0..5 instruction recipes.
No world execution or actor-side information is introduced.
"""
import itertools
from collections import Counter
import json
import re
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
FIXTURE=ROOT/"cl0/crates/world/tests/c39_multislot"
PROBES=((9,1,-6),(-9,1,-9),(9,1,-5))
OBSERVATIONS=((1,1,1),(1,1,2),(1,1,0),(2,1,1),(0,1,1),(1,2,1),(1,0,1))

def eval_recipe(recipe, v):
    a,x,y=v
    for d in recipe:
        a=(a+x,a-x,a+y,a-y,int(a<x),int(x<a))[d]
    return a

def fixture():
    common=(FIXTURE/"common.rs").read_text()
    r24k=(FIXTURE/"r24k.rs").read_text()
    block=re.search(r"const TRAIN:\[\[i64;3\];24\]=\[(.*?)\];",common,re.S).group(1)
    train=tuple(tuple(map(int,m)) for m in re.findall(r"\[(-?\d+),(-?\d+),(-?\d+)\]",block))
    task_block=re.search(r"let tasks=\[(.*?)\];",r24k,re.S).group(1)
    tasks=[tuple(map(int,x.split(","))) for x in re.findall(r"vec!\[([0-5,]+)\]",task_block)]
    assert len(train)==24 and len(set(train))==24 and len(tasks)==4
    assert tasks[1]==(5,0,0,4,4)
    assert "(323,5)" in r24k
    return train,tasks[1]

def main():
    train,target=fixture()
    recipes=[p for n in range(6) for p in itertools.product(range(6),repeat=n)]
    assert len(recipes)==9331
    # Training labels are supplied by the frozen environment in native
    # trials; this offline evaluator reconstructs them from fixture truth.
    labels=tuple(eval_recipe(target,v) for v in train)
    base=[p for p in recipes if all(eval_recipe(p,v)==y for v,y in zip(train,labels))]
    assert len(base)==289
    response_hist=Counter(tuple(eval_recipe(p,v) for v in PROBES) for p in base)
    assert response_hist=={(1,1,1):282,(1,0,1):1,(0,1,0):3,(1,1,0):3}
    actual=tuple(eval_recipe(target,v) for v in PROBES)
    assert actual==(1,1,1)
    domain=tuple(itertools.product(range(-15,16),repeat=3))
    def correct(p):
        return all(eval_recipe(p,v)==eval_recipe(target,v) for v in domain)
    rows=[]
    for obs in OBSERVATIONS:
        survivors=base
        prefix=[]
        for v,y in zip(PROBES,obs):
            survivors=[p for p in survivors if eval_recipe(p,v)==y]
            prefix.append(len(survivors))
        loo=[sum(all(j==i or eval_recipe(p,v)==y for j,(v,y) in enumerate(zip(PROBES,obs))) for p in base) for i in range(3)]
        rows.append({"observed":obs,"prefix_survivors":prefix,"exact_survivors":len(survivors),
                     "leave_one_query_out":loo,
                     "correct_on_finite_domain":sum(correct(p) for p in survivors)})
    expected=[(282,[282,283,285],282),(0,[0,0,285],0),(3,[6,3,285],0),
              (0,[282,0,0],0),(0,[282,0,3],0),(0,[0,283,0],0),(1,[1,283,1],0)]
    assert [(x["exact_survivors"],x["leave_one_query_out"],x["correct_on_finite_domain"]) for x in rows]==expected
    print(json.dumps({"status":"OFFLINE_FINITE_RECIPE_CONSISTENCY_NOT_NATIVE_LEARNING",
                      "enumerated_recipes":len(recipes),"training_compatible":len(base),
                      "finite_domain_size":len(domain),"probes":PROBES,
                      "response_histogram":[{"responses":k,"count":v} for k,v in sorted(response_hist.items())],
                      "rows":rows},indent=2))

if __name__=="__main__":
    main()
