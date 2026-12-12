"""U25a: offline finite-observation ambiguity; never an actor oracle."""
import itertools
import json
from r24nu18r1_source_grammar import grammar
from r24nu17r1_recipe_consistency import fixture, PROBES, eval_recipe

def main():
    _,_,recipes=grammar()
    train,target=fixture()
    observed_inputs=tuple(train)+tuple(PROBES)
    assert len(observed_inputs)==len(set(observed_inputs))==27
    conditional=lambda v:v[1] if v[0]==v[2] else v[0]
    clean=tuple(eval_recipe(target,v) for v in observed_inputs)
    bad=clean[:-1]+(clean[-1]+1,)
    cases={
        "clean_in_grammar":clean,
        "single_bad_probe":bad,
        "clean_multiply":tuple(a+x*y for a,x,y in observed_inputs),
        "clean_parity":tuple(abs(a+x+y)%2 for a,x,y in observed_inputs),
        "clean_product_minus":tuple(a*x-y for a,x,y in observed_inputs),
        "clean_conditional":tuple(map(conditional,observed_inputs)),
    }
    predicted={p:tuple(eval_recipe(p,v) for v in observed_inputs) for p in recipes}
    report={}
    for name,labels in cases.items():
        loss={p:sum(a!=b for a,b in zip(values,labels)) for p,values in predicted.items()}
        minimum=min(loss.values())
        report[name]={"minimum_loss":minimum,"exact":sum(n==0 for n in loss.values()),
            "one_error":sum(n==1 for n in loss.values()),
            "training_compatible":sum(v[:24]==labels[:24] for v in predicted.values()),
            "leave_one_out":[{"index":i,"survivors":n} for i in range(27)
                if (n:=sum(all(j==i or a==b for j,(a,b) in enumerate(zip(v,labels))) for v in predicted.values()))],
            "minimizers": [list(p) for p,n in loss.items() if n==minimum] if name=="clean_conditional" else None}
    assert [(r["minimum_loss"],r["exact"],r["one_error"]) for r in report.values()]==[
        (0,200,9),(1,0,201),(16,0,0),(8,0,0),(16,0,0),(1,0,1)]
    p=tuple(report["clean_conditional"]["minimizers"][0])
    labels=cases["clean_conditional"]
    base=predicted[p]
    diff=[i for i,(a,b) in enumerate(zip(base,labels)) if a!=b]
    assert diff==[25]
    noisy=list(base)
    noisy[diff[0]]=labels[diff[0]]
    assert tuple(noisy)==labels
    heldout=set(itertools.product(range(-15,16),repeat=3))-set(observed_inputs)
    probes=sorted((v for v in heldout if eval_recipe(p,v)!=conditional(v)),
        key=lambda v:(sum(abs(x) for x in v),v))
    assert probes
    print(json.dumps({"status":"OFFLINE_OBSERVATIONAL_AMBIGUITY_NOT_NATIVE_DIAGNOSIS",
        "grammar":len(recipes),"observed_records":len(observed_inputs),"cases":report,
        "ambiguity":{"in_grammar_recipe":p,"clean_conditional_same_observations":True,
            "single_corrupted_record":{"index":diff[0],"input":observed_inputs[diff[0]],
                "recipe_truth":base[diff[0]],"observed":labels[diff[0]]},
            "heldout_domain":len(heldout),"discriminating_inputs":len(probes),
            "examples":[{"input":v,"recipe":eval_recipe(p,v),"conditional":conditional(v)}
                for v in probes[:12]]}},indent=2))

if __name__=="__main__":
    main()
