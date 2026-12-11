"""R24N-T: first versus subsequent terminal-conflict permission factorial."""
import json
import sys
from pathlib import Path
import r24ns_terminal_deferral as s

VARIANTS=("control","flipped","00","01","10","11") # 1 permits bounded retry

def instrument(case, variant):
    assert variant in VARIANTS
    if variant in ("control","flipped"):
        s.instrument(case,variant)
        return
    s.instrument(case,"control")
    d=s.r.l.prior.prior.prior.prior.prior.prior
    helper=d.HELPER
    old="let history_branch=emit(code,Op::Branch{test:0,nonzero:discard,zero:retry_check});\n    let history_read=emit(code,if arm==7||arm==8{Op::Read{dst:0,address:3,next:history_branch}}else{Op::Const{dst:0,value:0,next:history_branch}});"
    new="""let affected=arm==6||arm==8;
    let terminal_path=if affected{
        // Equal-cost gate: test the existing retry counter before the
        // first/later policy bit. When retry is already spent, all policies
        // take the same paid path; the policy bit matters only at retry=0.
        let policy_branch=emit(code,Op::Branch{test:1,nonzero:defer,zero:discard});
        let retry_branch=emit(code,Op::Branch{test:0,nonzero:discard,zero:policy_branch});
        let retry_read=emit(code,Op::Read{dst:0,address:3,next:retry_branch});
        let retry_addr=emit(code,Op::Const{dst:3,value:RETRY,next:retry_read});
        let first=emit(code,Op::Const{dst:1,value:FIRST,next:retry_addr});
        let later=emit(code,Op::Const{dst:1,value:LATER,next:retry_addr});
        let mark=write_const(code,3105,1,first);
        let seen=emit(code,Op::Branch{test:0,nonzero:later,zero:mark});
        let read_seen=emit(code,Op::Read{dst:0,address:3,next:seen});
        emit(code,Op::Const{dst:3,value:3105,next:read_seen})
    }else{discard};
    let history_branch=emit(code,Op::Branch{test:0,nonzero:terminal_path,zero:retry_check});
    let history_read=emit(code,if arm==6||arm==7||arm==8{Op::Read{dst:0,address:3,next:history_branch}}else{Op::Const{dst:0,value:0,next:history_branch}});""".replace("FIRST",variant[0]).replace("LATER",variant[1])
    helper.write_text(d.change(helper.read_text(),[(old,new)]))
    p=d.previous.base.SOURCE
    patches=[
        ("  w.load(Process::new(1,code,seller_initial)).unwrap();", """  let affected=arm==6||arm==8;
  let marker_pcs:Vec<usize>=code.iter().filter_map(|op|match op{Op::Const{dst:3,value:3105,next}=>Some(*next),_=>None}).collect();
  let read_pc=marker_pcs.iter().copied().find(|&pc|matches!(&code[pc],Op::Read{dst:0,address:3,..}));
  let write_pc=marker_pcs.iter().copied().find(|&pc|matches!(&code[pc],Op::Write{address:3,value:0,..}));
  assert_eq!(marker_pcs.len(),if affected{2}else{0});
  assert_eq!(read_pc.is_some()&&write_pc.is_some(),affected);
  w.load(Process::new(1,code,seller_initial)).unwrap();
  assert!(w.cell(3105).is_none());
  if affected{set(&mut w,3105,0);}
  let mut seen_conflict=false;let mut marker_writes=0_u64;let mut publication=0_u64;"""),
        ("   let start=total;let mut crossed=false;", """   assert_eq!(w.cell(3105),if affected{Some(i64::from(seen_conflict))}else{None});
   let mut decision_read:Option<(i64,i64)>=None;
   let start=total;let mut crossed=false;"""),
        ("    if ev.process==1{\n     seller_steps+=1;", """    match &ev.kind{
     EventKind::CellRead{key,value} if *key==3105=>{
      assert!(affected&&ev.process==1&&Some(ev.pc)==read_pc);
      assert_eq!(*value,i64::from(seen_conflict));assert!(decision_read.is_none());
      assert_eq!(w.cell(r24n_continuation::TERMINAL_SEEN),Some(1));
      let retry=w.cell(r24n_continuation::RETRY).unwrap_or(0);assert!(retry==0||retry==1);
      decision_read=Some((*value,retry));
     }
     EventKind::CellWritten{key,value} if *key==3105=>{
      assert!(affected&&ev.process==1&&Some(ev.pc)==write_pc);
      assert!(!seen_conflict&&*value==1);assert_eq!(decision_read.map(|x|x.0),Some(0));
      seen_conflict=true;marker_writes+=1;assert_eq!(marker_writes,1);
     }
     EventKind::CellWriterSensed{key,..} if *key==3105=>panic!("unexpected marker provenance read"),
     EventKind::NativeCellWriteSuppressed{..}|EventKind::GraphEncoded{..}|EventKind::GraphReplaced{..}=>panic!("unexpected indirect storage opcode"),
     _=>{}
    }
    if ev.process==1{
     seller_steps+=1;"""),
        ("if arm==7||arm==8{assert_eq!(valid,0);}", """if arm==7{assert_eq!(valid,0);}if affected{
       let (seen,retry)=decision_read.take().expect("terminal conflict without paid marker read");
       assert!(seen_conflict);assert_eq!(w.cell(3105),Some(1));
       let permit=if seen==0{FIRST}else{LATER};
       assert_eq!(valid,i64::from(permit==1&&retry==0));
       println!("R24NT DECISION arm={arm} stream={stream} advance={advance} epoch={epoch} publication={publication} seen={seen} retry={retry} permit={permit} deferred={valid}");
      }""".replace("FIRST",variant[0]).replace("LATER",variant[1])),
        ("set(&mut w,v,response);queries.push(input);","assert_ne!(v,3105);set(&mut w,v,response);queries.push(input);"),
        ("   if training{sunk+=total-start;", """   assert!(decision_read.is_none());assert_eq!(w.cell(3105),if affected{Some(i64::from(seen_conflict))}else{None});
   publication+=saved_slot;
   if training{sunk+=total-start;"""),
        ("  assert_eq!(sunk,0);", """  assert_eq!(marker_writes,u64::from(seen_conflict));assert_eq!(w.cell(3105),if affected{Some(i64::from(seen_conflict))}else{None});
  println!("R24NT MARKER arm={arm} stream={stream} advance={advance} writes={marker_writes}");
  assert_eq!(sunk,0);""")
    ]
    p.write_text(d.change(p.read_text(),patches))

def load(path):
    rows,lives,queries,other=s.records(path)
    base=s.r.l.prior.prior.prior.prior.prior.prior.previous.base
    decisions={}
    markers={}
    for line in Path(path).read_text().splitlines():
        if line.startswith("R24NT DECISION "):
            x=base.fields(line);k=(*base.key(x),int(x["epoch"]))
            assert k not in decisions
            decisions[k]={f:int(x[f]) for f in ("publication","seen","retry","permit","deferred")}
        elif line.startswith("R24NT MARKER "):
            x=base.fields(line);k=base.key(x)
            assert k not in markers
            markers[k]=int(x["writes"])
    return rows,lives,queries,other,decisions,markers

def audit(path,case,variant,restart_keys=frozenset(),streams_override=None,cutoff_override=None):
    if variant in ("control","flipped"):
        assert not restart_keys and streams_override is None and cutoff_override is None
        s.audit(path,case,variant)
        return
    s.r.l.audit(path,"recovering",s.r.p.CUTOFF if cutoff_override is None else cutoff_override,s.r.n.EXTRA,factorial=True,restart_keys=restart_keys,streams_override=streams_override)
    rows,lives,queries,other,decisions,markers=load(path)
    assert markers.keys()==lives.keys()
    expected=set()
    for k in lives:
        seen=0;pub=0
        assert len(rows[k])==64 and int(lives[k]["stranded"])==0
        for e,x in sorted(rows[k].items()):
            if k[0] in (6,8) and int(x["terminal_conflict"]):
                key=(*k,e);expected.add(key);z=decisions[key]
                assert z["publication"]==pub and z["seen"]==seen
                assert z["permit"]==int(variant[seen])
                assert z["retry"] in (0,1)
                assert z["deferred"]==int(z["permit"]==1 and z["retry"]==0)==int(x["deferred"])
                seen=1
            pub+=int(x["saved"])
        assert markers[k]==seen
    assert decisions.keys()==expected

BEHAVIOR=("target","status","sold","saved","restored","mismatch","feedback_mismatch","deferred","terminal_conflict","terminal_marked","paused","markers","restored_ordinal","replay_queries","kept","kept_depth","rejected_depth","noisy","fault_epoch")
def behavior(x):
    return {f:x[f] for f in BEHAVIOR}

def compare(folder,case):
    data={v:load(Path(folder)/f"r24nt-{case}-{v}"/"native.log") for v in VARIANTS}
    out=[]
    for k in sorted(data["control"][1]):
        cr,cl,cq,co,*_=data["control"]
        if k[0] not in (6,8):
            for v in VARIANTS[1:]:
                rr,ll,qq,oo,*_=data[v]
                assert rr[k]==cr[k] and ll[k]==cl[k] and oo[k]==co[k]
                assert all(qq.get((*k,e),[])==cq.get((*k,e),[]) for e in cr[k])
            continue
        # Endpoints must reproduce behavior and opportunities, not paid costs.
        for v in ("00","11"):
            original="control" if (k[0]==6)==(v=="11") else "flipped"
            ar,al,aq,*_=data[original];br,bl,bq,*_=data[v]
            assert ar[k].keys()==br[k].keys()
            assert all(behavior(ar[k][e])==behavior(br[k][e]) and aq.get((*k,e),[])==bq.get((*k,e),[]) for e in ar[k]),(case,k,v,"endpoint drift")
            assert all(al[k][f]==bl[k][f] for f in ("sales","correct_sales","attempted","stranded","refusals"))
        for a,b in (("00","10"),("01","11"),("00","01"),("10","11")):
            ar,al,aq,ao,ad,_=data[a];br,bl,bq,bo,bd,_=data[b]
            exposure=None
            for e in sorted(ar[k]):
                z=ad.get((*k,e));y=bd.get((*k,e))
                if z and y and z["retry"]==y["retry"]==0 and z["permit"]!=y["permit"]:
                    assert z["seen"]==y["seen"] and z["publication"]==y["publication"]
                    assert z["deferred"]!=y["deferred"]
                    assert aq.get((*k,e),[])==bq.get((*k,e),[])
                    exposure=e;break
                assert ar[k][e]==br[k][e] and aq.get((*k,e),[])==bq.get((*k,e),[]),(case,k,a,b,e,"prefix drift")
                assert (z is None)==(y is None)
                if z:
                    assert z["permit"]==int(a[z["seen"]]) and y["permit"]==int(b[y["seen"]])
                    assert all(z[f]==y[f] for f in ("seen","retry","publication","deferred"))
            def metrics(rr,ll,qq,dd):
                hard=[e for e,x in sorted(rr[k].items()) if e>=30 and x["target"]=="1"]
                assert len(hard)==12
                return {"hard_sales":sum(rr[k][e]["sold"]=="true" for e in hard),"hard_completed":len(hard),
                        "first_fresh_after16":next((e for e in sorted(rr[k]) if e>=16 and rr[k][e]["target"]=="1" and any(q["replay"]=="false" for q in qq.get((*k,e),[]))),None),
                        "first_hard_sale_after16":next((e for e,x in sorted(rr[k].items()) if e>=16 and x["target"]=="1" and x["sold"]=="true"),None),
                        "world_spent":int(ll[k]["world_spent"]),"correct_sales":int(ll[k]["correct_sales"]),
                        "decisions":[{"epoch":e,**dd[(*k,e)]} for e in sorted(rr[k]) if (*k,e) in dd]}
            out.append({"key":k,"a":a,"b":b,"exposure":exposure,"a_metrics":metrics(ar,al,aq,ad),"b_metrics":metrics(br,bl,bq,bd)})
    assert len(out)==32
    print(json.dumps({"status":"FACTORIAL_GATES_PASS_NOT_AUTONOMOUS_LEARNING","case":case,"pairs":out},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(*args)
    else: raise SystemExit("instrument CASE VARIANT | audit LOG CASE VARIANT | compare FOLDER CASE")
