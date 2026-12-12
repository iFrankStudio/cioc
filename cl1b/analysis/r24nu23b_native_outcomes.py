"""U23b: actual paid admission/outcome accounting within restart request."""
import json
import sys
from pathlib import Path
import r24nu22d_compact_lifecycle as d
import r24nu6_restart as u6

RUST=r"""
const U23_OK:i64=4224;
const U23_LAST:i64=4225;
const U23_COUNT:i64=4226;
const U23_PENDING:i64=4227;

fn u23_read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    emit(c,Op::Const{dst:3,value:key,next:r})
}
fn u23_write(c:&mut Vec<Op>,key:i64,value:usize,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value,next});
    emit(c,Op::Const{dst:3,value:key,next:w})
}
fn u23_gate(c:&mut Vec<Op>,yes:usize,no:usize)->usize{
    let ok=equal_const(c,U23_OK,1,yes,no);
    equal_const(c,U21_ACTIVE,1,ok,no)
}
fn u23_bad(c:&mut Vec<Op>,next:usize)->usize{
    let bad=write_const(c,U23_OK,0,next);
    u23_gate(c,bad,next)
}
fn u23_reset(c:&mut Vec<Op>,next:usize)->usize{
    let ok=write_const(c,U23_OK,1,next);
    let pending=write_const(c,U23_PENDING,0,ok);
    let count=write_const(c,U23_COUNT,0,pending);
    let last=write_const(c,U23_LAST,0,count);
    write_const(c,U23_OK,0,last)
}
fn u23_commit(c:&mut Vec<Op>,next:usize)->usize{
    let invalid=write_const(c,U23_OK,0,next);
    let clear=write_const(c,U23_PENDING,0,next);
    let wc=u23_write(c,U23_COUNT,0,clear);
    let inc=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:wc});
    let one=emit(c,Op::Const{dst:1,value:1,next:inc});
    let rc=u23_read(c,U23_COUNT,0,one);
    let wl=u23_write(c,U23_LAST,0,rc);
    let nonzero=emit(c,Op::Branch{test:0,nonzero:wl,zero:invalid});
    let pending=u23_read(c,U23_PENDING,0,nonzero);
    u23_gate(c,pending,next)
}
pub fn u23_attach(c:&mut Vec<Op>){
    // PC564 starts an actual candidate evaluation, after the budget gate.
    assert!(matches!(&c[564],Op::Const{dst:3,value:310,next:565}));
    let old=c[564].clone();let resume=emit(c,old);
    let invalid=write_const(c,U23_OK,0,resume);
    let wp=u23_write(c,U23_PENDING,0,resume);
    let b=emit(c,Op::Branch{test:2,nonzero:invalid,zero:wp});
    let maxcmp=emit(c,Op::LessThan{dst:2,lhs:1,rhs:0,next:b});
    let max=emit(c,Op::Const{dst:1,value:56173,next:maxcmp});
    let b=emit(c,Op::Branch{test:2,nonzero:max,zero:invalid});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:1,rhs:0,next:b});
    let mut enc=u23_read(c,U23_LAST,1,cmp);
    for i in (0..5).rev(){
        let add=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:enc});
        let rd=u23_read(c,400+i,1,add);
        let mut scale=rd;
        for _ in 0..3{scale=emit(c,Op::Add{dst:0,lhs:0,rhs:0,next:scale});}
        let b=emit(c,Op::Branch{test:2,nonzero:scale,zero:enc});
        let cmp=emit(c,Op::LessThan{dst:2,lhs:2,rhs:1,next:b});
        let idx=emit(c,Op::Const{dst:2,value:i,next:cmp});
        enc=u23_read(c,310,1,idx);
    }
    let enc=emit(c,Op::Const{dst:0,value:1,next:enc});
    let b=emit(c,Op::Branch{test:2,nonzero:enc,zero:invalid});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let six=emit(c,Op::Const{dst:1,value:6,next:cmp});
    let b=emit(c,Op::Branch{test:2,nonzero:invalid,zero:six});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let zero=emit(c,Op::Const{dst:1,value:0,next:cmp});
    let length=u23_read(c,310,0,zero);
    let b=emit(c,Op::Branch{test:2,nonzero:length,zero:invalid});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let cap=emit(c,Op::Const{dst:1,value:3739,next:cmp});
    let count=u23_read(c,U23_COUNT,0,cap);
    let pending=equal_const(c,U23_PENDING,0,count,invalid);
    let gate=u23_gate(c,pending,resume);
    c[564]=Op::Const{dst:3,value:310,next:gate};
    assert!(matches!(&c[610],Op::Branch{test:2,nonzero:526,zero:611}));
    let rejected=u23_commit(c,526);
    c[610]=Op::Branch{test:2,nonzero:rejected,zero:611};
}
"""

def instrument():
    d.instrument()
    h=u6.BASE.HELPER
    h.write_text(u6.BASE.change(h.read_text(),[
        ("let active=write_const(c,U21_ACTIVE,1,next);",
         "let active=write_const(c,U21_ACTIVE,1,next);let active=u23_reset(c,active);"),
        ("let count_write=emit(c,Op::Write{address:3,value:0,next:resume});",
         "let done=u23_commit(c,resume);let count_write=emit(c,Op::Write{address:3,value:0,next:done});"),
        ("let overflow=write_const(c,U21_OVERFLOW,1,resume);",
         "let bad=u23_bad(c,resume);let overflow=write_const(c,U21_OVERFLOW,1,bad);"),
        ("let ready=emit(c,Op::Branch{test:0,nonzero:check,zero:resume});",
         "let ready=emit(c,Op::Branch{test:0,nonzero:check,zero:bad});")
    ])+"\n"+RUST)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("r24n_continuation::u21_revalidate(&mut code,save_gate);assert!",
         "r24n_continuation::u21_revalidate(&mut code,save_gate);r24n_continuation::u23_attach(&mut code);assert!"),
        ("let mut u21_evals=0_u64;",
         "let mut u21_evals=0_u64;let mut u23_admits=Vec::<i64>::new();let mut u23_outcomes=Vec::<i64>::new();let mut u23_pending=None;let mut u23_committed=0_usize;"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1&&w.cell(4023)==Some(1){
     if ev.pc==564{
      let n=w.cell(310).unwrap();
      if (0..=5).contains(&n){
       let mut id=1_i64;for i in 0..n{id=8*id+w.cell(400+i).unwrap();}
       u23_admits.push(id);u23_pending=Some(id);
      }
     }
     if (ev.pc==610&&w.process(1).unwrap().pc!=611)||ev.pc==623{
      if let Some(id)=u23_pending.take(){u23_outcomes.push(id);}
     }
     if let EventKind::CellWritten{key,value}=&ev.kind{
      if *key==4227&&*value==0&&w.cell(4224)==Some(1){
       u23_committed+=1;
       assert_eq!(w.cell(4226),Some(u23_committed as i64));
       assert_eq!(w.cell(4225),Some(u23_outcomes[u23_committed-1]));
      }
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   if u21_treated&&u10_exposed{
    let ok=w.cell(4224).unwrap_or(0);
    let count=w.cell(4226).unwrap_or(0);
    let last=w.cell(4225).unwrap_or(0);
    let pending=w.cell(4227).unwrap_or(0);
    if ok==1&&pending==0{
     assert_eq!(count,u23_committed as i64);
     assert_eq!(count as usize,u23_outcomes.len());
     assert_eq!(u23_admits,u23_outcomes);
     assert!(u23_admits.windows(2).all(|x|x[0]<x[1]));
    }
    println!("U23B ACCOUNT epoch={epoch} ok={ok} count={count} last={last} pending={pending} admissions={} outcomes={} committed={u23_committed}",u23_admits.len(),u23_outcomes.len());
   }
   if training{sunk+=total-start;""")
    ]))

def audit(path,reference,u22d_log):
    d.a.audit(path,reference)
    import r24nt_factorial as t
    rows=[]
    for line in Path(path).read_text().splitlines():
        if line.startswith("U23B ACCOUNT "):
            rows.append({k:int(v) for k,v in (s.split("=",1) for s in line.split()[2:])})
    assert rows and any(r["ok"]==1 and r["pending"]==0 and r["count"]>0 for r in rows)
    old=t.load(u22d_log)[1][(6,0,0)]
    new=t.load(path)[1][(6,0,0)]
    print(json.dumps({"status":"NATIVE_SAME_REQUEST_OUTCOME_ACCOUNTING_NOT_CERTIFICATE",
                      "records":rows,"life_delta_vs_u22d":{f:int(new[f])-int(old[f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN U22D_LOG")
