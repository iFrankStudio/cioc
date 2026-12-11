"""U21e: paid same-request suffix revalidation of native captured passes."""
import json
import sys
from pathlib import Path
import r24nu21c_native_capture as u21c
import r24nu6_restart as u6

EVALUATOR=Path("cl0/crates/world/tests/cl1b_c39_r24nu21d_paid_revalidation.rs")

def evaluator():
    s=EVALUATOR.read_text()
    s=s[s.index("const ID:"):s.index("fn oracle(")]
    s=s.replace("fn graph()->(Vec<Op>,usize){\n    let mut c=vec![Op::Halt];",
                "fn append_eval(c:&mut Vec<Op>,next:usize)->usize{")
    s=s.replace("&mut c","c")
    s=s.replace("constant(c,RESULT,1,0)","constant(c,RESULT,1,next)")
    s=s.replace("constant(c,RESULT,2,0)","constant(c,RESULT,2,next)")
    s=s.replace("(c,entry)","entry")
    assert "fn append_eval(" in s and "fn graph(" not in s
    return s

BATCH=r"""
const P:i64=4008;
const LIMIT:i64=4009;
const Q:i64=4010;
const END:i64=4011;
const COMPLETE:i64=4024;
const BASE:i64=4032;

fn version_dst(c:&mut Vec<Op>,next:usize)->usize{
    // Preserve r0 (new version), compute r1 = entry address + 1.
    let w=emit(c,Op::Write{address:1,value:0,next});
    let add=emit(c,Op::Add{dst:1,lhs:1,rhs:2,next:w});
    let one=emit(c,Op::Const{dst:2,value:1,next:add});
    read(c,P,1,one)
}

pub(super) fn attach(c:&mut Vec<Op>,gate:usize){
    assert!(matches!(&c[gate],Op::SenseOwnCredits{dst:0,..}));
    let original=c[gate].clone();
    let resume=emit(c,original);
    let commit=constant(c,COMPLETE,1,resume);
    let head=emit(c,Op::Halt);
    let qhead=emit(c,Op::Halt);

    let wp=write(c,P,0,head);
    let inc=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:wp});
    let two=emit(c,Op::Const{dst:1,value:2,next:inc});
    let advance=read(c,P,0,two);

    // A verified match advances only this entry's evidence boundary.
    let vw=version_dst(c,qhead);
    let wq=write(c,Q,0,vw);
    let add=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:wq});
    let four=emit(c,Op::Const{dst:1,value:4,next:add});
    let matched=read(c,Q,0,four);
    // A verified mismatch stores the actual negative evidence address.
    let vw=version_dst(c,advance);
    let neg=emit(c,Op::Sub{dst:0,lhs:1,rhs:0,next:vw});
    let zero=emit(c,Op::Const{dst:1,value:0,next:neg});
    let rejected=read(c,Q,0,zero);
    let b=emit(c,Op::Branch{test:2,nonzero:resume,zero:rejected});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let is_two=emit(c,Op::Const{dst:1,value:2,next:d});
    let b=emit(c,Op::Branch{test:2,nonzero:is_two,zero:matched});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let one=emit(c,Op::Const{dst:1,value:1,next:d});
    let finish=read(c,RESULT,0,one);
    let eval=append_eval(c,finish);

    // Load actual retained evidence, never a host-computed truth label.
    let mut load=eval;
    for (off,key) in [(0,A),(1,X),(2,Y),(3,LABEL)].into_iter().rev(){
        let store=write(c,key,0,load);
        let r=emit(c,Op::Read{dst:0,address:1,next:store});
        let add=emit(c,Op::Add{dst:1,lhs:1,rhs:2,next:r});
        let offset=emit(c,Op::Const{dst:2,value:off,next:add});
        load=read(c,Q,1,offset);
    }
    // Valid native pointers are aligned. Guard lower bound and end.
    let b=emit(c,Op::Branch{test:2,nonzero:resume,zero:load});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let low=emit(c,Op::Const{dst:1,value:2096,next:cmp});
    let b=emit(c,Op::Branch{test:2,nonzero:low,zero:resume});
    let less=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let b=emit(c,Op::Branch{test:2,nonzero:less,zero:advance});
    let diff=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let end=read(c,END,1,diff);
    let b=emit(c,Op::Branch{test:2,nonzero:advance,zero:end});
    let neg=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let zero=emit(c,Op::Const{dst:1,value:0,next:neg});
    let q=read(c,Q,0,zero);
    c[qhead]=Op::Const{dst:2,value:0,next:q};

    let qstore=write(c,Q,0,qhead);
    let vr=emit(c,Op::Read{dst:0,address:1,next:qstore});
    let add=emit(c,Op::Add{dst:1,lhs:1,rhs:2,next:vr});
    let one=emit(c,Op::Const{dst:2,value:1,next:add});
    let vp=read(c,P,1,one);
    let wi=write(c,ID,0,vp);
    let ir=emit(c,Op::Read{dst:0,address:1,next:wi});
    let start=read(c,P,1,ir);

    let b=emit(c,Op::Branch{test:2,nonzero:start,zero:commit});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let lim=read(c,LIMIT,1,cmp);
    let p=read(c,P,0,lim);
    c[head]=Op::Const{dst:2,value:0,next:p};

    let ptr=constant(c,P,BASE,head);
    let wl=write(c,LIMIT,0,ptr);
    let sum=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:wl});
    let base=emit(c,Op::Const{dst:1,value:BASE,next:sum});
    let twice=emit(c,Op::Add{dst:0,lhs:0,rhs:0,next:base});
    let cnt=read(c,4020,0,twice);
    let we=write(c,END,0,cnt);
    let b=emit(c,Op::Branch{test:2,nonzero:resume,zero:we});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:1,rhs:0,next:b});
    let high=emit(c,Op::Const{dst:1,value:2160,next:cmp});
    let snapshot=read(c,304,0,high);
    let b=emit(c,Op::Branch{test:2,nonzero:resume,zero:snapshot});
    let cmp=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let threshold=emit(c,Op::Const{dst:1,value:650000,next:cmp});
    let budget=emit(c,Op::SenseOwnCredits{dst:0,next:threshold});
    let b=emit(c,Op::Branch{test:0,nonzero:resume,zero:budget});
    let overflow=read(c,4021,0,b);
    let b=emit(c,Op::Branch{test:0,nonzero:overflow,zero:resume});
    let ready=read(c,4022,0,b);
    let clear=constant(c,COMPLETE,0,ready);
    let b=emit(c,Op::Branch{test:0,nonzero:clear,zero:resume});
    let active=read(c,4023,0,b);
    c[gate]=Op::Const{dst:2,value:0,next:active};
}
"""

def instrument():
    u21c.instrument()
    h=u6.BASE.HELPER
    source=h.read_text()
    source=u6.BASE.change(source,[
        ("write_const(c,U21_READY,0,count)","let start=write_const(c,U21_READY,0,count);write_const(c,4024,0,start)")
    ])
    h.write_text(source+"\nmod u21e {\nuse super::Op;\n"+evaluator()+BATCH+"\n}\npub fn u21_revalidate(c:&mut Vec<Op>,gate:usize){u21e::attach(c,gate);}\n")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("r24n_continuation::u21_hook(&mut code);assert!(code.len()<=3165+700);",
         "r24n_continuation::u21_hook(&mut code);r24n_continuation::u21_revalidate(&mut code,save_gate);assert!(code.len()<=3165+700);"),
        ("let mut u21_passes:Vec<(i64,i64)>=Vec::new();",
         "let mut u21_passes:Vec<(i64,i64)>=Vec::new();let mut u21_evals=0_u64;"),
        ("u21_cells=u21_cells.max(w.used_cells());u21_units=u21_units.max(w.occupied_units());\n     if ev.process==1",
         """u21_cells=u21_cells.max(w.used_cells());u21_units=u21_units.max(w.occupied_units());
     if ev.process==1{
      if let EventKind::CellWritten{key,value}=&ev.kind{
       if *key==4007&&(*value==1||*value==2){u21_evals+=1;}
      }
     }
     if ev.process==1"""),
        ("assert!(u21_cells<=1024&&u21_units<=5120);","assert!(u21_cells<=725+224&&u21_units<=5120);"),
        ("for i in 0..count{\n       assert_eq!((w.cell(4032+2*i).unwrap(),w.cell(4033+2*i).unwrap()),u21_passes[i as usize]);\n      }",
         """let complete=w.cell(4024)==Some(1);
      let end=w.cell(304).unwrap();
      let(mut stale,mut rejects,mut expected_evals)=(0_u64,0_u64,0_u64);
      for i in 0..count{
       let(id,old)=u21_passes[i as usize];
       assert_eq!(w.cell(4032+2*i),Some(id));
       let got=w.cell(4033+2*i).unwrap();
       let mut digits=Vec::new();let mut packed=id;
       while packed>1{digits.push(packed%8);packed/=8;}
       assert_eq!(packed,1);digits.reverse();
       assert!((2096..=2160).contains(&old)&&(2096..=2160).contains(&end)&&old<=end);
       assert_eq!((end-old)%4,0);
       if old<end{stale+=1;}
       let mut q=old;let mut expected=old;let mut allowed=vec![old];
       while q<end{
        let(mut a,x,y,label)=(w.cell(q).unwrap(),w.cell(q+1).unwrap(),w.cell(q+2).unwrap(),w.cell(q+3).unwrap());
        for d in &digits{a=match *d{0=>a+x,1=>a-x,2=>a+y,3=>a-y,4=>i64::from(a<x),5=>i64::from(x<a),_=>panic!("bad digit")};}
        expected_evals+=1;
        if a!=label{expected=-q;allowed.push(expected);break;}
        q+=4;expected=q;allowed.push(expected);
       }
       assert!(allowed.contains(&got),"unsupported evidence version");
       if complete{assert_eq!(got,expected);}
       if got<0{rejects+=1;}
      }
      if complete{assert!(!overflow);assert_eq!(u21_evals,expected_evals);}
      println!("U21E SUFFIX epoch={epoch} complete={complete} stale={stale} rejected={rejects} evaluated={u21_evals} expected_evals={expected_evals} end={end}");""")
    ]))

def audit(path,reference):
    u21c.audit(path,reference)
    records=[]
    for line in Path(path).read_text().splitlines():
        if line.startswith("U21E SUFFIX "):
            x=dict(kv.split("=",1) for kv in line.split()[2:])
            for k in ("epoch","stale","rejected","evaluated","expected_evals","end"):
                x[k]=int(x[k])
            records.append(x)
    assert any(x["complete"]=="true" and x["stale"]>0 and x["evaluated"]>0 for x in records),"no completed stale-candidate batch"
    print(json.dumps({"status":"PAID_SAME_REQUEST_REVALIDATION_NOT_CLOSURE","records":records},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument()
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument | audit LOG FROZEN")
