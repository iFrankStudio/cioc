//! U22b: compact shared-stage evaluator, same valid input domain as U21d.
//! Native instructions only; independent observer checks results.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const ID:i64=4000;
const A:i64=4001;
const X:i64=4002;
const Y:i64=4003;
const LABEL:i64=4004;
const ACC:i64=4005;
const REM:i64=4006;
const RESULT:i64=4007;
const POWER:i64=4012;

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

// r0 contains the sentinel-free remainder at entry; peel one digit
// and evaluate it on the accumulator. r1 digit, r2 power, r3 scratch.
fn stage(c:&mut Vec<Op>,next:usize)->usize {
    let save=write(c,ACC,0,next);
    let mut dispatch=0; // valid input only; digit outside 0..5 is not supported
    for d in (0..6).rev(){
        let op=match d{
            0|2=>Op::Add{dst:0,lhs:0,rhs:1,next:save},
            1|3=>Op::Sub{dst:0,lhs:0,rhs:1,next:save},
            4=>Op::LessThan{dst:0,lhs:0,rhs:1,next:save},
            _=>Op::LessThan{dst:0,lhs:1,rhs:0,next:save},
        };
        let op=emit(c,op);
        let operand=read(c,if d==2||d==3{Y}else{X},1,op);
        let acc=read(c,ACC,0,operand);
        let b=emit(c,Op::Branch{test:2,nonzero:dispatch,zero:acc});
        let cmp=emit(c,Op::Sub{dst:2,lhs:1,rhs:3,next:b});
        dispatch=emit(c,Op::Const{dst:3,value:d,next:cmp});
    }
    let saved=write(c,REM,0,dispatch);
    let head=emit(c,Op::Halt);
    let inc=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:head});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc});
    let sub=emit(c,Op::Sub{dst:0,lhs:0,rhs:2,next:one});
    let b=emit(c,Op::Branch{test:3,nonzero:saved,zero:sub});
    c[head]=Op::LessThan{dst:3,lhs:0,rhs:2,next:b};
    let p=read(c,POWER,2,head);
    emit(c,Op::Const{dst:1,value:0,next:p})
}

fn graph()->(Vec<Op>,usize){
    let mut c=vec![Op::Halt];
    let yes=constant(&mut c,RESULT,1,0);
    let no=constant(&mut c,RESULT,2,0);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:no,zero:yes});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let label=read(&mut c,LABEL,1,diff);
    let finish=read(&mut c,ACC,0,label);
    // One paid loop, not five copies of the six-operation dispatch.
    let loop_head=emit(&mut c,Op::Halt);
    let reload=read(&mut c,REM,0,loop_head);
    let invalid=constant(&mut c,RESULT,0,0);
    let mut advance=invalid;
    for p in [1_i64,8,64,512,4096] {
        let target=if p==1 {finish}else{reload};
        let update=constant(&mut c,POWER,p/8,target);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:advance,zero:update});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        advance=emit(&mut c,Op::Const{dst:1,value:p,next:d});
    }
    let advance=read(&mut c,POWER,0,advance);
    let digit=stage(&mut c,advance);
    c[loop_head]=Op::Const{dst:3,value:0,next:digit};

    // Share initialization too: r0 = remainder, r1 = first power.
    let init=write(&mut c,POWER,1,reload);
    let store=write(&mut c,REM,0,init);
    let mut choice=finish;
    for n in 1..=5_u32 {
        let power=8_i64.pow(n-1);
        let set_power=emit(&mut c,Op::Const{dst:1,value:power,next:store});
        let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:2,next:set_power});
        let b=emit(&mut c,Op::Branch{test:1,nonzero:choice,zero:sub});
        let cmp=emit(&mut c,Op::LessThan{dst:1,lhs:0,rhs:2,next:b});
        choice=emit(&mut c,Op::Const{dst:2,value:8_i64.pow(n),next:cmp});
    }
    let id=read(&mut c,ID,0,choice);
    let acc=write(&mut c,ACC,0,id);
    let input=read(&mut c,A,0,acc);
    let entry=constant(&mut c,RESULT,0,input);
    (c,entry)
}

fn oracle(p:&[i64],mut a:i64,x:i64,y:i64)->i64{
    for &d in p{a=match d{0=>a+x,1=>a-x,2=>a+y,3=>a-y,4=>i64::from(a<x),5=>i64::from(x<a),_=>unreachable!()};}
    a
}

fn run(code:&[Op],entry:usize,id:i64,input:[i64;3],label:i64,budget:u64,expected:i64)->u64{
    let mut w=World::with_strict_capacity(32,512,544);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (key,value) in [(ID,id),(A,input[0]),(X,input[1]),(Y,input[2]),(LABEL,label)]{
        w.intervene(Intervention::SetCell{key,value}).unwrap();
    }
    let mut steps=0_u64;
    while w.step(){
        steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-steps));
        assert!(w.used_cells()<=9);
        let ev=w.events().last().unwrap();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.cell(RESULT),Some(expected));
    if expected!=0{assert!(matches!(&w.events().last().unwrap().kind,EventKind::Halted));}
    else{assert_eq!(steps,budget);}
    steps
}

#[test]
fn u22b_compact_paid_revalidation(){
    let (code,entry)=graph();assert!(code.len()<=160,"compact graph nodes={}",code.len());
    let mut peak=0;let mut total=0;let mut cases=0;
    for n in 0..=5_u32{
        for mut i in 0..6_usize.pow(n){
            let mut p=vec![0_i64;n as usize];
            for d in p.iter_mut().rev(){*d=(i%6) as i64;i/=6;}
            let id=p.iter().fold(1,|a,&d|8*a+d);
            for (j,input) in [[7,-2,4],[-8,3,-5]].into_iter().enumerate(){
                let result=oracle(&p,input[0],input[1],input[2]);
                let label=result+j as i64;
                let steps=run(&code,entry,id,input,label,512,if j==0{1}else{2});
                peak=peak.max(steps);total+=steps;cases+=1;
            }
        }
    }
    assert_eq!(cases,18662);
    let input=[7,-2,4];let p=[5,0,0,4,4];
    let id=p.iter().fold(1,|a,&d|8*a+d);
    let label=oracle(&p,input[0],input[1],input[2]);
    let done=run(&code,entry,id,input,label,512,1);
    run(&code,entry,id,input,label,done-2,0);
    assert!(peak<=512);
    println!("U22B COMPACT cases={cases} nodes={} peak_paid_steps={peak} total_paid_steps={total}",code.len());
}
