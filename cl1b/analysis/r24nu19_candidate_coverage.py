"""U19: observer-only candidate/rejection trace on one original U17 life."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu17_correlated_agreement as u17
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t
import r24nu18r1_source_grammar as grammar
import r24nu17r1_recipe_consistency as recipe

KEY=(6,0,0)
EPOCHS=(27,30)

def instrument():
    u17.instrument("control")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("   let start=total;let mut crossed=false;",
         """   let u19_selected=arm==6&&stream==0&&advance==0&&(epoch==27||epoch==30);
   let mut u19_active=false;let mut u19_serial=0_u64;let mut u19_pending=None;
   let start=total;let mut crossed=false;"""),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u19_selected&&ev.process==1{
     let next=w.process(1).unwrap().pc;
     if (epoch==27&&ev.pc==spent_bad)||(epoch==30&&ev.pc==restored){
      u19_active=true;
      println!("R24NU19 BEGIN epoch={epoch} count315={:?} query_end={:?}",w.cell(315),w.cell(304));
     }
     if u19_active&&ev.pc==564{
      let n=w.cell(310).unwrap();
      if (0..=5).contains(&n){
       let digits:Vec<_>=(0..n).map(|i|w.cell(400+i).unwrap()).collect();
       u19_serial+=1;u19_pending=Some(u19_serial);
       println!("R24NU19 CANDIDATE epoch={epoch} id={u19_serial} phase={:?} query_end={:?} recipe={digits:?}",w.cell(300),w.cell(304));
      }else{
       u19_pending=None;
       println!("R24NU19 OTHER epoch={epoch} length={n}");
      }
     }
     if u19_active&&ev.pc==610&&next==526{
      if let Some(serial)=u19_pending.take(){
       let addr=w.cell(305).unwrap();
       println!("R24NU19 REJECT epoch={epoch} id={serial} addr={addr} a={:?} x={:?} y={:?} label={:?} observed={:?} query_end={:?}",w.cell(addr),w.cell(addr+1),w.cell(addr+2),w.cell(314),w.cell(23),w.cell(304));
      }
     }
     if u19_active&&ev.pc==623{
      if let Some(serial)=u19_pending.take(){
       println!("R24NU19 PASS epoch={epoch} id={serial} query_end={:?}",w.cell(304));
      }
     }
    }"""),
    ]))

def audit(path,reference):
    with contextlib.redirect_stdout(io.StringIO()):
        u17.audit(path,"control")
    assert t.load(path)==t.load(reference)
    for load in (u6.exposures,u10.publications):
        assert load(path)==load(reference)
    _,_,universe=grammar.grammar()
    universe=set(universe)
    train,target=recipe.fixture()
    final_labels={v:recipe.eval_recipe(target,v) for v in train}
    final_labels.update(zip(recipe.PROBES,(1,1,2)))
    parse=u6.BASE.previous.base.fields
    opt=u6.BASE.previous.base.opt
    starts={};outcomes={};begins={};other=[]
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU19 "): continue
        x=parse(line)
        e=int(x["epoch"])
        assert e in EPOCHS
        tag=line.split()[1]
        if tag=="BEGIN":
            assert e not in begins
            begins[e]=x
        elif tag=="OTHER":
            other.append(x)
        elif tag=="CANDIDATE":
            k=(e,int(x["id"]))
            assert k not in starts
            starts[k]={"recipe":tuple(json.loads(line.split(" recipe=",1)[1])),
                       "phase":opt(x["phase"]),"query_end":opt(x["query_end"])}
        elif tag in ("REJECT","PASS"):
            k=(e,int(x["id"]))
            assert k in starts and k not in outcomes
            outcomes[k]=(tag,x)
    assert set(begins)==set(EPOCHS)
    checked=set();rejected=set();excluded=[];summary=[]
    for e in EPOCHS:
        stage={k:v for k,v in starts.items() if k[0]==e}
        observed={v["recipe"] for v in stage.values()}
        # A rejection counts as a mathematical witness only when the
        # actual native observed value matches the independent evaluator
        # and the compared label belongs to the final frozen evidence.
        witnessed=set()
        for k,z in stage.items():
            p=z["recipe"]
            if p not in universe:
                excluded.append({"key":k,"reason":"outside_static_grammar","recipe":p})
                continue
            checked.add(p)
            if k not in outcomes or outcomes[k][0]!="REJECT": continue
            x=outcomes[k][1]
            v=tuple(opt(x[f]) for f in ("a","x","y"))
            label,actual=opt(x["label"]),opt(x["observed"])
            addr=int(x["addr"])
            # Address and input must both identify an evidence record.
            if 2000<=addr<2096 and (addr-2000)%4==0:
                address_ok=v==train[(addr-2000)//4]
            elif 2096<=addr<2108 and (addr-2096)%4==0:
                address_ok=v==recipe.PROBES[(addr-2096)//4]
            else:
                address_ok=False
            if address_ok and final_labels.get(v)==label and recipe.eval_recipe(p,v)==actual and actual!=label:
                witnessed.add(p);rejected.add(p)
            else:
                excluded.append({"key":k,"reason":"not_verified_final_evidence_rejection","recipe":p,"record":x})
        summary.append({"epoch":e,"starts":len(stage),"distinct":len(observed),
                        "distinct_in_grammar":len(observed&universe),
                        "verified_distinct_rejections":len(witnessed),
                        "outcomes":sum(k in outcomes for k in stage),
                        "missing_outcomes":sum(k not in outcomes for k in stage)})
    missing=sorted(universe-rejected)
    print(json.dumps({"status":"OBSERVER_COVERAGE_ONLY_NOT_ACTOR_PROOF",
                      "life":KEY,"begins":begins,"stages":summary,
                      "universe":len(universe),"distinct_admitted":len(checked),
                      "distinct_verified_rejections":len(rejected),"missing":missing,
                      "excluded":excluded,"other":other},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument | audit LOG FROZEN")
