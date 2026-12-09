"""R24N-S: isolated terminal-history deferral intervention."""
import json
import sys
from collections import defaultdict
from pathlib import Path
import r24nr_recurrence_timing as r

def instrument(case, variant):
    assert case in r.CASES and variant in ("control", "flipped")
    r.instrument(case)
    if variant == "flipped":
        d = r.l.prior.prior.prior.prior.prior.prior
        h = d.HELPER
        p = d.previous.base.SOURCE
        h.write_text(d.change(h.read_text(), [
            ("if arm==7||arm==8{Op::Read{dst:0,address:3,next:history_branch}}",
             "if arm==6||arm==7{Op::Read{dst:0,address:3,next:history_branch}}")]))
        # Observer assertion only.
        p.write_text(d.change(p.read_text(), [
            ("if arm==7||arm==8{assert_eq!(valid,0);}",
             "if arm==6||arm==7{assert_eq!(valid,0);}")]))
def audit(path, case, variant):
    assert case in r.CASES and variant in ("control", "flipped")
    r.l.audit(path,"recovering",r.p.CUTOFF,r.n.EXTRA,
              flipped_deferral=variant=="flipped")

def records(path):
    base = r.l.prior.prior.prior.prior.prior.prior.previous.base
    rows, lives, queries, other = defaultdict(dict), {}, defaultdict(list), defaultdict(list)
    for line in Path(path).read_text().splitlines():
        if not line.startswith(("R24NL SALE ","R24NL LIFE ","R24NO QUERY ","R24NL FULL ","R24NL CENSORED ")):
            continue
        x=base.fields(line)
        k=base.key(x)
        if line.startswith("R24NL LIFE "):
            assert k not in lives
            lives[k]=x
        elif line.startswith("R24NL SALE "):
            e=int(x["epoch"])
            assert e not in rows[k]
            rows[k][e]=x
        elif line.startswith("R24NO QUERY "):
            queries[(*k,int(x["epoch"]))].append(x)
        else:
            other[k].append(x)
    assert len(lives)==36
    return rows,lives,queries,other

def compare(control, flipped, case):
    a,al,aq,ao=records(control)
    b,bl,bq,bo=records(flipped)
    assert al.keys()==bl.keys()
    report=[]
    for k in sorted(al):
        ar,br=a[k],b[k]
        epochs=sorted(set(ar)|set(br))
        if k[0] not in (6,8):
            assert ar==br and al[k]==bl[k] and ao[k]==bo[k]
            assert all(aq.get((*k,e),[])==bq.get((*k,e),[]) for e in epochs)
            continue
        exposure=next((e for e,x in sorted(ar.items()) if int(x["feedback_mismatch"])),None)
        for e in epochs:
            if exposure is not None and e>=exposure: break
            assert ar.get(e)==br.get(e)
            assert aq.get((*k,e),[])==bq.get((*k,e),[])
        if exposure is not None:
            assert exposure in br and int(br[exposure]["feedback_mismatch"])
            assert aq.get((*k,exposure),[])==bq.get((*k,exposure),[])
        def metrics(rr,life,qq):
            hard=[(e,x) for e,x in sorted(rr.items()) if e>=30 and x["target"]=="1"]
            return {"hard_completed":len(hard),"hard_sales":sum(x["sold"]=="true" for e,x in hard),
                "first_hard_sale":next((e for e,x in hard if x["sold"]=="true"),None),
                "first_fresh_query":next((e for e,x in hard if any(q["replay"]=="false" for q in qq.get((*k,e),[]))),None),
                "world_spent":int(life["world_spent"]),"correct_sales":int(life["correct_sales"]),
                "terminal_conflicts":[[e,int(x["deferred"])] for e,x in sorted(rr.items()) if int(x["terminal_conflict"])],
                "mismatches":[[e,int(x["deferred"])] for e,x in sorted(rr.items()) if int(x["feedback_mismatch"])],
                "pauses":[e for e,x in sorted(rr.items()) if int(x["paused"])],
                "terminal_marks":[e for e,x in sorted(rr.items()) if int(x["terminal_marked"])]}
        report.append({"key":k,"first_changed_opcode_exposure":exposure,
            "first_sale_record_difference":next((e for e in epochs if ar.get(e)!=br.get(e)),None),
            "control":metrics(ar,al[k],aq),"flipped":metrics(br,bl[k],bq)})
    assert len(report)==8
    print(json.dumps({"status":"MATCHED_ACCOUNTING_NOT_CAUSAL_ACCEPTANCE","case":case,"pairs":report},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE VARIANT | audit LOG CASE VARIANT | compare CONTROL FLIPPED CASE")
