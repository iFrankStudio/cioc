"""U24c: observer-only mediation readback from frozen U24b paired artifacts."""
import json
import sys
from pathlib import Path
import r24nt_factorial as t
import r24nu6_restart as u6
import r24nu10_provisional as u10

KEY=(6,0,0)

def audit(enabled,masked,paired):
    pair=json.loads(Path(paired).read_text())
    assert pair["status"]=="EXPOSED_PROXIMAL_CAUSAL_CONSUMPTION"
    exposure=pair["first_positive"]
    a,b=map(t.load,(enabled,masked))
    ax,bx=map(u6.exposures,(enabled,masked))
    ap,bp=map(u10.publications,(enabled,masked))
    assert a[1].keys()==b[1].keys()
    ar,br=a[0][KEY],b[0][KEY]
    epochs=sorted(set(ar)|set(br))
    def state(d,x,p,e):
        k=(*KEY,e)
        row=d[0][KEY].get(e)
        if row is None:return None
        return {"behavior":t.behavior(row),"queries":d[2].get(k,[]),
                "restart":x.get(k),"publication":p.get(k),"decision":d[4].get(k),
                "cumulative_world_cost":int(row["cumulative_world_cost"])}
    changes=[]
    for e in epochs:
        k=(*KEY,e)
        x,y=state(a,ax,ap,e),state(b,bx,bp,e)
        if e<exposure:
            assert ar.get(e)==br.get(e),(e,"pre-exposure row drift")
            assert x==y,(e,"pre-exposure state drift")
        if x==y:continue
        if x is None or y is None:
            changes.append({"epoch":e,"censored":True,"enabled":x,"masked":y})
            continue
        diff={f:[x["behavior"][f],y["behavior"][f]] for f in t.BEHAVIOR
              if x["behavior"][f]!=y["behavior"][f]}
        record={"epoch":e,"behavior_diff":diff,
                "world_cost_delta":x["cumulative_world_cost"]-y["cumulative_world_cost"]}
        for k in ("queries","restart","publication","decision"):
            if x[k]!=y[k]:record[k]=[x[k],y[k]]
        if diff or any(k in record for k in ("queries","restart","publication","decision")):
            changes.append(record)
    costs=[e for e in epochs if e in ar and e in br and ar[e]["cumulative_world_cost"]!=br[e]["cumulative_world_cost"]]
    def metrics(d,x,p):
        rows=d[0][KEY]
        return {"sales":[e for e,r in sorted(rows.items()) if r["sold"]=="true"],
                "post_scope_terminal_conflicts":[{"epoch":e,**{f:r[f] for f in ("deferred","feedback_mismatch","restored","saved","markers","sold")}}
                    for e,r in sorted(rows.items()) if e>exposure and int(r["terminal_conflict"])],
                "post_scope_restarts":[{"epoch":k[3],**v} for k,v in sorted(x.items()) if k[:3]==KEY and k[3]>exposure],
                "post_scope_publications":[{"epoch":k[3],**v} for k,v in sorted(p.items()) if k[:3]==KEY and k[3]>exposure],
                "censoring":d[3][KEY]}
    delta={f:int(a[1][KEY][f])-int(b[1][KEY][f]) for f in pair["enabled_minus_masked"]}
    assert delta==pair["enabled_minus_masked"]
    post=[r for r in changes if r["epoch"]>exposure]
    print(json.dumps({"status":"FROZEN_MEDIATION_READBACK_NOT_CAUSAL_MEDIATION",
        "first_positive":exposure,"exact_prepositive_rows":True,
        "first_paid_cost_difference":min(costs) if costs else None,
        "first_postpositive_behavior_difference":post[0]["epoch"] if post else None,
        "changed_behavior":changes,"enabled":metrics(a,ax,ap),"masked":metrics(b,bx,bp),
        "life_delta":delta},indent=2))

if __name__=="__main__":
    audit(*sys.argv[1:])
