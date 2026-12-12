"""U27d: observer-only residency audit of the actual U24b enabled life."""
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path
import r24nu24b_positive_only_policy as u24b
import r24nu6_restart as u6
import r24nu10_provisional as u10
import r24nt_factorial as t

def instrument():
    u24b.instrument("enabled")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("  let u10_pcs:Vec<usize>",r"""
  let mut u27d_counts=vec![0_u64;code.len()];
  if u21_treated{
   println!("U27D GRAPH nodes={}",code.len());
   for (pc,op) in code.iter().enumerate(){println!("U27D NODE pc={pc} op={op:?}");}
  }
  let u10_pcs:Vec<usize>"""),
        ("    let ev=w.events().last().unwrap().clone();",r"""    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     assert!(ev.pc<u27d_counts.len(),"seller grew beyond initial graph");
     u27d_counts[ev.pc]+=1;
    }"""),
        ("   if training{sunk+=total-start;",r"""   if u21_treated{
    let pcs=u27d_counts.iter().enumerate().filter(|(_,n)|**n>0)
     .map(|(pc,n)|format!("{pc}:{n}")).collect::<Vec<_>>().join(",");
    println!("U27D REQUEST epoch={epoch} paid={} pcs={pcs}",u27d_counts.iter().sum::<u64>());
    u27d_counts.fill(0);
   }
   if training{sunk+=total-start;""")
    ]))

def band(pc):
    # Keep original actor/extension boundary explicit.
    start=0 if pc<2181 else 2181
    return start+((pc-start)//256)*256

def audit(log,frozen):
    a,b=t.load(log),t.load(frozen)
    assert a==b,"parsed lifecycle changed"
    assert u6.exposures(log)==u6.exposures(frozen)
    assert u10.publications(log)==u10.publications(frozen)
    lines=Path(log).read_text().splitlines()
    ref=Path(frozen).read_text().splitlines()
    prefixes=("U24B ","U23DA SCOPE ","U22A RESOURCE ")
    assert [l for l in lines if l.startswith(prefixes)]==[l for l in ref if l.startswith(prefixes)]
    graph=[l for l in lines if l.startswith("U27D GRAPH ")]
    assert len(graph)==1
    n=int(graph[0].split("nodes=")[1])
    nodes={}
    for line in lines:
        if line.startswith("U27D NODE "):
            m=re.fullmatch(r"U27D NODE pc=(\d+) op=(.*)",line)
            pc,op=int(m[1]),m[2]
            assert pc not in nodes
            nodes[pc]=op
    assert set(nodes)==set(range(n))
    opcodes=Counter()
    bands=defaultdict(lambda:{"installed":0,"opcodes":Counter(),"incoming_cross":0,"outgoing_cross":0})
    cross=Counter()
    reflective=[]
    literal_candidates=[]
    for pc,op in nodes.items():
        name=op.split(" ",1)[0]
        opcodes[name]+=1
        row=bands[band(pc)]
        row["installed"]+=1;row["opcodes"][name]+=1
        if name in ("PatchNext","ReadNext","PatchConst","CloneNode") or name.startswith("Graph"):
            reflective.append({"pc":pc,"op":op})
        for target in map(int,re.findall(r"\b(?:next|zero|nonzero): (\d+)",op)):
            assert 0<=target<n,(pc,target)
            x,y=band(pc),band(target)
            if x!=y:
                cross[(x,y)]+=1
                bands[x]["outgoing_cross"]+=1
                bands[y]["incoming_cross"]+=1
        if name=="Const":
            m=re.search(r"\bvalue: (-?\d+)",op)
            if m and 0<=int(m[1])<n:
                literal_candidates.append({"pc":pc,"value":int(m[1])})
    requests={}
    for line in lines:
        if line.startswith("U27D REQUEST "):
            m=re.fullmatch(r"U27D REQUEST epoch=(\d+) paid=(\d+) pcs=(.*)",line)
            epoch,paid=int(m[1]),int(m[2])
            assert epoch not in requests
            counts={int(k):int(v) for k,v in (s.split(":") for s in m[3].split(",") if s)}
            assert all(0<=pc<n and count>0 for pc,count in counts.items())
            assert sum(counts.values())==paid
            requests[epoch]=counts
    assert requests
    scope=[l for l in lines if l.startswith("U23DA SCOPE ")]
    assert len(scope)==1
    positive=int(re.search(r"epoch=(\d+)",scope[0])[1])
    all_counts=Counter()
    by_phase={p:Counter() for p in ("pre","positive","post")}
    for epoch,counts in requests.items():
        all_counts.update(counts)
        by_phase["pre" if epoch<positive else "positive" if epoch==positive else "post"].update(counts)
    expected=int(a[1][u24b.KEY]["seller_steps"])
    observed=sum(all_counts.values())
    assert observed==expected,(observed,expected)
    for start,row in bands.items():
        pcs=[pc for pc in all_counts if band(pc)==start]
        row["visited"]=len(pcs)
        row["attempts"]=sum(all_counts[pc] for pc in pcs)
        row["phases"]={p:{"visited":sum(band(pc)==start for pc in counts),
                          "attempts":sum(v for pc,v in counts.items() if band(pc)==start)}
                       for p,counts in by_phase.items()}
    print(json.dumps({"status":"OBSERVED_LIFECYCLE_RESIDENCY_NOT_RELOCATION_PROOF",
        "nodes":n,"visited":len(all_counts),"unvisited":n-len(all_counts),
        "paid":observed,"positive_epoch":positive,"requests":len(requests),
        "opcodes":opcodes,"bands":dict(sorted(bands.items())),
        "cross_edges":[{"from":x,"to":y,"count":v} for (x,y),v in sorted(cross.items())],
        "reflective_sites":reflective,"potential_pc_literals":len(literal_candidates),
        "potential_pc_literal_sites":literal_candidates,
        "request_coverage":[{"epoch":e,"visited":len(c),"paid":sum(c.values())} for e,c in sorted(requests.items())]},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN")
