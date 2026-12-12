"""U22a: native ledger provenance bound to actual checkpoint publication/replay."""
import json
import sys
from pathlib import Path
import r24nu21e_suffix_revalidation as e
import r24nu6_restart as u6

RUST=r"""
// These latches are provenance only, not a no-model certificate.
pub fn u22_bind_save(code:&mut Vec<Op>,next:usize)->usize {
    let yes=write_const(code,4025,1,next);
    let end=compare_range(code,304,4011,1,yes,next);
    let overflow=equal_const(code,4021,0,end,next);
    let complete=equal_const(code,4024,1,overflow,next);
    let ready=equal_const(code,4022,1,complete,next);
    equal_const(code,4023,1,ready,next)
}
pub fn u22_bind_restore(code:&mut Vec<Op>,next:usize)->usize {
    let yes=write_const(code,4026,1,next);
    let end=compare_range(code,304,4011,1,yes,next);
    let overflow=equal_const(code,4021,0,end,next);
    let complete=equal_const(code,4024,1,overflow,next);
    let ready=equal_const(code,4022,1,complete,next);
    equal_const(code,4025,1,ready,next)
}
"""

def instrument():
    e.instrument()
    h=u6.BASE.HELPER
    h.write_text(u6.BASE.change(h.read_text(),[
        ("pub fn append_save(code:&mut Vec<Op>,next:usize,arm:u8)->usize",
         "pub fn append_save(code:&mut Vec<Op>,next:usize,arm:u8,u22:bool)->usize"),
        ("let published=write_const(code,VALID,1,next);",
         "let next=if u22{u22_bind_save(code,next)}else{next};\n    let published=write_const(code,VALID,1,next);"),
        ("write_const(code,VALID,0,checked)",
         "let entry=write_const(code,VALID,0,checked);\n    if u22{write_const(code,4025,0,entry)}else{entry}"),
        ("write_const(c,4024,0,start)",
         "let start=write_const(c,4024,0,start);let start=write_const(c,4026,0,start);write_const(c,4025,0,start)")
    ])+"\n"+RUST)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("let save=r24n_continuation::append_save(&mut code,1906,arm);",
         "let save=r24n_continuation::append_save(&mut code,1906,arm,u21_treated);"),
        ("let restored=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,1,pause_addr);",
         """let pause_addr=if arm==6&&stream==0&&advance==0{r24n_continuation::u22_bind_restore(&mut code,pause_addr)}else{pause_addr};
  let restored=r24n_continuation::write_const(&mut code,r24n_continuation::ACTIVE,1,pause_addr);"""),
        ("let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4023,0,reset_zero)}else{reset_zero};",
         """let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4026,0,reset_zero)}else{reset_zero};
  let reset_zero=if u21_treated{r24n_continuation::write_const(&mut code,4023,0,reset_zero)}else{reset_zero};"""),
        ("  'life:",
         "  let mut u22_snapshot:Option<(Vec<i64>,Vec<(i64,i64)>)>=None;\n  'life:"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     if let EventKind::CellWritten{key,value}=&ev.kind{
      if *key==4025&&*value==0{u22_snapshot=None;}
      if (*key==4025||*key==4026)&&*value==1{
       assert_eq!(w.cell(4022),Some(1));assert_eq!(w.cell(4024),Some(1));assert_eq!(w.cell(4021),Some(0));
       let end=w.cell(304).unwrap();assert_eq!(w.cell(4011),Some(end));
       assert!((2096..=2160).contains(&end));assert_eq!((end-2096)%4,0);
       let count=w.cell(4020).unwrap();assert!((0..=96).contains(&count));
       let snapshot=((2000..end).map(|q|w.cell(q).unwrap()).collect::<Vec<_>>(),
          (0..count).map(|i|(w.cell(4032+2*i).unwrap(),w.cell(4033+2*i).unwrap())).collect::<Vec<_>>());
       if *key==4025{
        assert_eq!(w.cell(3100),Some(1));assert_eq!(w.cell(4023),Some(1));assert_eq!(saved_slot,1);
        u22_snapshot=Some(snapshot);
        println!("U22A BOUND epoch={epoch} count={count} end={end}");
       }else{
        assert_eq!(restored_slot,1);assert_eq!(w.cell(4025),Some(1));
        assert_eq!(u22_snapshot.as_ref(),Some(&snapshot),"replayed ledger or evidence differs from publication");
        println!("U22A REPLAYED epoch={epoch} count={count} end={end}");
       }
      }
     }
    }"""),
        ("   if training{sunk+=total-start;",
         """   if u21_treated{
    println!("U22A RESOURCE epoch={epoch} peak_cells={u21_cells} peak_units={u21_units} nodes={}",w.process(1).unwrap().code.nodes.len());
   }
   if training{sunk+=total-start;""")
    ]))

def audit(path,reference):
    e.audit(path,reference)
    binds=[];replays=[];resources=[]
    for line in Path(path).read_text().splitlines():
        if not line.startswith("U22A "):continue
        _,tag,*fields=line.split()
        row={k:int(v) for k,v in (s.split("=",1) for s in fields)}
        if tag=="BOUND":binds.append(row)
        elif tag=="REPLAYED":replays.append(row)
        elif tag=="RESOURCE":resources.append(row)
        else:raise AssertionError(tag)
    assert binds and replays,"no actual bound ledger replay"
    assert resources and len({r["epoch"] for r in resources})==len(resources)
    assert all(r["peak_cells"]<=725+224 and r["peak_units"]<=5120 and r["nodes"]<=3165+700 for r in resources)
    print(json.dumps({"status":"NATIVE_CHECKPOINT_LEDGER_PROVENANCE_NOT_CERTIFICATE",
                      "bound":binds,"replayed":replays,
                      "peak":{k:max(r[k] for r in resources) for k in ("peak_cells","peak_units","nodes")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN")
