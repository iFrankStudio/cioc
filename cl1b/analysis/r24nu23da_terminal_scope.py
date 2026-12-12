"""U23d-A: paid terminal scope equality, not yet a decision certificate."""
import json
import sys
from pathlib import Path
import r24nu23ca_bound_coverage as ca
import r24nu6_restart as u6

RUST=r"""
const U23_SCOPE:i64=4232;

fn u23_flag(c:&mut Vec<Op>,key:i64,nonzero:bool,yes:usize,no:usize)->usize{
    let b=emit(c,if nonzero{Op::Branch{test:0,nonzero:yes,zero:no}}
        else{Op::Branch{test:0,nonzero:no,zero:yes}});
    u23_read(c,key,0,b)
}

// Actual terminal edge only. Compare the active evidence to the already
// paid checkpoint; no host-supplied label, hash, or new evidence storage.
pub fn u23_terminal(c:&mut Vec<Op>){
    assert!(matches!(&c[485],Op::Const{dst:0,value:-1,next:486}));
    let old=c[485].clone();
    let resume=emit(c,old);
    let done=write_const(c,U23_SCOPE,1,resume);
    // r0 = live pointer, r1 = saved pointer, r2/r3 = compare scratch.
    let head=emit(c,Op::Halt);
    let inc_saved=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:head});
    let inc_live=emit(c,Op::Add{dst:0,lhs:0,rhs:3,next:inc_saved});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc_live});
    let same=emit(c,Op::Branch{test:2,nonzero:resume,zero:one});
    let diff=emit(c,Op::Sub{dst:2,lhs:2,rhs:3,next:same});
    let saved=emit(c,Op::Read{dst:3,address:1,next:diff});
    let live=emit(c,Op::Read{dst:2,address:0,next:saved});
    let more=emit(c,Op::Branch{test:2,nonzero:live,zero:done});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:2,next:more});
    let end=emit(c,Op::Read{dst:2,address:3,next:cmp});
    c[head]=Op::Const{dst:3,value:304,next:end};
    let saved=emit(c,Op::Const{dst:1,value:slot_for(2000),next:head});
    let start=emit(c,Op::Const{dst:0,value:2000,next:saved});
    // Replay already validates the saved pointer domain. Equality binds
    // this instant to precisely that length, then compare every live word.
    let b=emit(c,Op::Branch{test:2,nonzero:resume,zero:start});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let saved_end=u23_read(c,slot_for(304),1,d);
    let live_end=u23_read(c,304,0,saved_end);
    let last=equal_const(c,U23_LAST,56173,live_end,resume);
    let count=equal_const(c,U23_COUNT,3739,last,resume);
    let pending=u23_flag(c,U23_PENDING,false,count,resume);
    let ok=u23_flag(c,U23_OK,true,pending,resume);
    let replayed=u23_flag(c,4026,true,ok,resume);
    let active=u23_flag(c,U23_ACTIVE,true,replayed,resume);
    c[485]=Op::Const{dst:3,value:0,next:active};
}
"""

def instrument():
    ca.instrument()
    h=u6.BASE.HELPER
    h.write_text(u6.BASE.change(h.read_text(),[
        ("let active=write_const(c,U23_BOUND,0,active);",
         "let active=write_const(c,U23_BOUND,0,active);let active=write_const(c,U23_SCOPE,0,active);")
    ])+"\n"+RUST)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("r24n_continuation::u23_attach(&mut code);assert!",
         "r24n_continuation::u23_attach(&mut code);r24n_continuation::u23_terminal(&mut code);assert!"),
        ("let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4230,0,reset_zero)}else{reset_zero};",
         """let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4230,0,reset_zero)}else{reset_zero};
  let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4232,0,reset_zero)}else{reset_zero};"""),
        ("let mut u23c_initial=None;",
         "let mut u23d_exhausted=false;let mut u23d_commits=0_u64;let mut u23c_initial=None;"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     if ev.pc==485{u23d_exhausted=true;}
     if let EventKind::CellWritten{key,value}=&ev.kind{
      if *key==4232&&*value==1{
       u23d_commits+=1;assert_eq!(u23d_commits,1);assert!(u23d_exhausted);
       assert_eq!(w.cell(4230),Some(1));assert_eq!(w.cell(4026),Some(1));
       assert_eq!(w.cell(4224),Some(1));assert_eq!(w.cell(4227),Some(0));
       assert_eq!(w.cell(4226),Some(3739));assert_eq!(w.cell(4225),Some(56173));
       assert!(u23c_initial.is_some());
       let end=w.cell(304).unwrap();
       assert_eq!(w.cell(r24n_continuation::slot_for(304)),Some(end));
       assert!((2096..=2160).contains(&end));assert_eq!((end-2096)%4,0);
       assert!((2000..end).all(|q|w.cell(q)==w.cell(r24n_continuation::slot_for(q))));
       assert_eq!(end,2000+u23c_evidence.len() as i64);
       assert!((2000..end).all(|q|w.cell(q)==Some(u23c_evidence[(q-2000) as usize])));
       println!("U23DA SCOPE epoch={epoch} count=3739 last=56173 end={end}");
      }
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   if u21_treated{
    println!("U23DA REQUEST epoch={epoch} commits={u23d_commits} flag={} exhausted={}",w.cell(4232).unwrap_or(0),u23d_exhausted as u8);
   }
   if training{sunk+=total-start;""")
    ]))

def audit(log,reference,u22d_log,u23ca_log):
    ca.audit(log,reference,u22d_log)
    import r24nt_factorial as t
    rows=[]; requests=[]
    for line in Path(log).read_text().splitlines():
        if line.startswith("U23DA "):
            _,tag,*fields=line.split()
            row={k:int(v) for k,v in (x.split("=",1) for x in fields)}
            if tag=="SCOPE": rows.append(row)
            elif tag=="REQUEST":requests.append(row)
            else:raise AssertionError(tag)
    assert rows and requests
    assert sum(r["commits"] for r in requests)==len(rows)
    assert all(r["flag"]==r["commits"] for r in requests)
    assert all(r["exhausted"]==1 for r in requests if r["commits"])
    assert {r["epoch"] for r in rows}=={r["epoch"] for r in requests if r["commits"]}
    new=t.load(log)[1][(6,0,0)];old=t.load(u23ca_log)[1][(6,0,0)]
    print(json.dumps({"status":"PAID_TERMINAL_SCOPE_GATE_NOT_DECISION_CERTIFICATE",
                      "commits":rows,"requests":len(requests),
                      "unknown_requests":sum(r["flag"]==0 for r in requests),
                      "life_delta_vs_u23ca":{f:int(new[f])-int(old[f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN U22D_LOG U23CA_LOG")
