"""R24N-U1: demand-order intervention independent of fault recurrence."""
import contextlib
import io
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path
import r24nt_factorial as t
import r24nk_recovery_horizon as k
import r24nn_late_recovery as n

CASES=("return24","return27")
PROFILES=("early","late")
SWAPS={"early":((23,24),(26,27)), "late":((24,25),(27,28))}
BASE_STREAMS=([0,0,0,0,1,0,1,0,1,2,1,0,1,3,1,0,1,2,1,3,1,1],
              [1,0,0,0,0,1,0,1,0,2,1,0,1,3,1,0,1,2,1,3,1,1])

def streams(profile):
    assert profile in (*PROFILES,"baseline")
    result=[s+k.SUFFIX+[0,0,1]*n.EXTRA for s in BASE_STREAMS]
    for s in result:
        for a,b in SWAPS.get(profile,()):
            assert {s[a],s[b]}=={0,1}
            s[a],s[b]=s[b],s[a]
        assert len(s)==64 and sum(x==1 for x in s[30:])==12
    return result

def render(ss):
    return " let streams=["+",".join("["+str(s[0])+"_usize,"+",".join(map(str,s[1:]))+"]" for s in ss)+"];"

def instrument(case,profile,variant):
    assert case in CASES and profile in PROFILES and variant in t.VARIANTS
    t.instrument(case,variant)
    d=t.s.r.l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    tail=","+",".join(map(str,[0,0,1]*n.EXTRA))
    original=k.NEW.replace("],[",tail+"],[").replace("]];",tail+"]];")
    assert render(streams("baseline"))==original
    p.write_text(d.change(p.read_text(),[(original,render(streams(profile)))]))

def audit(path,case,profile,variant):
    assert case in CASES and profile in PROFILES and variant in t.VARIANTS
    t.s.r.l.audit(path,"recovering",30,n.EXTRA,flipped_deferral=variant=="flipped",
                  factorial=variant in ("00","01","10","11"),streams_override=streams(profile))
    rows,lives,queries,other,decisions,markers=t.load(path)
    assert all(len(rows[key])==64 and int(life["stranded"])==0 for key,life in lives.items())
    for key,rr in rows.items():
        for e,x in rr.items():
            qq=queries.get((*key,e),[])
            assert [int(q["seq"]) for q in qq]==list(range(len(qq)))
            assert len({q["input"] for q in qq})==len(qq)<=16
            assert sum(q["replay"]=="true" for q in qq)==int(x["replay_queries"])
            assert sum(q["noisy"]=="true" for q in qq)==int(x["noisy"])
            fault_input="-9,1,-9" if 16<=e<int(case[6:]) else "9,1,-6"
            for q in qq:
                assert q["target"]==x["target"]
                assert q["replay"] in ("true","false") and q["noisy"] in ("true","false")
                noisy=x["fault_epoch"]=="true" and q["input"]==fault_input
                assert (q["noisy"]=="true")==noisy
                assert int(q["observed"])-int(q["truth"])==int(noisy)
    if variant in ("control","flipped"):
        assert not decisions and not markers
        return
    assert markers.keys()==lives.keys()
    expected=set()
    for key in lives:
        seen=pub=0
        for e,x in sorted(rows[key].items()):
            if key[0] in (6,8) and int(x["terminal_conflict"]):
                dk=(*key,e);expected.add(dk);z=decisions[dk]
                assert z["publication"]==pub and z["seen"]==seen
                assert z["permit"]==int(variant[seen]) and z["retry"] in (0,1)
                assert z["deferred"]==int(z["permit"]==1 and z["retry"]==0)==int(x["deferred"])
                seen=1
            pub+=int(x["saved"])
        assert markers[key]==seen
    assert decisions.keys()==expected

def observation(data,key,e):
    rows,lives,queries,other,decisions,markers=data
    def q(tick):
        return tuple((x["input"],int(x["observed"]),x["replay"]) for x in queries.get((*key,tick),[]))
    d=decisions[(*key,e)]
    history=tuple((z["seen"],z["retry"],z["deferred"],q(tick))
                  for (*life,tick),z in sorted(decisions.items()) if tuple(life)==key and tick<e)
    prior=tuple(q(tick) for tick in range(e) if q(tick))
    local=(d["seen"],d["retry"],q(e),history)
    return local,sum(map(len,prior)),prior

def compare(folder,baseline):
    pairs=[]
    for case in CASES:
        for profile in ("baseline",*PROFILES):
            root=baseline if profile=="baseline" else folder
            tag=case if profile=="baseline" else f"{profile}-{case}"
            buf=io.StringIO()
            with contextlib.redirect_stdout(buf):
                t.compare(root,tag)
            report=json.loads(buf.getvalue())
            assert report["status"]=="FACTORIAL_GATES_PASS_NOT_AUTONOMOUS_LEARNING"
            data={v:t.load(Path(root)/f"r24nt-{tag}-{v}"/"native.log") for v in ("00","01","10","11")}
            for p in report["pairs"]:
                key=tuple(p["key"]);a,b,e=p["a"],p["b"],p["exposure"]
                p.update(case=case,profile=profile)
                if e is not None:
                    obs=observation(data[a],key,e)
                    assert obs==observation(data[b],key,e)
                    p["observation"]=obs
                pairs.append(p)
    assert len(pairs)==192
    groups=defaultdict(list)
    for p in pairs:
        if p["exposure"] is None: continue
        local,count,full=p["observation"]
        delta=p["b_metrics"]["hard_sales"]-p["a_metrics"]["hard_sales"]
        for name,feature in (("local",local),("count_only",count),("local_plus_count",(local,count)),("local_plus_history",(local,full))):
            groups[name,p["a"],p["b"],feature].append((p["case"],p["profile"],tuple(p["key"]),delta))
    mixed=[]
    for (name,a,b,feature),items in groups.items():
        ds=[x[3] for x in items]
        if min(ds)<0<max(ds):
            mixed.append({"feature":name,"edge":a+"->"+b,"items":items,
                          "cross_recurrence":len({x[0] for x in items})>1,
                          "cross_profile":len({x[1] for x in items})>1,
                          "minimum_regret":min(sum(max(0,d) for d in ds),sum(max(0,-d) for d in ds))})
    by_key=defaultdict(list)
    for p in pairs:
        by_key[p["case"],tuple(p["key"]),p["a"],p["b"]].append(p)
    changes=[]
    for (case,key,a,b),ps in by_key.items():
        assert len(ps)==3
        old=next(p for p in ps if p["profile"]=="baseline")
        for p in ps:
            if p is old: continue
            changes.append({"case":case,"key":key,"edge":a+"->"+b,"profile":p["profile"],
                "baseline_exposure":old["exposure"],"exposure":p["exposure"],
                "baseline_count":old["observation"][1] if old["exposure"] is not None else None,
                "count":p["observation"][1] if p["exposure"] is not None else None,
                "baseline_delta":old["b_metrics"]["hard_sales"]-old["a_metrics"]["hard_sales"],
                "delta":p["b_metrics"]["hard_sales"]-p["a_metrics"]["hard_sales"]})
    print(json.dumps({"status":"PAIRED_GATES_PASS_DECONFOUNDING_NOT_ESTABLISHED",
        "exposures":[{"case":c,"profile":pr,"edge":a+"->"+b,"exposed":e,"n":v}
            for (c,pr,a,b,e),v in Counter((p["case"],p["profile"],p["a"],p["b"],p["exposure"] is not None) for p in pairs).items()],
        "mixed_sign_groups":mixed,"matched_count_changes":changes,"pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE PROFILE VARIANT | audit LOG CASE PROFILE VARIANT | compare NEW BASELINE")
