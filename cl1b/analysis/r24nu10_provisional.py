"""U10: provisional restart publication with one-strike revalidation.

A paid per-request provenance bit marks actual restart, not truth or task.
Equal-cost control keeps the existing retry allowance; intervention
starts restart-derived publications with RETRY=1. Successful restore
still resets RETRY through the existing paid path.
"""
import json
import sys
from pathlib import Path
import r24nu6_restart as u6
import r24nu7_response_fork as u7
import r24nt_factorial as t

CASES=("clean","corrupt")
MODES=("control","provisional")
CELL=3106
BASE=u6.BASE

def instrument(case,mode):
    assert case in CASES and mode in MODES
    if case=="clean": u6.instrument("clean27","restart")
    else: u7.instrument("restart")
    h=BASE.HELPER
    restrict=str(mode=="provisional").lower()
    h.write_text(BASE.change(h.read_text(),[
        ("pub fn append_save(code:&mut Vec<Op>,next:usize)->usize",
         "pub fn append_save(code:&mut Vec<Op>,next:usize,arm:u8)->usize"),
        ("let mut save=write_const(code,RETRY,0,terminal_reset);",
         """let mut save=if arm==6||arm==8{
        let w=emit(code,Op::Write{address:3,value:0,next:terminal_reset});
        let a=emit(code,Op::Const{dst:3,value:RETRY,next:w});
        let choice=emit(code,if """+restrict+"""{Op::Branch{test:0,nonzero:a,zero:a}}else{Op::Const{dst:0,value:0,next:a}});
        let read=emit(code,Op::Read{dst:0,address:3,next:choice});
        emit(code,Op::Const{dst:3,value:3106,next:read})
    }else{write_const(code,RETRY,0,terminal_reset)};"""),
    ]))
    p=BASE.previous.base.SOURCE
    p.write_text(BASE.change(p.read_text(),[
        ("let save=r24n_continuation::append_save(&mut code,1906);",
         "let save=r24n_continuation::append_save(&mut code,1906,arm);"),
        ("let spent_bad=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:2242});",
         """let restart_mark=if arm==6||arm==8{r24n_continuation::write_const(&mut code,3106,1,2242)}else{2242};
  let spent_bad=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:restart_mark});"""),
        ("assert_eq!(w.process(1).unwrap().pc,2242);",
         "assert_eq!(w.process(1).unwrap().pc,restart_mark);u10_exposed=true;"),
        ("let entry_zero=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,0,reset_zero);",
         """let reset_zero=if arm==6||arm==8{r24n_continuation::write_const(&mut code,3106,0,reset_zero)}else{reset_zero};
  let entry_zero=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,0,reset_zero);"""),
        ("  w.load(Process::new(1,code,seller_initial)).unwrap();",
         """  let u10_pcs:Vec<usize>=code.iter().filter_map(|op|match op{Op::Const{dst:3,value:3106,next}=>Some(*next),_=>None}).collect();
  assert_eq!(u10_pcs.len(),if affected{3}else{0});
  w.load(Process::new(1,code,seller_initial)).unwrap();
  assert!(w.cell(3106).is_none());"""),
        ("   let start=total;let mut crossed=false;",
         """   let mut u10_exposed=false;let mut u10_reset=false;let mut u10_marked=false;let mut u10_read=false;
   let start=total;let mut crossed=false;"""),
        ("    match &ev.kind{\n     EventKind::CellRead{key,value} if *key==3105=>{",
         """    match &ev.kind{
     EventKind::CellRead{key,value} if *key==3106=>{
      assert!(affected&&ev.process==1&&u10_pcs.contains(&ev.pc));
      assert!(u10_reset&&!u10_read&&(save_begin..save_end).contains(&ev.pc));
      assert_eq!(*value,i64::from(u10_marked));u10_read=true;
     }
     EventKind::CellWritten{key,value} if *key==3106=>{
      assert!(affected&&ev.process==1&&u10_pcs.contains(&ev.pc));
      if *value==0{assert!(!u10_reset&&!u10_exposed);u10_reset=true;}
      else{assert_eq!(*value,1);assert!(u10_reset&&u10_exposed&&!u10_marked);u10_marked=true;}
     }
     EventKind::CellWriterSensed{key,..} if *key==3106=>panic!("unexpected provenance read"),
     EventKind::CellWritten{key,value} if *key==3101&&affected&&(save_begin..save_end).contains(&ev.pc)=>{
      assert!(ev.process==1&&u10_read&&u10_reset);
      assert_eq!(*value,i64::from(u10_marked&&"""+restrict+"""));
      println!("R24NU10 PUBLICATION arm={arm} stream={stream} advance={advance} epoch={epoch} provenance={} retry={}",i64::from(u10_marked),*value);
     }
     EventKind::CellRead{key,value} if *key==3105=>{"""),
        ("assert_ne!(v,3105);set(&mut w,v,response);queries.push(input);",
         "assert_ne!(v,3106);assert_ne!(v,3105);set(&mut w,v,response);queries.push(input);"),
        ("   if training{sunk+=total-start;",
         """   if affected{
    assert!(u10_reset);assert_eq!(u10_marked,u10_exposed);
    assert_eq!(w.cell(3106),Some(i64::from(u10_marked)));
    assert_eq!(u10_read,saved_slot==1);
   }else{assert!(w.cell(3106).is_none());}
   if training{sunk+=total-start;"""),
    ]))

def publications(path):
    out={}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU10 PUBLICATION "): continue
        x=BASE.previous.base.fields(line)
        k=(*BASE.previous.base.key(x),int(x["epoch"]))
        assert k not in out
        out[k]={f:int(x[f]) for f in ("provenance","retry")}
    return out

def audit(path,case,mode,cutoff_override=None,epoch30_fault_input=None,epoch30_fault_sign=1):
    assert case in CASES and mode in MODES
    u6.audit(path,"clean27","restart",post_conflict_fork=case=="corrupt",cutoff_override=cutoff_override,epoch30_fault_input=epoch30_fault_input,epoch30_fault_sign=epoch30_fault_sign)
    rows,lives,queries,other,decisions,markers=t.load(path)
    pub=publications(path);ex=u6.exposures(path)
    expected={(*k,e) for k,rr in rows.items() if k[0] in (6,8)
              for e,x in rr.items() if int(x["saved"])}
    assert pub.keys()==expected
    for k,z in pub.items():
        assert z["provenance"]==int(k in ex)
        assert z["retry"]==int(k in ex and mode=="provisional")
    assert sum(z["provenance"] for z in pub.values())>=8
    print(json.dumps({"status":"PROVISIONAL_PUBLICATION_AUDIT_ONLY","case":case,"mode":mode,
                      "publications":len(pub),"restart_publications":sum(z["provenance"] for z in pub.values())}))

def compare(control,provisional,reference,case):
    a,b,old=map(t.load,(control,provisional,reference))
    ar,al,aq,ao,ad,am=a
    br,bl,bq,bo,bd,bm=b
    rr,rl,rq,ro,rd,rm=old
    ap,bp=map(publications,(control,provisional))
    ax,bx,ox=map(u6.exposures,(control,provisional,reference))
    assert al.keys()==bl.keys()==rl.keys()
    # New paid provenance machinery must not change the control behavior
    # relative to frozen restart. Do not mask drift by dropping rows.
    assert ax.keys()==ox.keys()
    pairs=[]
    for k in sorted(al):
        assert ar[k].keys()==br[k].keys()==rr[k].keys()
        epochs=sorted(ar[k])
        if k[0] not in (6,8):
            assert ar[k]==br[k]==rr[k] and al[k]==bl[k]==rl[k] and ao[k]==bo[k]==ro[k]
            assert all(aq.get((*k,e),[])==bq.get((*k,e),[])==rq.get((*k,e),[]) for e in epochs)
            continue
        for e in epochs:
            kk=(*k,e)
            assert t.behavior(ar[k][e])==t.behavior(rr[k][e]),(k,e,"control behavioral drift")
            assert aq.get(kk,[])==rq.get(kk,[]) and ad.get(kk)==rd.get(kk)
        assert all(al[k][f]==rl[k][f] for f in ("sales","correct_sales","refusals","stranded","attempted"))
        # The control pays 3 per entry, 3 per actual restart and 2 per
        # publication. Reserve-boundary drift is a failed component gate.
        extra=0
        for e in epochs:
            kk=(*k,e)
            extra+=3+3*int(kk in ax)+2*int(kk in ap)
            assert int(ar[k][e]["cumulative_world_cost"])-int(rr[k][e]["cumulative_world_cost"])==extra,(k,e,"control overhead drift")
        assert int(al[k]["world_spent"])-int(rl[k]["world_spent"])==extra
        first=next((e for e in epochs if ap.get((*k,e),{}).get("provenance")==1),None)
        assert first is not None and first==27
        kk=(*k,first)
        assert ap[kk]=={"provenance":1,"retry":0} and bp[kk]=={"provenance":1,"retry":1}
        assert ax[kk]==bx[kk]
        revalidation=next((e for e in epochs if e>first and any(int(ar[k][e][f]) for f in ("restored","feedback_mismatch","mismatch"))),None)
        assert revalidation is not None
        for e in epochs:
            if e>=revalidation: break
            kk=(*k,e)
            assert ar[k][e]==br[k][e] and aq.get(kk,[])==bq.get(kk,[]) and ad.get(kk)==bd.get(kk),(k,e,"prefix drift")
        kk=(*k,revalidation)
        x,y=ar[k][revalidation],br[k][revalidation]
        assert x["target"]==y["target"]
        if int(x["feedback_mismatch"]):
            assert int(y["feedback_mismatch"])==1
            assert int(x["deferred"])==1 and int(y["deferred"])==0
            assert aq[kk]==bq[kk]
        else:
            assert int(x["restored"])==int(y["restored"])==1
        pairs.append({"key":k,"publication":first,"first_revalidation":revalidation,
                      "conflict":int(x["feedback_mismatch"]),
                      "control_deferred":int(x["deferred"]),"provisional_deferred":int(y["deferred"]),
                      "deltas":{f:int(bl[k][f])-int(al[k][f]) for f in ("correct_sales","world_spent","seller_net")}})
    assert len(pairs)==8
    print(json.dumps({"status":"PROVISIONAL_RETRY_CAUSAL_PILOT_NOT_LEARNING","case":case,"pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE MODE | audit LOG CASE MODE | compare CONTROL PROVISIONAL REFERENCE CASE")
