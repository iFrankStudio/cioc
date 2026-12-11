"""U11: paid same-request fresh search after a provisional conflict.

The persistent provenance flag is separate from the existing retry counter.
Both variants invalidate first; only the new marker successor differs.
A resulting replacement is an ordinary checkpoint, not a recursive restart.
"""
import json
import sys
from pathlib import Path
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

BASE=u6.BASE
MODES=("sham","resume")

def instrument(case,mode):
    assert case in u10.CASES and mode in MODES
    u10.instrument(case,"provisional")
    h=BASE.HELPER
    h.write_text(BASE.change(h.read_text(),[
        ("feedback_bad:usize,spent_bad:usize)->usize",
         "feedback_bad:usize,spent_bad:usize,provisional_bad:usize)->usize"),
        ("let discard=write_const(code,VALID,0,feedback_bad);",
         """// Read provenance only after the normal paid invalidation.
    let discard_dest=if arm==6||arm==8{
        let clear=write_const(code,3107,0,provisional_bad);
        let branch=emit(code,Op::Branch{test:0,nonzero:clear,zero:feedback_bad});
        let read=emit(code,Op::Read{dst:0,address:3,next:branch});
        emit(code,Op::Const{dst:3,value:3107,next:read})
    }else{feedback_bad};
    let discard=write_const(code,VALID,0,discard_dest);"""),
        ("let mut restore=write_const(code,RETRY,0,success);",
         """let success=if arm==6||arm==8{write_const(code,3107,0,success)}else{success};
    let mut restore=write_const(code,RETRY,0,success);"""),
        ("let read=emit(code,Op::Read{dst:0,address:3,next:choice});",
         """// Keep the paid current-request provenance as slot provenance.
        let remember=emit(code,Op::Write{address:3,value:0,next:choice});
        let addr=emit(code,Op::Const{dst:3,value:3107,next:remember});
        let read=emit(code,Op::Read{dst:0,address:3,next:addr});"""),
    ]))
    p=BASE.previous.base.SOURCE
    dest=2242 if mode=="resume" else 1906
    p.write_text(BASE.change(p.read_text(),[
        ("let restore=r24n_continuation::append_restore(&mut code,arm,restored,2242,mismatch,feedback_bad,spent_bad);",
         "let provisional_bad=r24n_continuation::emit(&mut code,Op::Const{dst:0,value:0,next:"+str(dest)+"});\n  "
         "let restore=r24n_continuation::append_restore(&mut code,arm,restored,2242,mismatch,feedback_bad,spent_bad,provisional_bad);"),
        ("  assert!(w.cell(3106).is_none());",
         """  assert!(w.cell(3106).is_none());
  assert!(w.cell(3107).is_none());
  if affected{set(&mut w,3107,0);}
  let mut u11_slot=false;"""),
        ("  w.load(Process::new(1,code,seller_initial)).unwrap();",
         """  let u11_pcs:Vec<usize>=code.iter().filter_map(|op|match op{Op::Const{dst:3,value:3107,next}=>Some(*next),_=>None}).collect();
  assert_eq!(u11_pcs.len(),if affected{4}else{0});
  w.load(Process::new(1,code,seller_initial)).unwrap();"""),
        ("   let start=total;let mut crossed=false;",
         """   let mut u11_read:Option<i64>=None;let mut u11_exposed=false;
   assert_eq!(w.cell(3107),if affected{Some(i64::from(u11_slot))}else{None});
   let start=total;let mut crossed=false;"""),
        ("    match &ev.kind{\n     EventKind::CellRead{key,value} if *key==3106=>{",
         """    match &ev.kind{
     EventKind::CellRead{key,value} if *key==3107=>{
      assert!(affected&&ev.process==1&&u11_pcs.contains(&ev.pc));
      assert!(restoring&&u11_read.is_none());
      assert_eq!(*value,i64::from(u11_slot));u11_read=Some(*value);
     }
     EventKind::CellWritten{key,value} if *key==3107=>{
      assert!(affected&&ev.process==1&&u11_pcs.contains(&ev.pc));
      if (save_begin..save_end).contains(&ev.pc){
       assert_eq!(*value,i64::from(u10_marked));
      }else{assert_eq!(*value,0);assert!(restoring);}
      u11_slot=*value==1;
     }
     EventKind::CellWriterSensed{key,..} if *key==3107=>panic!("unexpected provisional provenance read"),
     EventKind::CellRead{key,value} if *key==3106=>{"""),
        ("if ev.pc==feedback_bad||ev.pc==spent_bad{",
         """if ev.pc==feedback_bad||ev.pc==spent_bad||ev.pc==provisional_bad{
       if ev.pc==provisional_bad{
        assert!(affected&&restoring&&!u11_exposed&&!u10_exposed);
        assert_eq!(u11_read,Some(1));assert!(!u11_slot);
        assert_eq!(w.cell(r24n_continuation::VALID),Some(0));
        assert_eq!(w.cell(r24n_continuation::RETRY),Some(0));
        assert_eq!(w.cell(r24n_continuation::TERMINAL_SEEN),Some(0));
        assert_eq!(w.cell(304),Some(2096+4*queries.len() as i64));
        assert_eq!(w.process(1).unwrap().pc,"""+str(dest)+""");
        u11_exposed=true;
        println!("R24NU11 EXPOSE arm={arm} stream={stream} advance={advance} epoch={epoch} prefix={} credits={}",queries.len(),w.process(1).unwrap().credits);
       }"""),
        ("assert_ne!(v,3106);assert_ne!(v,3105);",
         "assert_ne!(v,3107);assert_ne!(v,3106);assert_ne!(v,3105);"),
        ("   if training{sunk+=total-start;",
         """   assert_eq!(u11_read==Some(1),u11_exposed);
   assert_eq!(w.cell(3107),if affected{Some(i64::from(u11_slot))}else{None});
   if training{sunk+=total-start;"""),
    ]))

def exposures(path):
    out={}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU11 EXPOSE "): continue
        x=BASE.previous.base.fields(line)
        k=(*BASE.previous.base.key(x),int(x["epoch"]))
        assert k not in out
        out[k]={f:int(x[f]) for f in ("prefix","credits")}
    return out

def audit(path,case,mode,cutoff_override=None,epoch30_fault_input=None):
    assert case in u10.CASES and mode in MODES
    ex=exposures(path)
    u6.audit(path,"clean27","restart",post_conflict_fork=case=="corrupt",
             extra_restart_keys=frozenset(ex) if mode=="resume" else frozenset(),
             cutoff_override=cutoff_override,epoch30_fault_input=epoch30_fault_input)
    rows,lives,queries,other,decisions,markers=t.load(path)
    pub=u10.publications(path);orig=u6.exposures(path)
    assert pub.keys()=={(*k,e) for k,rr in rows.items() if k[0] in (6,8)
                       for e,x in rr.items() if int(x["saved"])}
    for k,z in pub.items():
        assert z=={"provenance":int(k in orig),"retry":int(k in orig)}
    assert not (ex.keys()&orig.keys())
    for k,rr in rows.items():
        provisional=False
        for e,x in sorted(rr.items()):
            kk=(*k,e)
            if int(x["feedback_mismatch"]) and provisional:
                assert kk in ex
                provisional=False
            if int(x["restored"]): provisional=False
            if kk in ex:
                q=queries[kk];n=ex[kk]["prefix"]
                assert 0<n<=len(q) and ex[kk]["credits"]>0
                assert all(v["replay"]=="true" for v in q[:n])
                assert all(v["replay"]=="false" for v in q[n:])
                assert int(x["feedback_mismatch"])==1
                assert int(x["terminal_conflict"])==int(x["deferred"])==int(x["restored"])==0
                if mode=="sham": assert len(q)==n and x["sold"]=="false"
            if kk in pub: provisional=bool(pub[kk]["provenance"])
    print(json.dumps({"status":"PROVISIONAL_REENTRY_ACCOUNTING_ONLY","case":case,"mode":mode,
                      "exposures":len(ex),"same_request_sales":sum(rows[k[:3]][k[3]]["sold"]=="true" for k in ex),
                      "extra_queries":sum(len(queries[k])-z["prefix"] for k,z in ex.items())}))

def compare(sham,resume,reference,case):
    ar,al,aq,ao,ad,am=t.load(sham)
    br,bl,bq,bo,bd,bm=t.load(resume)
    rr,rl,rq,ro,rd,rm=t.load(reference)
    ax,bx=map(exposures,(sham,resume))
    orig=u6.exposures(sham);old_orig=u6.exposures(reference)
    assert al.keys()==bl.keys()==rl.keys() and orig.keys()==old_orig.keys()
    pairs=[]
    for k in sorted(al):
        epochs=sorted(ar[k])
        assert epochs==sorted(br[k])==sorted(rr[k])
        affected=k[0] in (6,8)
        extra=0
        for e in epochs:
            kk=(*k,e);x=ar[k][e]
            assert t.behavior(x)==t.behavior(rr[k][e]),(k,e,"historical behavior drift")
            assert aq.get(kk,[])==rq.get(kk,[]) and ad.get(kk)==rd.get(kk)
            if affected:
                ordinary_discard=int(x["feedback_mismatch"]) and not int(x["deferred"]) and kk not in orig
                extra+=2*int(x["saved"])+3*int(x["restored"])+3*int(ordinary_discard)+3*int(kk in ax)
            assert int(x["cumulative_world_cost"])-int(rr[k][e]["cumulative_world_cost"])==extra,(k,e,"historical cost drift")
        assert int(al[k]["world_spent"])-int(rl[k]["world_spent"])==extra
        assert all(al[k][f]==rl[k][f] for f in ("sales","correct_sales","attempted","stranded","refusals"))
        first=next((e for e in epochs if (*k,e) in ax),None)
        assert first==next((e for e in epochs if (*k,e) in bx),None)
        if first is None:
            assert ar[k]==br[k] and al[k]==bl[k] and ao[k]==bo[k] and am[k]==bm[k]
            assert all(aq.get((*k,e),[])==bq.get((*k,e),[]) and ad.get((*k,e))==bd.get((*k,e)) for e in epochs)
            continue
        assert affected
        for e in epochs:
            if e>=first: break
            kk=(*k,e)
            assert ar[k][e]==br[k][e] and aq.get(kk,[])==bq.get(kk,[]) and ad.get(kk)==bd.get(kk)
        kk=(*k,first);n=ax[kk]["prefix"]
        assert ax[kk]==bx[kk] and aq[kk]==bq[kk][:n] and len(aq[kk])==n
        pairs.append({"key":k,"epoch":first,"prefix":n,"sham_status":ar[k][first]["status"],
                      "resume_status":br[k][first]["status"],"resume_saved":int(br[k][first]["saved"]),
                      "resume_queries":len(bq[kk]),"deltas":{f:int(bl[k][f])-int(al[k][f]) for f in ("correct_sales","world_spent","seller_net")}})
    assert case in (*u10.CASES,"current_noise")
    assert len(pairs)==(0 if case=="clean" else 8)
    print(json.dumps({"status":"MATCHED_PROVISIONAL_REENTRY_NOT_LEARNING","case":case,"pairs":pairs},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE MODE | audit LOG CASE MODE | compare SHAM RESUME REFERENCE CASE")
