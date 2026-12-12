"""U23b-R1: reuse one paid encoding for native admission and pass retention."""
import json
import sys
from pathlib import Path
import r24nu23b_native_outcomes as b
import r24nu6_restart as u6

def instrument():
    b.instrument()
    h=u6.BASE.HELPER
    s=h.read_text()
    # Remove the duplicate encoder from the pass hook. The current ID
    # is written by the admission path and checked against PENDING.
    start=s.index("    let id_store=emit(c,Op::Write{address:3,value:0,next:count_addr});")
    end=s.index("    let bad=u23_bad(c,resume);",start)
    s=s[:start]+"""    let encode=count_addr;
"""+s[end:]
    s=u6.BASE.change(s,[
        ("let ready=emit(c,Op::Branch{test:0,nonzero:check,zero:bad});",
         """let same=compare_range(c,4000,U23_PENDING,1,check,bad);
    let checked=equal_const(c,U23_OK,1,same,bad);
    let ready=emit(c,Op::Branch{test:0,nonzero:checked,zero:bad});"""),
        ("let bad=write_const(c,U23_OK,0,next);\n    u23_gate(c,bad,next)",
         "let bad=write_const(c,U21_READY,0,next);let bad=write_const(c,U23_OK,0,bad);\n    equal_const(c,U21_ACTIVE,1,bad,next)"),
        ("let invalid=write_const(c,U23_OK,0,resume);",
         """let invalid=write_const(c,U21_READY,0,resume);
    let invalid=write_const(c,U23_OK,0,invalid);"""),
    ])
    start=s.index("    let wp=u23_write(c,U23_PENDING,0,resume);")
    end=s.index("    assert!(matches!(&c[610]",start)
    s=s[:start]+"""    let wp=u23_write(c,U23_PENDING,0,resume);
    let b=emit(c,Op::Branch{test:2,nonzero:invalid,zero:wp});
    let maxcmp=emit(c,Op::LessThan{dst:2,lhs:1,rhs:0,next:b});
    let max=emit(c,Op::Const{dst:1,value:56173,next:maxcmp});
    let b=emit(c,Op::Branch{test:2,nonzero:max,zero:invalid});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:1,rhs:0,next:b});
    let last=u23_read(c,U23_LAST,1,cmp);
    let reload=u23_read(c,4000,0,last);
    let count_ok=emit(c,Op::Branch{test:2,nonzero:reload,zero:invalid});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:count_ok});
    let cap=emit(c,Op::Const{dst:1,value:3739,next:cmp});
    let count=u23_read(c,U23_COUNT,0,cap);
    let pending=equal_const(c,U23_PENDING,0,count,invalid);
    let checked=equal_const(c,U23_OK,1,pending,invalid);
    let store=u23_write(c,4000,0,checked);
    // Paid dynamic digit loop. r0=packed, r1=pointer, r2=end,
    // r3=digit/scratch. Empty recipe skips the loop.
    let head=emit(c,Op::Halt);
    let branch=emit(c,Op::Branch{test:3,nonzero:head,zero:store});
    let more=emit(c,Op::LessThan{dst:3,lhs:1,rhs:2,next:branch});
    let inc=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:more});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc});
    let add=emit(c,Op::Add{dst:0,lhs:0,rhs:3,next:one});
    let digit=emit(c,Op::Read{dst:3,address:1,next:add});
    let mut scale=digit;
    for _ in 0..2{scale=emit(c,Op::Add{dst:0,lhs:0,rhs:0,next:scale});}
    c[head]=Op::Add{dst:0,lhs:0,rhs:0,next:scale};
    let seed=emit(c,Op::Const{dst:0,value:1,next:more});
    let base=emit(c,Op::Const{dst:1,value:400,next:seed});
    let end=emit(c,Op::Add{dst:2,lhs:0,rhs:1,next:base});
    let offset=emit(c,Op::Const{dst:1,value:400,next:end});
    let yes=emit(c,Op::Branch{test:2,nonzero:offset,zero:invalid});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:yes});
    let six=emit(c,Op::Const{dst:1,value:6,next:cmp});
    let b=emit(c,Op::Branch{test:2,nonzero:invalid,zero:six});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let zero=emit(c,Op::Const{dst:1,value:0,next:cmp});
    let length=u23_read(c,310,0,zero);
    let gate=equal_const(c,U21_ACTIVE,1,length,resume);
    c[564]=Op::Const{dst:3,value:310,next:gate};
"""+s[end:]
    h.write_text(s)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("u21_passes.push((packed,w.cell(304).unwrap()));",
         """assert_eq!(w.cell(4000),Some(packed),"shared ID differs from actual pass");
      assert_eq!(w.cell(4227),Some(packed),"pending differs from actual pass");
      u21_passes.push((packed,w.cell(304).unwrap()));""")
    ]))

def audit(log,reference,u22d_log,u23b_log):
    b.audit(log,reference,u22d_log)
    import r24nt_factorial as t
    k=(6,0,0);new=t.load(log)[1][k];old=t.load(u23b_log)[1][k]
    def records(path,tag):
        return [{k:int(v) for k,v in (x.split("=",1) for x in l.split()[2:])}
                for l in Path(path).read_text().splitlines() if l.startswith(tag)]
    before=records(u23b_log,"U22A RESOURCE ");after=records(log,"U22A RESOURCE ")
    assert before and after
    peak=lambda rows:{k:max(r[k] for r in rows) for k in ("peak_cells","peak_units","nodes")}
    old_peak=peak(before);new_peak=peak(after)
    assert new_peak["nodes"]<old_peak["nodes"]
    print(json.dumps({"status":"SHARED_NATIVE_ENCODING_NOT_CERTIFICATE",
                      "old_peak":old_peak,"new_peak":new_peak,
                      "before":records(u23b_log,"U23B ACCOUNT "),
                      "after":records(log,"U23B ACCOUNT "),
                      "life_delta_vs_u23b":{f:int(new[f])-int(old[f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN U22D_LOG U23B_LOG")
