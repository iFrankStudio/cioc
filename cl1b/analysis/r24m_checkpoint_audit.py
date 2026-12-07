"""Checkpoint dependency audit of frozen R24M trajectories, observer only."""
import json
import sys
from pathlib import Path
import r24m_frontier_observer as frontier
PATCHES=[
  [
    "   let mut obs_rows:Vec<String>=Vec::new();",
    "   let mut obs_rows:Vec<String>=Vec::new();\n   let mut checkpoint_ordinal=0_u64;\n   let mut checkpoint_tracking=false;\n   let mut checkpoint_reads=std::collections::BTreeMap::<i64,Option<i64>>::new();\n   let mut checkpoint_writes=std::collections::BTreeSet::<i64>::new();\n   let mut checkpoint_external_writes=std::collections::BTreeSet::<i64>::new();\n   let mut checkpoint_senses=0_u64;\n   let mut checkpoint_start=0_u64;"
  ],
  [
    "    assert!(w.step());total+=1;",
    "    let checkpoint_access=if checkpoint_tracking {\n     let p=w.process(1).unwrap();\n     match &p.code.nodes[p.pc] {\n      Op::Read{address,..}=>Some((0_i64,p.registers[*address],w.cell(p.registers[*address]))),\n      Op::Write{address,..}=>Some((1_i64,p.registers[*address],None)),\n      Op::SenseOwnCredits{..}=>Some((2_i64,0,None)),\n      _=>None,\n     }\n    }else{None};\n    assert!(w.step());total+=1;"
  ],
  [
    "     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}",
    "     if checkpoint_tracking {\n      if let Some((kind,key,value))=checkpoint_access {\n       match kind {\n        0=>{if !checkpoint_writes.contains(&key){checkpoint_reads.entry(key).or_insert(value);}},\n        1=>{checkpoint_writes.insert(key);},\n        2=>{checkpoint_senses+=1;},\n        _=>unreachable!(),\n       }\n      }\n     }\n     if ev.pc==2193&&index==1&&(obs_markers==1529||obs_markers==1767) {\n      let p=w.process(1).unwrap();\n      let next=p.pc;\n      assert!(next==549||next==1906);\n      let cells=(0..=3002_i64).filter_map(|k|w.cell(k).map(|v|format!(\"{k}:{v}\"))).collect::<Vec<_>>().join(\",\");\n      let regs=p.registers.iter().map(|v|v.to_string()).collect::<Vec<_>>().join(\",\");\n      let inputs=queries.iter().map(|x: &[i64;3]|format!(\"{},{},{}\",x[0],x[1],x[2])).collect::<Vec<_>>().join(\";\");\n      use std::io::Write;\n      let mut checkpoint_file=std::fs::OpenOptions::new().create(true).append(true).open(std::env::var(\"R24M_CHECKPOINT_LOG\").unwrap()).unwrap();\n      writeln!(checkpoint_file,\"R24M CHECKPOINT arm={arm} stream={stream} advance={advance} epoch={epoch} ordinal={obs_markers} next={next} credits={} query_count={} regs={regs} query_inputs=[{inputs}] cells=[{cells}]\",p.credits,queries.len()).unwrap();\n      if obs_markers==1529&&next==549 {\n       assert!(!checkpoint_tracking);\n       checkpoint_tracking=true;checkpoint_ordinal=obs_markers;checkpoint_start=seller_steps;\n      }else if obs_markers==1767&&checkpoint_tracking{\n       let reads=checkpoint_reads.iter().map(|(k,v)|format!(\"{k}:{}\",v.map(|x|x.to_string()).unwrap_or(\"absent\".to_string()))).collect::<Vec<_>>().join(\",\");\n       let external=checkpoint_external_writes.iter().map(|k|k.to_string()).collect::<Vec<_>>().join(\",\");\n       let writes=checkpoint_writes.iter().map(|k|k.to_string()).collect::<Vec<_>>().join(\",\");\n       writeln!(checkpoint_file,\"R24M DEPENDENCIES arm={arm} stream={stream} advance={advance} epoch={epoch} start={checkpoint_ordinal} end={obs_markers} steps={} senses={checkpoint_senses} reads=[{reads}] writes=[{writes}] external_writes=[{external}]\",seller_steps-checkpoint_start).unwrap();\n       checkpoint_tracking=false;\n      }\n     }\n     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}"
  ],
  [
    "set(&mut w,v,target(p,input));queries.push(input);",
    "set(&mut w,v,target(p,input));if checkpoint_tracking{checkpoint_external_writes.insert(v);checkpoint_writes.insert(v);}queries.push(input);"
  ]
]
def instrument():
    frontier.instrument()
    s=frontier.pilot.SOURCE.read_text()
    for a,b in PATCHES:
        assert s.count(a)==1
        s=s.replace(a,b,1)
    frontier.pilot.SOURCE.write_text(s)
def fields(line):
    return dict(x.split("=",1) for x in line.split()[2:])
def key(x):
    return tuple(int(x[k]) for k in ("arm","stream","advance","epoch"))
def mapping(v):
    assert v.startswith("[") and v.endswith("]")
    return {int(k):None if n=="absent" else int(n) for k,n in (t.split(":") for t in v[1:-1].split(",") if t)}
def audit(native,marker_log,checkpoint_log):
    frontier.audit(native,marker_log)
    expected=json.loads(Path("cl1b/results/CL1B-C39-R24M-FRONTIER-RESULT.json").read_text())["observer"]
    points={}
    suffixes={}
    for line in Path(checkpoint_log).read_text().splitlines():
        x=fields(line)
        k=key(x)
        if line.startswith("R24M CHECKPOINT "):
            ordinal=int(x["ordinal"])
            assert (k,ordinal) not in points
            x["cells"]=mapping(x["cells"])
            points[k,ordinal]=x
        elif line.startswith("R24M DEPENDENCIES "):
            assert k not in suffixes
            x["reads"]=mapping(x["reads"])
            x["external_writes"]=[int(v) for v in x["external_writes"][1:-1].split(",") if v]
            suffixes[k]=x
        else: raise ValueError(line)
    assert len(points)==61 # 48 checkpoints at 1529 plus 13 at 1767
    assert len(suffixes)==13
    for row in expected["summaries"]:
        k=tuple(row["key"])
        assert (k,1529) in points
        if row["markers"]==1767:
            assert points[k,1529]["next"]=="549" and points[k,1767]["next"]=="1906"
        else:
            assert points[k,1529]["next"]=="1906"
    reports=[]
    for row in expected["comparisons"]:
        prev,cur=tuple(row["previous"]),tuple(row["current"])
        ordinal=row["previous_markers"]
        a,b=points[prev,ordinal],points[cur,ordinal]
        left,right=a["cells"],b["cells"]
        changed=sorted(k for k in left.keys()|right.keys() if left.get(k)!=right.get(k))
        q_equal=a["query_inputs"]==b["query_inputs"]
        result={"previous":prev,"current":cur,"ordinal":ordinal,"previous_queries":int(a["query_count"]),"current_queries":int(b["query_count"]),"query_inputs_equal":q_equal,"query_labels_equal":all(left.get(k)==right.get(k) for k in range(2096,2160)),"changed_cells":changed}
        if ordinal==1529 and cur in suffixes:
            dep=suffixes[cur]
            reads=dep["reads"]
            assert all(0<=k<=3002 for k in reads),"dependency outside snapshot coverage"
            assert all(right.get(k)==v for k,v in reads.items()),"read-before-write not consistent with checkpoint"
            result.update({"observed_suffix_steps":int(dep["steps"]),"resource_senses":int(dep["senses"]),"external_feedback_writes":dep["external_writes"],"read_before_write":reads,"different_live_cells":sorted(k for k,v in reads.items() if left.get(k)!=v)})
        reports.append(result)
    print(json.dumps({"status":"OBSERVED_DEPENDENCIES_ONLY","checkpoints":len(points),"suffixes":len(suffixes),"comparisons":reports},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==5 and sys.argv[1]=="audit": audit(*sys.argv[2:])
    else: raise SystemExit("usage: instrument | audit NATIVE MARKERS CHECKPOINTS")
