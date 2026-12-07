"""Read-only frontier observer over the exact R24M authored pilot.
The hard-target filter is observer-only; never exposed to CIL.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path
import r24m_cost_estimate as pilot
PATCHES=[
  [
    "let start=total;let mut crossed=false;",
    "let start=total;let mut crossed=false;\n   let mut obs_markers=0_u64;\n   let mut obs_prev_marker=None::<u64>;\n   let mut obs_steps_at_marker=0_u64;\n   let mut obs_rows:Vec<String>=Vec::new();"
  ],
  [
    "     seller_steps+=1;if ev.pc==1803{hits+=1;}",
    "     seller_steps+=1;if ev.pc==1803{hits+=1;}\n     if ev.pc==417&&index==1{\n      obs_markers+=1;\n      let length=w.cell(310).unwrap_or(-1);\n      assert!((0..=5).contains(&length));\n      let active=(0..length).map(|i|w.cell(400+i).unwrap_or(-999).to_string()).collect::<Vec<_>>().join(\",\");\n      let delta=obs_prev_marker.map(|p|seller_steps-p).unwrap_or(0);\n      obs_rows.push(format!(\"R24M FRONTIER arm={arm} stream={stream} advance={advance} epoch={epoch} target={index} ordinal={obs_markers} length={length} recipe=[{active}] mode={:?} found={:?} query_count={} candidate_budget={:?} previous_interval={delta}\",w.cell(300),w.cell(301),queries.len(),w.cell(308)));\n      obs_prev_marker=Some(seller_steps);\n      obs_steps_at_marker=seller_steps;\n     }"
  ],
  [
    "     break 'life;\n    }\n    let before=",
    "     if !obs_rows.is_empty(){\n      use std::io::Write;\n      let mut f=std::fs::OpenOptions::new().create(true).append(true).open(std::env::var(\"R24M_FRONTIER_LOG\").unwrap()).unwrap();\n      for row in &obs_rows{writeln!(f,\"{row}\").unwrap();}\n     }\n     println!(\"R24M FRONTIER_END arm={arm} stream={stream} advance={advance} epoch={epoch} target={index} markers={obs_markers} tail={} outcome=censored\",if obs_markers>0{seller_steps-obs_steps_at_marker}else{0});\n     break 'life;\n    }\n    let before="
  ],
  [
    "   if training{sunk+=total-start;",
    "   if !obs_rows.is_empty(){\n    use std::io::Write;\n    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(std::env::var(\"R24M_FRONTIER_LOG\").unwrap()).unwrap();\n    for row in &obs_rows{writeln!(f,\"{row}\").unwrap();}\n   }\n   println!(\"R24M FRONTIER_END arm={arm} stream={stream} advance={advance} epoch={epoch} target={index} markers={obs_markers} tail={} outcome=complete\",if obs_markers>0{seller_steps-obs_steps_at_marker}else{0});\n   if training{sunk+=total-start;"
  ]
]

def instrument():
    pilot.instrument()
    s=pilot.SOURCE.read_text()
    for a,b in PATCHES:
        assert s.count(a)==1
        s=s.replace(a,b,1)
    pilot.SOURCE.write_text(s)

def fields(line):
    return dict(x.split("=",1) for x in line.split()[2:])

def key(x):
    return tuple(int(x[k]) for k in ("arm","stream","advance","epoch"))

def audit(native,frontier):
    lines=Path(native).read_text().splitlines()
    frozen=json.loads(Path("cl1b/results/CL1B-C39-R24M-COST-ESTIMATE-PILOT.json").read_text())["records"]
    metrics=[x.rstrip() for x in lines if x.startswith(("R24M SALE ","R24M CENSORED ","R24M FULL ","R24M LIFE "))]
    assert len(metrics)==216 and sorted(metrics)==sorted(frozen)
    requests={key(fields(x)):fields(x) for x in metrics if x.startswith("R24M SALE ")}
    ends={key(fields(x)):fields(x) for x in lines if x.startswith("R24M FRONTIER_END ")}
    assert len(ends)==len(requests)==192 and set(ends)==set(requests)
    groups=defaultdict(list)
    for line in Path(frontier).read_text().splitlines():
        assert line.startswith("R24M FRONTIER ")
        x=fields(line)
        k=key(x)
        assert k in requests and int(x["target"])==1
        groups[k].append(x)
    summaries=[]
    for k,req in sorted(requests.items()):
        end=ends[k]
        assert end["outcome"]=="complete"
        rows=groups[k]
        assert len(rows)==int(end["markers"])
        if req["target"]!="1":
            assert not rows
            continue
        assert [int(x["ordinal"]) for x in rows]==list(range(1,len(rows)+1))
        assert rows and int(rows[0]["previous_interval"])==0
        seq=[(x["length"],x["recipe"],x["mode"],x["found"],x["query_count"],x["candidate_budget"]) for x in rows]
        summaries.append({"key":k,"markers":len(rows),"sold":req["sold"],"tail":int(end["tail"]),"interval_sum":sum(int(x["previous_interval"]) for x in rows),"seq":seq})
    comparisons=[]
    for a in summaries:
        prior=[b for b in summaries if b["key"][:3]==a["key"][:3] and b["key"][3]<a["key"][3]]
        if not prior: continue
        b=prior[-1]
        n=0
        for x,y in zip(a["seq"],b["seq"]):
            if x!=y: break
            n+=1
        comparisons.append({"previous":b["key"],"current":a["key"],"same_marker_context_prefix":n,"previous_markers":b["markers"],"current_markers":a["markers"]})
    for x in summaries: del x["seq"]
    print(json.dumps({"status":"FROZEN_METRICS_MATCH","requests":len(requests),"hard_requests":len(summaries),"summaries":summaries,"comparisons":comparisons},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==4 and sys.argv[1]=="audit": audit(sys.argv[2],sys.argv[3])
    else: raise SystemExit("usage: instrument | audit NATIVE FRONTIER")
