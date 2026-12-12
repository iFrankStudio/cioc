//! U25f-A: paired native prediction on bounded descriptor domains.
//! Input descriptors are fixtures here, not yet supplied by U25e in-life.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn table()->[i64;56]{TABLE}
    pub fn old(p:&[i64],v:[i64;3])->i64{eval(p,v)}
}
const OLD:i64=100;const NEW:i64=101;const A:i64=102;const X:i64=103;const Y:i64=104;
const ACC:i64=105;const REM:i64=106;const POWER:i64=107;
const G:i64=108;const T:i64=109;const F:i64=110;
const OPRED:i64=111;const NPRED:i64=112;const VALID:i64=113;
const BUDGET:u64=2048;
fn emit(c:&mut Vec<Op>,op:Op)->usize{let i=c.len();c.push(op);i}
fn read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});emit(c,Op::Const{dst:3,value:key,next:r})
}
fn write(c:&mut Vec<Op>,key:i64,value:usize,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value,next});emit(c,Op::Const{dst:3,value:key,next:w})
}
fn constant(c:&mut Vec<Op>,key:i64,value:i64,next:usize)->usize{
    let w=write(c,key,0,next);emit(c,Op::Const{dst:0,value,next:w})
}
fn equal_reg(c:&mut Vec<Op>,id:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    emit(c,Op::Const{dst:1,value:id,next:d})
}
fn less(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value:limit,next:d});read(c,key,0,v)
}
// r0 nonnegative remainder, compute quotient into r1 via paid subtraction.
fn divmod(c:&mut Vec<Op>,base:i64,next:usize)->usize{
    let head=emit(c,Op::Halt);
    let inc=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:head});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc});
    let sub=emit(c,Op::Sub{dst:0,lhs:0,rhs:2,next:one});
    let b=emit(c,Op::Branch{test:3,nonzero:next,zero:sub});
    c[head]=Op::LessThan{dst:3,lhs:0,rhs:2,next:b};
    let v=emit(c,Op::Const{dst:2,value:base,next:head});
    emit(c,Op::Const{dst:1,value:0,next:v})
}
fn operation(c:&mut Vec<Op>,d:usize,acc:i64,next:usize)->usize{
    let op=match d{
        0|2=>Op::Add{dst:0,lhs:0,rhs:1,next},
        1|3=>Op::Sub{dst:0,lhs:0,rhs:1,next},
        4=>Op::LessThan{dst:0,lhs:0,rhs:1,next},
        5=>Op::LessThan{dst:0,lhs:1,rhs:0,next},
        _=>unreachable!(),
    };
    let op=emit(c,op);
    let rhs=read(c,if d==2||d==3{Y}else{X},1,op);
    read(c,acc,0,rhs)
}
pub(crate) fn graph()->(Vec<Op>,usize){graph_with_modes(false)}
const MODE:i64=114;
// Optional mode: 0=paired, 1=old only, 2=structural only.
// Default builder remains instruction-for-instruction unchanged.
pub(crate) fn graph_with_modes(modes:bool)->(Vec<Op>,usize){let (c,e,_)=graph_with_core(modes);(c,e)}
pub(crate) fn graph_with_core(modes:bool)->(Vec<Op>,usize,usize){
    let mut c=vec![Op::Halt];
    let commit=constant(&mut c,VALID,1,0);
    let publish=write(&mut c,NPRED,0,commit);
    let mut atoms=0;
    for d in (0..9).rev(){
        let calc=if d<3{read(&mut c,A+d as i64,0,publish)}else{operation(&mut c,d-3,A,publish)};
        atoms=equal_reg(&mut c,d as i64,calc,atoms);
    }
    let yes=read(&mut c,T,0,atoms);let no=read(&mut c,F,0,atoms);
    let mut guards=0;
    for (g,(i,j)) in [(A,X),(A,Y),(X,Y)].into_iter().enumerate().rev(){
        let b=emit(&mut c,Op::Branch{test:2,nonzero:no,zero:yes});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let rhs=read(&mut c,j,1,d);let lhs=read(&mut c,i,0,rhs);
        guards=equal_reg(&mut c,g as i64,lhs,guards);
    }
    let guard=read(&mut c,G,0,guards);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:guard,zero:0});
    let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let rhs=read(&mut c,F,1,d);let lhs=read(&mut c,T,0,rhs);
    let save_t=write(&mut c,T,1,lhs);let save_f=write(&mut c,F,0,save_t);
    let decode_tf=divmod(&mut c,9,save_f);
    let save_g=write(&mut c,G,1,decode_tf);
    let decode_g=divmod(&mut c,81,save_g);
    let load=read(&mut c,NEW,0,decode_g);
    let upper=less(&mut c,NEW,243,load,0);
    let structural=less(&mut c,NEW,0,0,upper);

    let old_exit=if modes{
        let b=equal_reg(&mut c,1,commit,structural);
        read(&mut c,MODE,0,b)
    }else{structural};
    let save_old=write(&mut c,OPRED,0,old_exit);
    let finish=read(&mut c,ACC,0,save_old);
    let head=emit(&mut c,Op::Halt);
    let reload=read(&mut c,REM,0,head);
    let mut advance=0;
    for p in [1_i64,8,64,512,4096]{
        let target=if p==1{finish}else{reload};
        let update=constant(&mut c,POWER,p/8,target);
        advance=equal_reg(&mut c,p,update,advance);
    }
    let advance=read(&mut c,POWER,0,advance);
    let save_acc=write(&mut c,ACC,0,advance);
    let mut choice=0;
    for d in (0..6).rev(){
        let calc=operation(&mut c,d,ACC,save_acc);
        choice=equal_reg(&mut c,d as i64,calc,choice);
    }
    // r0 remainder, r1 quotient (digit), r2 power, r3 scratch.
    let mov=emit(&mut c,Op::Add{dst:0,lhs:1,rhs:3,next:choice});
    let choose=emit(&mut c,Op::Const{dst:3,value:0,next:mov});
    let save_rem=write(&mut c,REM,0,choose);
    let peel=emit(&mut c,Op::Halt);
    let inc=emit(&mut c,Op::Add{dst:1,lhs:1,rhs:3,next:peel});
    let one=emit(&mut c,Op::Const{dst:3,value:1,next:inc});
    let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:2,next:one});
    let b=emit(&mut c,Op::Branch{test:3,nonzero:save_rem,zero:sub});
    c[peel]=Op::LessThan{dst:3,lhs:0,rhs:2,next:b};
    let power=read(&mut c,POWER,2,peel);
    c[head]=Op::Const{dst:1,value:0,next:power};
    // Native sentinel decode. Reject 0, negative, 2..7, >=65536.
    let save_power=write(&mut c,POWER,1,reload);
    let save_rem=write(&mut c,REM,0,save_power);
    let mut init=0;
    for n in (1..=5_u32).rev(){
        let p=8_i64.pow(n);
        let set_power=emit(&mut c,Op::Const{dst:1,value:p/8,next:save_rem});
        let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:2,next:set_power});
        let sentinel=emit(&mut c,Op::Const{dst:2,value:p,next:sub});
        let lower=less(&mut c,OLD,p,0,sentinel);
        init=less(&mut c,OLD,p*8,lower,init);
    }
    let one=equal_reg(&mut c,1,finish,init);
    let id=read(&mut c,OLD,0,one);
    let acc=write(&mut c,ACC,0,id);let a=read(&mut c,A,0,acc);
    let begin=if modes{
        let paired=equal_reg(&mut c,0,a,0);
        let old=equal_reg(&mut c,1,a,paired);
        let new=equal_reg(&mut c,2,structural,old);
        read(&mut c,MODE,0,new)
    }else{a};
    let entry=constant(&mut c,VALID,0,begin);
    (c,entry,guard)
}
fn recipes()->Vec<Vec<i64>>{
    let table=fixture::table();let mut out=vec![vec![]];let mut level=vec![vec![]];
    for _ in 0..5{
        let mut next=vec![];
        for p in &level{
            let row=p.last().map_or(0,|d|1+*d as usize);
            for d in 0..6_i64{if table[row*8..row*8+6].contains(&d){
                let mut q=p.clone();q.push(d);next.push(q);
            }}
        }
        out.extend(next.iter().cloned());level=next;
    }
    out
}
fn pack(p:&[i64])->i64{p.iter().fold(1,|a,d|8*a+d)}
fn predict(id:i64,v:[i64;3])->i64{
    let g=id/81;let t=(id%81)/9;let f=id%9;
    let (i,j)=[(0,1),(0,2),(1,2)][g as usize];
    let [a,x,y]=v;
    [a,x,y,a+x,a-x,a+y,a-y,i64::from(a<x),i64::from(x<a)][(if v[i]==v[j]{t}else{f}) as usize]
}
fn run(code:&[Op],entry:usize,old:i64,new:i64,v:[i64;3],budget:u64,expected:Option<(i64,i64)>)->(u64,Option<u64>){
    let mut w=World::with_strict_capacity(64,512,576);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (key,value) in [(OLD,old),(NEW,new),(A,v[0]),(X,v[1]),(Y,v[2])]{w.intervene(Intervention::SetCell{key,value}).unwrap();}
    let mut steps=0;let mut commit=None;
    while w.step(){
        steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-steps));assert!(w.used_cells()<=14);
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((ACC..=VALID).contains(key));
            if *key==VALID&&*value==1{assert!(commit.replace(steps).is_none());}
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.cell(VALID),Some(i64::from(expected.is_some())));
    if let Some((a,b))=expected{
        assert_eq!(w.cell(OPRED),Some(a),"old={old} v={v:?}");
        assert_eq!(w.cell(NPRED),Some(b),"new={new} v={v:?}");
        assert_eq!(steps,commit.unwrap()+1);
    }else{assert!(commit.is_none());}
    (steps,commit)
}
#[test]
fn u25fa_paid_pair_prediction(){
    let (code,entry)=graph();assert!(code.len()<=512);
    let mut cases=0;let mut peak=0;
    let inputs=[[7,-2,4],[-3,5,-3]];
    for p in recipes(){for v in inputs{
        let (steps,_)=run(&code,entry,pack(&p),90,v,BUDGET,Some((fixture::old(&p,v),predict(90,v))));
        peak=peak.max(steps);cases+=1;
    }}
    for g in 0..3{for t in 0..9{for f in 0..9{if t!=f{for v in inputs{
        let id=g*81+t*9+f;
        let (steps,_)=run(&code,entry,1,id,v,BUDGET,Some((v[0],predict(id,v))));
        peak=peak.max(steps);cases+=1;
    }}}}}
    assert_eq!(cases,7910);
    for (o,n) in [(0,90),(-1,90),(2,90),(14,90),(15,90),(65536,90),(1,-1),(1,243),(1,0),(1,91)]{
        // 91 has true=1,false=1, excluded.
        run(&code,entry,o,n,inputs[0],BUDGET,None);cases+=1;
    }
    let (_,commit)=run(&code,entry,1,90,inputs[1],BUDGET,Some((inputs[1][0],predict(90,inputs[1]))));
    run(&code,entry,1,90,inputs[1],commit.unwrap()-1,None);cases+=1;
    println!("U25FA NATIVE cases={cases} nodes={} peak_paid_steps={peak}",code.len());
}

fn run_mode(code:&[Op],entry:usize,mode:i64,old:i64,new:i64,v:[i64;3],expected:Option<(Option<i64>,Option<i64>)>)->u64{
    let mut w=World::with_strict_capacity(64,512,576);
    let mut p=Process::new(1,code.to_vec(),BUDGET);p.pc=entry;w.load(p).unwrap();
    for (key,value) in [(MODE,mode),(OLD,old),(NEW,new),(A,v[0]),(X,v[1]),(Y,v[2])]{
        w.intervene(Intervention::SetCell{key,value}).unwrap();
    }
    let mut steps=0;let mut commit=None;
    while w.step(){
        steps+=1;assert_eq!(w.total_compute_inventory(),Some(BUDGET-steps));
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        match &ev.kind{
            EventKind::CellRead{key,..}=>{
                if mode==1{assert_ne!(*key,NEW);}
                if mode==2{assert_ne!(*key,OLD);}
            },
            EventKind::CellWritten{key,value}=>{
                assert!((ACC..=VALID).contains(key));
                if *key==VALID&&*value==1{assert!(commit.replace(steps).is_none());}
            },
            _=>{},
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (key,value) in [(MODE,mode),(OLD,old),(NEW,new),(A,v[0]),(X,v[1]),(Y,v[2])]{assert_eq!(w.cell(key),Some(value));}
    assert_eq!(w.cell(VALID),Some(i64::from(expected.is_some())));
    if let Some((o,n))=expected{
        assert_eq!(w.cell(OPRED),o);assert_eq!(w.cell(NPRED),n);
        assert_eq!(steps,commit.unwrap()+1);
    }else{assert!(commit.is_none());}
    steps
}
#[test]
fn u28a_shared_prediction_modes(){
    let (base,be)=graph();let (code,entry)=graph_with_modes(true);
    assert_eq!(base.len(),321);assert!(code.len()<=512);
    let mut cases=0;let mut old_peak=0;let mut new_peak=0;let mut pair_peak=0;
    let mut paired_base_peak=0;
    for p in recipes(){for v in [[7,-2,4],[-3,5,-3]]{
        let id=pack(&p);let o=fixture::old(&p,v);let n=predict(90,v);
        old_peak=old_peak.max(run_mode(&code,entry,1,id,-1,v,Some((Some(o),None))));
        pair_peak=pair_peak.max(run_mode(&code,entry,0,id,90,v,Some((Some(o),Some(n)))));
        paired_base_peak=paired_base_peak.max(run(&base,be,id,90,v,BUDGET,Some((o,n))).0);
        cases+=3;
    }}
    for g in 0..3{for t in 0..9{for f in 0..9{if t!=f{
        let id=g*81+t*9+f;
        for v in [[7,-2,4],[-3,5,-3]]{
            let n=predict(id,v);
            new_peak=new_peak.max(run_mode(&code,entry,2,-1,id,v,Some((None,Some(n)))));
            pair_peak=pair_peak.max(run_mode(&code,entry,0,1,id,v,Some((Some(v[0]),Some(n)))));
            paired_base_peak=paired_base_peak.max(run(&base,be,1,id,v,BUDGET,Some((v[0],n))).0);
            cases+=3;
        }
    }}}}
    for (mode,o,n) in [(-1,1,90),(3,1,90),(1,-1,90),(1,14,90),(2,1,-1),(2,1,91)]{
        run_mode(&code,entry,mode,o,n,[7,-2,4],None);cases+=1;
    }
    assert_eq!(cases,23736);
    println!("U28A NATIVE cases={cases} original={} shared={} old_peak={old_peak} structural_peak={new_peak} pair_peak={pair_peak} original_pair_peak={paired_base_peak} two_disjoint_shared_copies={}",
        base.len(),code.len(),2*code.len());
}

const CALL_REQ:i64=115;
const CALL_RESP:i64=116;
const CALL_MASK:i64=117;
const CALL_LIMIT:i64=118;
const CALL_BUDGET:u64=16000;
fn repeated_graph()->(Vec<Op>,usize){
    let (mut c,predict)=graph_with_modes(true);
    assert!(matches!(c[0],Op::Halt));
    let halt=emit(&mut c,Op::Halt);
    let reset=emit(&mut c,Op::Halt);
    let request=emit(&mut c,Op::Halt);
    let stop=emit(&mut c,Op::Branch{test:2,nonzero:reset,zero:halt});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:stop});
    let limit=read(&mut c,CALL_LIMIT,1,diff);
    let w=write(&mut c,CALL_RESP,0,limit);
    let respond=read(&mut c,CALL_REQ,0,w);
    let mask0=constant(&mut c,CALL_MASK,0,respond);
    let mask1=constant(&mut c,CALL_MASK,1,respond);
    let mask2=constant(&mut c,CALL_MASK,2,respond);
    let mask3=constant(&mut c,CALL_MASK,3,respond);
    let pair=equal_reg(&mut c,0,mask3,mask0);
    let old=equal_reg(&mut c,1,mask1,pair);
    let new=equal_reg(&mut c,2,mask2,old);
    let mode=read(&mut c,MODE,0,new);
    let valid=equal_reg(&mut c,1,mode,mask0);
    let route=read(&mut c,VALID,0,valid);
    c[0]=Op::Const{dst:3,value:0,next:route};
    let w=write(&mut c,CALL_REQ,0,predict);
    let a=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:a});
    let increment=read(&mut c,CALL_REQ,0,one);
    c[request]=Op::Const{dst:3,value:0,next:increment};
    let clear=constant(&mut c,CALL_MASK,0,request);
    let invalidate=constant(&mut c,VALID,0,clear);
    c[reset]=Op::Const{dst:3,value:0,next:invalidate};
    let init=constant(&mut c,CALL_RESP,0,reset);
    let entry=constant(&mut c,CALL_REQ,0,init);
    (c,entry)
}
#[derive(Clone,Copy,Debug)]
struct Call{mode:i64,old:i64,new:i64,v:[i64;3],want:[Option<i64>;2]}
const CALLS:[Call;8]=[
    Call{mode:0,old:8,new:90,v:[7,-2,4],want:[Some(5),Some(7)]},
    Call{mode:1,old:1,new:-1,v:[-3,5,-3],want:[Some(-3),None]},
    Call{mode:1,old:14,new:90,v:[2,3,2],want:[None,None]},
    Call{mode:2,old:-1,new:90,v:[2,3,2],want:[None,Some(3)]},
    Call{mode:2,old:1,new:91,v:[8,-4,8],want:[None,None]},
    Call{mode:3,old:1,new:90,v:[4,1,4],want:[None,None]},
    Call{mode:0,old:1,new:90,v:[-3,5,-3],want:[Some(-3),Some(5)]},
    Call{mode:1,old:8,new:243,v:[9,2,9],want:[Some(11),None]},
];
#[derive(Default)]
struct CallTrace{
    steps:u64,requests:Vec<u64>,responses:Vec<u64>,mask:i64,valid:i64,req:i64,resp:i64,
}
fn run_repeated(code:&[Op],entry:usize,budget:u64)->CallTrace{
    let mut w=World::with_strict_capacity(64,512,576);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    w.intervene(Intervention::SetCell{key:CALL_LIMIT,value:CALLS.len() as i64}).unwrap();
    let mut r=CallTrace::default();
    let mut prior=[None,None];let mut writes=[0_usize;2];
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        match &ev.kind{
            EventKind::CellRead{key,..} if r.requests.len()>r.responses.len()=>{
                let q=CALLS[r.requests.len()-1];
                if q.mode==1{assert_ne!(*key,NEW);}
                if q.mode==2{assert_ne!(*key,OLD);}
            },
            EventKind::CellWritten{key,value}=>{
                assert!((ACC..=VALID).contains(key)||(CALL_REQ..=CALL_MASK).contains(key));
                match (*key,*value){
                    (CALL_REQ,n) if n>0=>{
                        assert_eq!(n,r.requests.len() as i64+1);
                        assert_eq!(r.requests.len(),r.responses.len());
                        assert_eq!(w.cell(VALID),Some(0));assert_eq!(w.cell(CALL_MASK),Some(0));
                        prior=[w.cell(OPRED),w.cell(NPRED)];writes=[0,0];
                        let q=CALLS[(n-1) as usize];
                        let inv=w.total_compute_inventory();
                        for (key,value) in [(MODE,q.mode),(OLD,q.old),(NEW,q.new),(A,q.v[0]),(X,q.v[1]),(Y,q.v[2])]{
                            w.intervene(Intervention::SetCell{key,value}).unwrap();
                        }
                        assert_eq!(w.total_compute_inventory(),inv);
                        r.requests.push(r.steps);
                    },
                    (OPRED,_)=>{assert!(r.requests.len()>r.responses.len());writes[0]+=1;},
                    (NPRED,_)=>{assert!(r.requests.len()>r.responses.len());writes[1]+=1;},
                    (CALL_RESP,n) if n>0=>{
                        assert_eq!(n,r.responses.len() as i64+1);
                        assert_eq!(r.requests.len(),r.responses.len()+1);
                        assert_eq!(w.cell(CALL_REQ),Some(n));
                        let q=CALLS[(n-1) as usize];
                        let mask=i64::from(q.want[0].is_some())+2*i64::from(q.want[1].is_some());
                        assert_eq!(w.cell(CALL_MASK),Some(mask));assert_eq!(w.cell(VALID),Some(i64::from(mask!=0)));
                        for (i,key) in [OPRED,NPRED].into_iter().enumerate(){
                            assert_eq!(writes[i],usize::from(q.want[i].is_some()));
                            assert_eq!(w.cell(key),q.want[i].or(prior[i]));
                        }
                        for (key,value) in [(MODE,q.mode),(OLD,q.old),(NEW,q.new),(A,q.v[0]),(X,q.v[1]),(Y,q.v[2])]{
                            assert_eq!(w.cell(key),Some(value));
                        }
                        r.responses.push(r.steps);
                    },
                    _=>{},
                }
            },
            _=>{},
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.process(1).unwrap().code.nodes,code);
    r.mask=w.cell(CALL_MASK).unwrap_or(0);r.valid=w.cell(VALID).unwrap_or(0);
    r.req=w.cell(CALL_REQ).unwrap_or(0);r.resp=w.cell(CALL_RESP).unwrap_or(0);
    r
}
#[test]
fn u28b_repeated_scoped_native_calls(){
    let (code,entry)=repeated_graph();assert!(code.len()<=512);
    let full=run_repeated(&code,entry,CALL_BUDGET);
    assert_eq!(full.requests.len(),CALLS.len());assert_eq!(full.responses.len(),CALLS.len());
    assert_eq!((full.req,full.resp,full.mask,full.valid),(8,8,1,1));
    for (i,(&req,&resp)) in full.requests.iter().zip(&full.responses).enumerate(){
        let cut=run_repeated(&code,entry,resp-1);
        assert_eq!(cut.steps,resp-1);assert_eq!(cut.req,(i+1) as i64);assert_eq!(cut.resp,i as i64);
        assert_eq!(cut.responses.len(),i);
        let cut=run_repeated(&code,entry,req-1);
        assert_eq!(cut.steps,req-1);assert_eq!(cut.req,i as i64);assert_eq!(cut.resp,i as i64);
        assert_eq!((cut.mask,cut.valid),(0,0));
        println!("U28B CALL ordinal={} mode={} request={req} response={resp} interval={}",i+1,CALLS[i].mode,resp-req);
    }
    println!("U28B NATIVE calls={} cuts={} nodes={} paid_steps={}",CALLS.len(),2*CALLS.len(),code.len(),full.steps);
}
