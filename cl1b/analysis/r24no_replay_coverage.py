"""R24N-O: passive measurement of terminal replay coverage, not a policy."""
import json
import sys
from collections import defaultdict
from pathlib import Path

import r24nl_terminal_latch as l

def instrument():
    l.instrument()
    append_trace()

def append_trace():
    d=l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    old="set(&mut w,v,response);queries.push(input);"
    new='println!("R24NO QUERY arm={arm} stream={stream} advance={advance} epoch={epoch} target={index} seq={} replay={restoring} input={},{},{} truth={} observed={response} noisy={noise}",queries.len(),input[0],input[1],input[2],target(p,input));'+old
    p.write_text(d.change(p.read_text(),[(old,new)]))

def coverage(path,mode,pattern="stationary",revert_epoch=24):
    assert mode in ("persistent","recovering")
    assert pattern in ("stationary","migrating","reverting")
    assert 16<revert_epoch<30
    base=l.prior.prior.prior.prior.prior.prior.previous.base
    rows=[]
    queries=defaultdict(list)
    censored=set()
    request_key=lambda x:(*base.key(x),int(x["epoch"]))
    for line in Path(path).read_text().splitlines():
        if line.startswith("R24NL SALE "):
            rows.append(base.fields(line))
        elif line.startswith("R24NL CENSORED "):
            censored.add(request_key(base.fields(line)))
        elif line.startswith("R24NO QUERY "):
            q=base.fields(line)
            queries[request_key(q)].append(q)
    completed={request_key(x) for x in rows}
    assert len(completed)==len(rows)
    assert set(queries)<=completed|censored
    for x in rows:
        qq=queries.get(request_key(x),[])
        assert [int(q["seq"]) for q in qq]==list(range(len(qq)))
        assert len({q["input"] for q in qq})==len(qq)<=16
        assert all(q["target"]==x["target"] for q in qq)
        assert all(q["replay"] in ("true","false") and q["noisy"] in ("true","false") for q in qq)
        assert sum(q["replay"]=="true" for q in qq)==int(x["replay_queries"])
        assert sum(q["noisy"]=="true" for q in qq)==int(x["noisy"])
        for q in qq:
            assert len(tuple(map(int,q["input"].split(","))))==3
            assert int(q["observed"])-int(q["truth"])==int(q["noisy"]=="true")
            epoch=int(x["epoch"])
            moved=(pattern=="migrating" and epoch>=16) or (pattern=="reverting" and 16<=epoch<revert_epoch)
            fault_input="-9,1,-9" if moved else "9,1,-6"
            expected_noise=x["fault_epoch"]=="true" and q["input"]==fault_input
            assert (q["noisy"]=="true")==expected_noise
    lives=defaultdict(list)
    for x in rows:
        lives[base.key(x)].append(x)
    report=[]
    for key,rr in sorted(lives.items()):
        rr.sort(key=lambda x:int(x["epoch"]))
        terminal=None
        episodes=[]
        for x in rr:
            qq=queries.get(request_key(x),[])
            replay=[q["input"] for q in qq if q["replay"]=="true"]
            fresh=[q["input"] for q in qq if q["replay"]=="false"]
            if int(x["terminal_marked"]):
                terminal={"epoch":int(x["epoch"]),"ordinal":int(x["restored_ordinal"]),
                          "terminal_replay":replay,"terminal_fresh":fresh,"pauses":[]}
                episodes.append(terminal)
            if terminal is not None and int(x["paused"]):
                terminal["pauses"].append({"epoch":int(x["epoch"]),"replay":replay,"fresh":fresh,
                     "terminal_fresh_not_replayed":sorted(set(terminal["terminal_fresh"])-set(replay))})
            if int(x["terminal_conflict"]):
                if terminal is not None: terminal["conflict_epoch"]=int(x["epoch"])
                if not int(x["deferred"]): terminal=None
            if int(x["saved"]): terminal=None
        report.append({"key":key,"terminal_episodes":episodes,
                       "queries":sum(len(queries.get(request_key(x),[])) for x in rr),
                       "terminal_events":sum(int(x["terminal_marked"]) for x in rr),
                       "pauses":sum(int(x["paused"]) for x in rr)})
    print(json.dumps({"status":"PASSIVE_COVERAGE_ACCOUNTING_ONLY","mode":mode,"pattern":pattern,
        "revert_epoch":revert_epoch if pattern=="reverting" else None,
        "completed":len(rows),"censored":len(censored),
        "query_records":sum(map(len,queries.values())),"lives":report},indent=2))

if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==4 and sys.argv[1]=="coverage": coverage(sys.argv[2],sys.argv[3])
    else: raise SystemExit("usage: instrument | coverage LOG MODE")
