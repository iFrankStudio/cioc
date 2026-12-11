"""U18-R1: enumerate the source-defined grammar, not native execution coverage."""
import json
import re
from collections import Counter
import r24nu17r1_recipe_consistency as base

def grammar():
    text=(base.FIXTURE/"common.rs").read_text()
    raw=re.search(r"const TABLE:\[i64;56\]=\[(.*?)\];",text,re.S).group(1)
    values=list(map(int,raw.split(",")))
    assert len(values)==56
    rows=[values[i:i+8] for i in range(0,56,8)]
    assert all(row[-2:]==[6,6] and all(0<=v<6 for v in row[:6]) for row in rows)
    levels=[[()]]
    for _ in range(5):
        levels.append([p+(d,) for p in levels[-1]
                       for d in sorted(set(rows[1+p[-1] if p else 0][:6]))])
    counts=list(map(len,levels))
    assert counts==[1,6,28,132,624,2948]
    recipes=[p for level in levels for p in level]
    assert len(set(recipes))==len(recipes)==3739
    return rows,counts,recipes

def main():
    rows,counts,recipes=grammar()
    train,target=base.fixture()
    compatible=[p for p in recipes if all(base.eval_recipe(p,v)==base.eval_recipe(target,v) for v in train)]
    hist=Counter(tuple(base.eval_recipe(p,v) for v in base.PROBES) for p in compatible)
    assert len(compatible)==204
    assert hist=={(1,1,1):200,(0,1,0):2,(1,0,1):1,(1,1,0):1}
    assert target in recipes
    print(json.dumps({"status":"STATIC_GRAMMAR_CARDINALITY_NOT_NATIVE_COVERAGE",
                      "table":rows,"distinct_by_length":counts,"total":len(recipes),
                      "training_compatible":len(compatible),
                      "response_histogram":[{"responses":k,"count":v} for k,v in sorted(hist.items())]},indent=2))

if __name__=="__main__":
    main()
