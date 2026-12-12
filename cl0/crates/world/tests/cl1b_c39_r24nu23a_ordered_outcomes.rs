//! U23a: paid single-writer ordered outcome accumulator component.
//! Fixture markers are not proof of grammar membership or native outcomes.
//! No production integration, no no-model certificate.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const OK:i64=4224;
const LAST:i64=4225;
const COUNT:i64=4226;
const PENDING:i64=4227;
const ID:i64=4228;
const OUTCOME:i64=4229;
const MAX_ID:i64=56173;
const CAP:i64=3739;

fn emit(c:&mut Vec<Op>,op:Op)->usize {let i=c.len();c.push(op);i}
fn read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    emit(c,Op::Const{dst:3,value:key,next:r})
}
fn write(c:&mut Vec<Op>,key:i64,value:usize,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value,next});
    emit(c,Op::Const{dst:3,value:key,next:w})
}
fn constant(c:&mut Vec<Op>,key:i64,value:i64,next:usize)->usize{
    let w=write(c,key,0,next);
    emit(c,Op::Const{dst:0,value,next:w})
}
fn equal(c:&mut Vec<Op>,key:i64,value:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value,next:d});
    read(c,key,0,v)
}
// Test one valid-state admission/outcome pair. A missing outcome leaves
// an outstanding admission. A new event must never reuse an incomplete pair.
fn graph()->(Vec<Op>,usize){
    let mut c=vec![Op::Halt];
    let invalid=constant(&mut c,OK,0,0);
    let clear=constant(&mut c,PENDING,0,0);
    let wc=write(&mut c,COUNT,0,clear);
    let inc=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:wc});
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:inc});
    let rc=read(&mut c,COUNT,0,one);
    let wl=write(&mut c,LAST,0,rc);
    let commit=read(&mut c,PENDING,0,wl);
    let absent=equal(&mut c,OUTCOME,0,0,invalid);
    let pass=equal(&mut c,OUTCOME,2,commit,absent);
    let reject=equal(&mut c,OUTCOME,1,commit,pass);
    let wp=write(&mut c,PENDING,0,reject);
    let admit=read(&mut c,ID,0,wp);

    let b=emit(&mut c,Op::Branch{test:2,nonzero:invalid,zero:admit});
    let d=emit(&mut c,Op::LessThan{dst:2,lhs:1,rhs:0,next:b});
    let max=emit(&mut c,Op::Const{dst:1,value:MAX_ID,next:d});
    let upper=read(&mut c,ID,0,max);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:upper,zero:invalid});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let id=read(&mut c,ID,1,cmp);
    let last=read(&mut c,LAST,0,id);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:invalid,zero:last});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let zero=emit(&mut c,Op::Const{dst:1,value:0,next:cmp});
    let nonnegative_last=read(&mut c,LAST,0,zero);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:nonnegative_last,zero:invalid});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let cap=emit(&mut c,Op::Const{dst:1,value:CAP,next:cmp});
    let count=read(&mut c,COUNT,0,cap);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:invalid,zero:count});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let zero=emit(&mut c,Op::Const{dst:1,value:0,next:cmp});
    let nonnegative_count=read(&mut c,COUNT,0,zero);
    let pending=equal(&mut c,PENDING,0,nonnegative_count,invalid);
    let entry=equal(&mut c,OK,1,pending,0);
    (c,entry)
}

fn run(code:&[Op],entry:usize,state:[i64;4],id:i64,outcome:i64,budget:u64)->([i64;4],u64){
    let mut w=World::with_strict_capacity(32,128,160);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (key,value) in [(OK,state[0]),(LAST,state[1]),(COUNT,state[2]),(PENDING,state[3]),(ID,id),(OUTCOME,outcome)]{
        w.intervene(Intervention::SetCell{key,value}).unwrap();
    }
    let mut steps=0_u64;
    while w.step(){
        steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-steps));
        assert_eq!(w.used_cells(),6);
        let ev=w.events().last().unwrap();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    ([w.cell(OK).unwrap(),w.cell(LAST).unwrap(),w.cell(COUNT).unwrap(),w.cell(PENDING).unwrap()],steps)
}

#[test]
fn u23a_paid_ordered_outcomes(){
    let (code,entry)=graph();assert!(code.len()<=100,"nodes={}",code.len());
    let cases=[
        ("first",[1,0,0,0],1,1,[1,1,1,0]),
        ("next",[1,1,1,0],8,2,[1,8,2,0]),
        ("duplicate",[1,8,2,0],8,1,[0,8,2,0]),
        ("backward",[1,8,2,0],7,1,[0,8,2,0]),
        ("pending",[1,8,2,9],10,1,[0,8,2,9]),
        ("full",[1,56172,3739,0],56173,1,[0,56172,3739,0]),
        ("last",[1,56172,3738,0],56173,1,[1,56173,3739,0]),
        ("invalid_id",[1,8,2,0],56174,1,[0,8,2,0]),
        ("missing_outcome",[1,8,2,0],9,0,[1,8,2,9]),
        ("invalid_outcome",[1,8,2,0],9,3,[0,8,2,9]),
        ("invalid_sticky",[0,8,2,0],9,1,[0,8,2,0]),
        ("negative_count",[1,8,-1,0],9,1,[0,8,-1,0]),
        ("negative_last",[1,-1,0,0],1,1,[0,-1,0,0]),
    ];
    let mut peak=0;
    for (name,state,id,outcome,expected) in cases{
        let (got,steps)=run(&code,entry,state,id,outcome,128);
        assert_eq!(got,expected,"case={name}");peak=peak.max(steps);
        println!("U23A CASE name={name} paid_steps={steps} state={got:?}");
    }
    let (_,done)=run(&code,entry,[1,8,2,0],9,1,128);
    let (partial,steps)=run(&code,entry,[1,8,2,0],9,1,done-2);
    assert_eq!(partial,[1,9,3,9]);assert_eq!(steps,done-2);
    assert!(peak<=100);
    println!("U23A ACCUMULATOR cases=14 nodes={} peak_paid_steps={peak} partial={partial:?}",code.len());
}
