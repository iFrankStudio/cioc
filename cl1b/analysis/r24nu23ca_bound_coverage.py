"""U23c-A: bound native ordered coverage across a successful replay."""
import json
import sys
from pathlib import Path
import r24nu23br1_shared_encoding as r1
import r24nu6_restart as u6

RUST=r"""
const U23_ACTIVE:i64=4230;
const U23_BOUND:i64=4231;

// Only a completed ledger of rejected passes can carry the prefix.
fn u23_bind(c:&mut Vec<Op>,next:usize)->usize{
    let yes=write_const(c,U23_BOUND,1,next);
    let head=emit(c,Op::Halt);
    let b=emit(c,Op::Branch{test:3,nonzero:head,zero:yes});
    let more=emit(c,Op::LessThan{dst:3,lhs:0,rhs:1,next:b});
    let inc=emit(c,Op::Add{dst:0,lhs:0,rhs:3,next:more});
    let two=emit(c,Op::Const{dst:3,value:2,next:inc});
    let b=emit(c,Op::Branch{test:2,nonzero:two,zero:next});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:2,rhs:3,next:b});
    let zero=emit(c,Op::Const{dst:3,value:0,next:cmp});
    c[head]=Op::Read{dst:2,address:0,next:zero};
    let ptr=emit(c,Op::Const{dst:0,value:4033,next:more});
    let limit=emit(c,Op::Add{dst:1,lhs:0,rhs:1,next:ptr});
    let base=emit(c,Op::Const{dst:1,value:4033,next:limit});
    let twice=emit(c,Op::Add{dst:0,lhs:0,rhs:0,next:base});
    let count=u23_read(c,4020,0,twice);
    let pending=equal_const(c,U23_PENDING,0,count,next);
    equal_const(c,U23_OK,1,pending,next)
}
fn u23_restore(c:&mut Vec<Op>,next:usize)->usize{
    let active=write_const(c,U23_ACTIVE,1,next);
    let consume=write_const(c,U23_BOUND,0,active);
    equal_const(c,U23_BOUND,1,consume,next)
}
"""

def instrument():
    r1.instrument()
    h=u6.BASE.HELPER
    h.write_text(u6.BASE.change(h.read_text(),[
        ("let yes=write_const(code,4025,1,next);",
         "let bound=u23_bind(code,next);let yes=write_const(code,4025,1,bound);"),
        ("let yes=write_const(code,4026,1,next);",
         "let restored=u23_restore(code,next);let yes=write_const(code,4026,1,restored);"),
        ("if u22{write_const(code,4025,0,entry)}else{entry}",
         "if u22{let entry=write_const(code,4025,0,entry);write_const(code,U23_BOUND,0,entry)}else{entry}"),
        ("let active=u23_reset(c,active);",
         "let active=write_const(c,U23_ACTIVE,1,active);let active=u23_reset(c,active);let active=write_const(c,U23_BOUND,0,active);"),
        ("equal_const(c,U21_ACTIVE,1,ok,no)",
         "equal_const(c,U23_ACTIVE,1,ok,no)"),
        ("let gate=equal_const(c,U21_ACTIVE,1,length,resume);",
         "let gate=equal_const(c,U23_ACTIVE,1,length,resume);"),
        ("let active=emit(c,Op::Branch{test:0,nonzero:ready_addr,zero:resume});",
         """let invalidate=write_const(c,U23_OK,0,resume);
    let continued_pass=equal_const(c,U23_ACTIVE,1,invalidate,resume);
    let active=emit(c,Op::Branch{test:0,nonzero:ready_addr,zero:continued_pass});"""),
    ])+"\n"+RUST)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4026,0,reset_zero)}else{reset_zero};",
         """let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4026,0,reset_zero)}else{reset_zero};
  let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4230,0,reset_zero)}else{reset_zero};"""),
        ("let mut u23_committed=0_usize;",
         """let mut u23_committed=0_usize;
   let mut u23c_initial=None;let mut u23c_admitted=Vec::<i64>::new();let mut u23c_outcomes=Vec::<i64>::new();let mut u23c_pending=None;let mut u23c_commits=0_usize;
   let mut u23c_evidence=Vec::<i64>::new();"""),
        ("  'life:",
         """  let mut u23c_bound:Option<(i64,i64)>=None;
  'life:"""),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     if let EventKind::CellWritten{key,value}=&ev.kind{
      if *key==4231&&*value==1{
       let count=w.cell(4226).unwrap();let last=w.cell(4225).unwrap();
       assert_eq!(w.cell(4224),Some(1));assert_eq!(w.cell(4227),Some(0));
       assert_eq!(w.cell(4025),Some(1));
       assert!((0..w.cell(4020).unwrap()).all(|i|w.cell(4033+2*i).unwrap()<0));
       u23c_bound=Some((count,last));
       println!("U23C BOUND epoch={epoch} count={count} last={last}");
      }
      if *key==4230&&*value==1&&w.cell(4026)==Some(1){
       assert_eq!(w.cell(4231),Some(0));assert_eq!(w.cell(4023),Some(0));
       let count=w.cell(4226).unwrap();let last=w.cell(4225).unwrap();
       assert_eq!(u23c_bound,Some((count,last)));u23c_bound=None;
       u23c_initial=Some((count,last));
       let end=w.cell(304).unwrap();
       u23c_evidence=(2000..end).map(|q|w.cell(q).unwrap()).collect();
       assert_eq!(u22_snapshot.as_ref().unwrap().0,u23c_evidence);
       println!("U23C RESTORED epoch={epoch} count={count} last={last}");
      }
     }
     if let Some((initial,last))=u23c_initial{
      if w.cell(4230)==Some(1){
       if ev.pc==564||ev.pc==610||ev.pc==623{
        let end=w.cell(304).unwrap();
        assert_eq!(end,2000+u23c_evidence.len() as i64);
        assert!((2000..end).all(|q|w.cell(q)==Some(u23c_evidence[(q-2000) as usize])));
       }
       if ev.pc==564{
        let n=w.cell(310).unwrap();
        if (0..=5).contains(&n){
         let mut id=1_i64;for i in 0..n{id=8*id+w.cell(400+i).unwrap();}
         u23c_admitted.push(id);u23c_pending=Some(id);
        }
       }
       if ev.pc==610&&w.process(1).unwrap().pc!=611{
        if let Some(id)=u23c_pending.take(){u23c_outcomes.push(id);}
       }
       if let EventKind::CellWritten{key,value}=&ev.kind{
        if *key==4227&&*value==0&&w.cell(4224)==Some(1){
         u23c_commits+=1;
         assert_eq!(w.cell(4226),Some(initial+u23c_commits as i64));
         let id=u23c_outcomes[u23c_commits-1];assert!(id>last);
         assert_eq!(w.cell(4225),Some(id));
        }
       }
      }
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   if let Some((initial,initial_last))=u23c_initial{
    let ok=w.cell(4224).unwrap();let count=w.cell(4226).unwrap();let last=w.cell(4225).unwrap();let pending=w.cell(4227).unwrap();
    if ok==1&&pending==0{
     assert_eq!(count,initial+u23c_commits as i64);
     assert_eq!(u23c_admitted,u23c_outcomes);
     assert_eq!(u23c_commits,u23c_outcomes.len());
     assert!(u23c_admitted.windows(2).all(|x|x[0]<x[1]));
     let end=w.cell(304).unwrap();assert_eq!(end,2000+u23c_evidence.len() as i64);
     assert!((2000..end).all(|q|w.cell(q)==Some(u23c_evidence[(q-2000) as usize])));
    }
    println!("U23C EXTEND epoch={epoch} initial={initial} initial_last={initial_last} count={count} last={last} pending={pending} ok={ok} committed={u23c_commits}");
   }
   if training{sunk+=total-start;""")
    ]))

def audit(log,reference,u22d_log):
    r1.b.audit(log,reference,u22d_log)
    rows={"BOUND":[],"RESTORED":[],"EXTEND":[]}
    for line in Path(log).read_text().splitlines():
        if line.startswith("U23C "):
            _,tag,*fields=line.split()
            rows[tag].append({k:int(v) for k,v in (x.split("=",1) for x in fields)})
    assert rows["BOUND"] and rows["RESTORED"]
    assert any(r["ok"]==1 and r["pending"]==0 and r["committed"]>0 for r in rows["EXTEND"])
    print(json.dumps({"status":"NATIVE_BOUND_COVERAGE_CONTINUATION_NOT_CERTIFICATE",**rows},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN U22D_LOG")
