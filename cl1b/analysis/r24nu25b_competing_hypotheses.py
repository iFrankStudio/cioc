"""U25b: offline competing families and bounded robust probe selection."""
import itertools
import json
from r24nu18r1_source_grammar import grammar
from r24nu17r1_recipe_consistency import fixture, PROBES, eval_recipe

def atom(d,v):
    a,x,y=v
    return (a,x,y,a+x,a-x,a+y,a-y,int(a<x),int(x<a))[d]

def branch(h,v):
    i,j,t,f=h
    return atom(t if v[i]==v[j] else f,v)

def select(old,new,domain):
    pairs=list(itertools.product(old,new))
    distances=[0]*len(pairs)
    selected=[]
    for _ in range(3):
        def score(v):
            ds=[n+int(eval_recipe(p,v)!=branch(h,v)) for n,(p,h) in zip(distances,pairs)]
            return min(ds),sum(ds),-sum(map(abs,v)),tuple(-x for x in v)
        v=max((v for v in domain if v not in selected),key=score)
        selected.append(v)
        distances=[n+int(eval_recipe(p,v)!=branch(h,v)) for n,(p,h) in zip(distances,pairs)]
    return selected,min(distances),max(distances)

def robust(old,new,probes):
    patterns=[(0,tuple(eval_recipe(p,v) for v in probes)) for p in old]
    patterns += [(1,tuple(branch(h,v) for v in probes)) for h in new]
    patterns=sorted(set(patterns))
    def decode(observed):
        classes={c for c,p in patterns if sum(x!=y for x,y in zip(p,observed))<=1}
        return next(iter(classes)) if len(classes)==1 else None
    cases=0;failures=0;abstentions=0
    for truth,p in patterns:
        variants={p}
        for i in range(len(p)):
            values={q[i] for _,q in patterns}
            values.add(max(values)+1)
            for value in values:
                variants.add(p[:i]+(value,)+p[i+1:])
        for obs in variants:
            got=decode(obs);cases+=1
            failures+=int(got is not None and got!=truth)
            abstentions+=int(got is None)
    a=next(p for c,p in patterns if c==0)
    b=next(p for c,p in patterns if c==1)
    return {"distinct_class_patterns":len(patterns),"bounded_trials":cases,
        "wrong_class":failures,"abstentions":abstentions,
        "persistent_spoof":{"true_class":0,"observed":b,"decoded":decode(b)},
        "example_patterns":{"old":a,"new":b}}

def main():
    _,_,recipes=grammar();train,target=fixture()
    inputs=tuple(train)+tuple(PROBES)
    family=[(i,j,t,f) for i,j in itertools.combinations(range(3),2)
            for t,f in itertools.product(range(9),repeat=2) if t!=f]
    assert len(family)==216
    domain=sorted(set(itertools.product(range(-3,4),repeat=3))-set(inputs))
    clean=tuple(eval_recipe(target,v) for v in inputs)
    cases={"clean_in_grammar":clean,"single_bad_probe":clean[:-1]+(clean[-1]+1,),
           "clean_multiply":tuple(a+x*y for a,x,y in inputs),
           "clean_parity":tuple(abs(a+x+y)%2 for a,x,y in inputs),
           "clean_product_minus":tuple(a*x-y for a,x,y in inputs),
           "clean_conditional":tuple(x if a==y else a for a,x,y in inputs)}
    def loss(p,labels,model):
        return sum(model(p,v)!=y for v,y in zip(inputs,labels))
    report={}
    for name,labels in cases.items():
        losses={p:loss(p,labels,eval_recipe) for p in recipes}
        exact=sum(n==0 for n in losses.values())
        old=[p for p,n in losses.items() if n<=1]
        new=[h for h in family if loss(h,labels,branch)==0]
        r={"old_exact":exact,"old_at_most_one_error":len(old),"new_exact":len(new)}
        report[name]=r
        if exact:
            r["status"]="OLD_MODEL_EXISTS"
        elif not old or not new:
            r["status"]="UNRESOLVED_RESTRICTED_HYPOTHESES"
        else:
            probes,minimum,maximum=select(old,new,domain)
            r.update({"status":"DISCRIMINATING" if minimum>=3 else "INSUFFICIENT_SEPARATION",
                      "probes":probes,"minimum_distance":minimum,"maximum_distance":maximum,
                      "validation":robust(old,new,probes)})
            if minimum>=3:
                assert r["validation"]["wrong_class"]==r["validation"]["abstentions"]==0
    r=report["clean_conditional"]
    assert r["old_at_most_one_error"]==r["new_exact"]==1
    assert r["minimum_distance"]==3
    assert r["validation"]["persistent_spoof"]["decoded"]==1
    print(json.dumps({"status":"OFFLINE_COMPETING_HYPOTHESES_NOT_NATIVE_DIAGNOSIS",
        "grammar":len(recipes),"extension_family":len(family),"probe_domain":len(domain),
        "historical_old_error_bound":1,"historical_new_error_bound":0,
        "additional_new_error_bound":1,"cases":report},indent=2))

if __name__=="__main__":
    main()
