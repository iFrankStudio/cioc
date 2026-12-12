"""U21f: observer-only identity and combined rejection witness census."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu21e_suffix_revalidation as e
import r24nu21c_native_capture as c
import r24nu6_restart as u6
import r24nu10_provisional as u10
import r24nt_factorial as t
import r24nu18r1_source_grammar as grammar
from r24nu17r1_recipe_consistency import eval_recipe

def instrument():
    e.instrument()
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("let mut u21_evals=0_u64;",
         "let mut u21_evals=0_u64;let mut u21f_active=false;let mut u21f_serial=0_u64;let mut u21f_pending=None;"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1&&(epoch==27||epoch==30){
     let next=w.process(1).unwrap().pc;
     if (epoch==27&&ev.pc==spent_bad)||(epoch==30&&ev.pc==restored){
      u21f_active=true;
      println!("U21F BEGIN {epoch}");
     }
     if u21f_active&&ev.pc==564{
      let n=w.cell(310).unwrap();
      if (0..=5).contains(&n){
       let mut id=1_i64;for i in 0..n{id=8*id+w.cell(400+i).unwrap();}
       u21f_serial+=1;u21f_pending=Some(u21f_serial);
       println!("U21F ADMIT {epoch} {u21f_serial} {id}");
      }else{u21f_pending=None;println!("U21F OTHER {epoch} {n}");}
     }
     if u21f_active&&ev.pc==610&&next==526{
      if let Some(serial)=u21f_pending.take(){
       let q=w.cell(305).unwrap();
       println!("U21F REJECT {epoch} {serial} {q} {} {} {} {} {}",w.cell(q).unwrap(),w.cell(q+1).unwrap(),w.cell(q+2).unwrap(),w.cell(314).unwrap(),w.cell(23).unwrap());
      }
     }
     if u21f_active&&ev.pc==623{
      if let Some(serial)=u21f_pending.take(){println!("U21F PASS {epoch} {serial}");}
     }
     if epoch==27{
      if let EventKind::CellWritten{key,value}=&ev.kind{
       if *key==4007&&*value==2{
        let q=w.cell(4010).unwrap();
        println!("U21F SUFFIX {epoch} {} {q} {} {} {} {} {}",w.cell(4000).unwrap(),w.cell(4001).unwrap(),w.cell(4002).unwrap(),w.cell(4003).unwrap(),w.cell(4004).unwrap(),w.cell(4005).unwrap());
       }
      }
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   if u21_treated&&(epoch==27||epoch==30){
    let end=w.cell(304).unwrap();
    println!("U21F END {epoch} {end}");
    for q in (2000..end).step_by(4){
     println!("U21F EVIDENCE {epoch} {q} {} {} {} {}",w.cell(q).unwrap(),w.cell(q+1).unwrap(),w.cell(q+2).unwrap(),w.cell(q+3).unwrap());
    }
    if epoch==27{
     assert_eq!(w.cell(4024),Some(1));
     for i in 0..w.cell(4020).unwrap(){
      println!("U21F LEDGER {epoch} {} {}",w.cell(4032+2*i).unwrap(),w.cell(4033+2*i).unwrap());
     }
    }
   }
   if training{sunk+=total-start;""")
    ]))

def pack(p):
    n=1
    for d in p: n=n*8+d
    return n

def unpack(n):
    digits=[]
    while n>1:
        digits.append(n%8)
        n//=8
    assert n==1 and len(digits)<=5 and all(d<=5 for d in digits)
    return tuple(reversed(digits))

def audit(path, reference, baseline, historical):
    with contextlib.redirect_stdout(io.StringIO()):
        e.audit(path,baseline)
    assert t.load(path)==t.load(reference)
    for load in (u6.exposures,u10.publications):
        assert load(path)==load(reference)
    def summaries(p):
        return [l for l in Path(p).read_text().splitlines() if l.startswith(("U21C CAPTURE ","U21E SUFFIX "))]
    assert summaries(path)==summaries(reference)
    admits={}; outcomes={}; rejects=[]; suffix=[]; ledger={}; evidence={27:{},30:{}}; ends={}; begins=set(); other=[]
    for line in Path(path).read_text().splitlines():
        if not line.startswith("U21F "): continue
        _,tag,epoch,*args=line.split()
        epoch=int(epoch); a=list(map(int,args))
        if tag=="BEGIN":
            assert epoch not in begins; begins.add(epoch)
        elif tag=="ADMIT":
            serial,id=a;k=(epoch,serial)
            assert k not in admits; admits[k]=id
        elif tag in ("REJECT","PASS"):
            k=(epoch,a[0]); assert k in admits and k not in outcomes
            outcomes[k]=tag
            if tag=="REJECT": rejects.append((admits[k],*a[1:]))
        elif tag=="SUFFIX": suffix.append(tuple(a))
        elif tag=="LEDGER":
            id,ver=a; assert id not in ledger; ledger[id]=ver
        elif tag=="EVIDENCE":
            q,*record=a; assert q not in evidence[epoch]
            evidence[epoch][q]=tuple(record)
        elif tag=="END":
            assert epoch not in ends; ends[epoch]=a[0]
        elif tag=="OTHER": other.append((epoch,a))
        else: raise AssertionError(tag)
    assert begins=={27,30} and set(ends)==begins
    assert set(evidence[27])==set(range(2000,ends[27],4))
    assert set(evidence[30])==set(range(2000,ends[30],4))
    # Combining native witnesses is legal only if the observed evidence is retained.
    assert evidence[27]==evidence[30], "evidence scope changed"
    final=evidence[30]
    def verified(records):
        valid=set(); invalid=[]
        for id,q,a,x,y,label,actual in records:
            if final.get(q)==(a,x,y,label) and eval_recipe(unpack(id),(a,x,y))==actual and actual!=label:
                valid.add(id)
            else: invalid.append((id,q,a,x,y,label,actual))
        return valid,invalid
    original,bad_original=verified(rejects)
    repaired,bad_suffix=verified(suffix)
    assert not bad_suffix
    assert len(suffix)==len(repaired)
    assert repaired=={id for id,v in ledger.items() if v<0}
    assert all(ledger[id]==-q for id,q,*_ in suffix)
    observed_passes={admits[k] for k,v in outcomes.items() if k[0]==27 and v=="PASS"}
    assert observed_passes==set(ledger)
    previous=json.loads(Path(historical).read_text())
    assert previous["status"]=="OBSERVER_COVERAGE_ONLY_NOT_ACTOR_PROOF"
    old_missing={pack(p) for p in previous["missing"]}
    _,_,universe=grammar.grammar()
    universe={pack(p) for p in universe}
    admitted=set(admits.values())
    witnessed=(original|repaired)&universe
    report={"status":"OBSERVER_COMBINED_WITNESS_AUDIT_NOT_ACTOR_CERTIFICATE",
            "grammar":len(universe),"admissions":len(admits),"distinct_admitted":len(admitted&universe),
            "duplicate_admissions":len(admits)-len(admitted),"outside_grammar":sorted(admitted-universe),
            "missing_outcomes":len(set(admits)-set(outcomes)),"other":other,
            "original_verified":len(original&universe),"suffix_verified":len(repaired&universe),
            "invalid_original":bad_original,"union_verified":len(witnessed),
            "missing_witnesses":sorted(universe-witnessed),
            "historical_missing":len(old_missing),"ledger":len(ledger),
            "old_missing_not_in_ledger":sorted(old_missing-set(ledger)),
            "ledger_not_in_old_missing":sorted(set(ledger)-old_missing),
            "evidence_end":ends}
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument()
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument | audit LOG U21E_LOG U17_LOG U19_COVERAGE")
