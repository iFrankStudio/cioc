"""U27e: size a pinned-prefix quotient on frozen U27d graph, never deploy it."""
import json
import re
import sys
from collections import Counter
from pathlib import Path

PIN=2181
REFLECTIVE={"PatchNext","ReadNext","PatchConst","CloneNode"}

def parse(log):
    nodes={}
    sizes=[]
    for line in Path(log).read_text().splitlines():
        if line.startswith("U27D GRAPH "):
            sizes.append(int(line.split("nodes=")[1]))
        if line.startswith("U27D NODE "):
            m=re.fullmatch(r"U27D NODE pc=(\d+) op=(.*)",line)
            assert m
            pc=int(m[1])
            assert pc not in nodes
            raw=m[2]
            if raw=="Halt":
                nodes[pc]=("Halt",(),())
                continue
            op=re.fullmatch(r"(\w+) \{ (.*) \}",raw)
            assert op,(pc,raw)
            name=op[1]
            payload=[];edges=[]
            for field in op[2].split(", "):
                k,v=field.split(": ")
                value=int(v)
                (edges if k in ("next","nonzero","zero") else payload).append((k,value))
            assert tuple(k for k,_ in edges)==(("nonzero","zero") if name=="Branch" else ("next",)),(pc,raw)
            nodes[pc]=(name,tuple(payload),tuple(edges))
    assert sizes==[3861] and set(nodes)==set(range(sizes[0]))
    return [nodes[i] for i in range(sizes[0])]

def mapped(node,classes):
    name,payload,edges=node
    return name,payload,tuple((k,classes[v]) for k,v in edges)

def quotient(nodes):
    n=len(nodes)
    classes=list(range(PIN))+[PIN]*(n-PIN)
    rounds=0
    while True:
        table={}
        nxt=list(range(PIN))
        for pc in range(PIN,n):
            key=(classes[pc],mapped(nodes[pc],classes))
            if key not in table: table[key]=PIN+len(table)
            nxt.append(table[key])
        rounds+=1
        if nxt==classes:break
        classes=nxt
        assert rounds<=n+1
    compact={}
    representatives={}
    for pc,node in enumerate(nodes):
        k=classes[pc]
        v=mapped(node,classes)
        if k in compact:assert compact[k]==v
        else:compact[k]=v;representatives[k]=pc
    assert list(classes[:PIN])==list(range(PIN))
    assert set(compact)==set(range(len(compact)))
    for pc,node in enumerate(nodes):
        assert compact[classes[pc]]==mapped(node,classes)
        assert all(0<=v<len(compact) for _,v in compact[classes[pc]][2])
    return classes,compact,representatives,rounds

def audit(log):
    nodes=parse(log)
    n=len(nodes)
    reflect=[pc for pc,(name,_,_) in enumerate(nodes) if name in REFLECTIVE or name.startswith("Graph")]
    assert reflect==[913,925]
    # Frozen source-chain evidence; these are not a global range proof.
    for pc,reg,value in [(893,0,932),(909,0,935),(924,2,933)]:
        name,payload,_=nodes[pc]
        assert name=="Const" and dict(payload)=={"dst":reg,"value":value}
    assert all(nodes[pc][0] in ("Add","Sub","LessThan") for pc in range(935,965))
    classes,compact,reps,rounds=quotient(nodes)
    literal=[]
    for pc,(name,payload,_) in enumerate(nodes):
        if name=="Const":
            p=dict(payload);v=p["value"]
            if PIN<=v<n:
                literal.append({"pc":pc,"register":p["dst"],"value":v,
                    "mapped_candidate":classes[v],"changed":classes[v]!=v})
    bands={}
    for lo in range(PIN,n,256):
        end=min(n,lo+256)
        bands[lo]={"original":end-lo,
            "retained_representatives":sum(lo<=pc<end for pc in reps.values()),
            "merged":sum(reps[classes[pc]]!=pc for pc in range(lo,end))}
    summary={"status":"STATIC_QUOTIENT_FEASIBILITY_ONLY",
        "installed":n,"pinned":PIN,"tail_original":n-PIN,
        "tail_compact":len(compact)-PIN,"compact":len(compact),
        "saved":n-len(compact),"rounds":rounds,
        "reflective_sites":reflect,"tail_literal_candidates":len(literal),
        "changed_tail_literal_candidates":sum(x["changed"] for x in literal),
        "bands":bands}
    print(json.dumps({**summary,"literal_candidates":literal,
        "mapping":classes,
        "quotient_nodes":[{"pc":i,"representative":reps[i],"op":compact[i]} for i in range(len(compact))]},indent=2))

if __name__=="__main__":
    assert len(sys.argv)==2
    audit(sys.argv[1])
