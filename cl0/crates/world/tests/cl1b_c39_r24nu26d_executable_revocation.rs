//! U26d: native revocation of actual executable specialization.
use cl0_world::{EventKind,Intervention,Op,Origin,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu26c_endogenous_specialization.rs"]
mod compiled;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
}
const READY:i64=407;const RESULT:i64=408;const VALID:i64=409;
const TASK:i64=410;const CHAIN:i64=411;const FEEDBACK:i64=412;
const LOSS:i64=413;const COUNT:i64=414;const ROLLED:i64=415;const DONE:i64=416;
const SAVE:i64=420;const LOG:i64=430;const ADOPT:i64=262;
const BUDGET:u64=5_000_000;
const HELD:[[i64;3];3]=[[11,-8,11],[7,-3,7],[-8,9,-8]];
const REVIEW:[[i64;3];3]=[[6,-2,6],[-4,7,-4],[5,2,5]];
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
fn compare(c:&mut Vec<Op>,key:i64,value:i64,lt:bool,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:if lt{yes}else{no},zero:if lt{no}else{yes}});
    let d=emit(c,if lt{Op::LessThan{dst:2,lhs:0,rhs:1,next:b}}else{Op::Sub{dst:2,lhs:0,rhs:1,next:b}});
    let v=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,v)
}
fn inc(c:&mut Vec<Op>,key:i64,next:usize)->usize{
    let w=write(c,key,0,next);let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let v=emit(c,Op::Const{dst:1,value:1,next:a});read(c,key,0,v)
}
pub(crate) fn graph()->compiled::Graph{graph_with_quotient(false)}
pub(crate) fn graph_with_quotient(compact:bool)->compiled::Graph{graph_with_shared(compact,false)}
pub(crate) fn graph_with_shared(compact:bool,shared:bool)->compiled::Graph{graph_with_scope(compact,shared,false)}
pub(crate) fn graph_with_scope(compact:bool,shared:bool,tier:bool)->compiled::Graph{
    let mut g=compiled::graph_with_scope(compact,shared,tier);let c=&mut g.code;
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let commits=c.iter().filter_map(|op|{
        if let Op::Const{dst:0,value:1,next:a}=op{
            if let Op::Const{dst:3,value:VALID,next:w}=&c[*a]{
                if matches!(&c[*w],Op::Write{address:3,value:0,..}){return Some(*w);}
            }
        }
        None
    }).collect::<Vec<_>>();
    assert_eq!(commits.len(),1);
    let w=commits[0];let resume=match &c[w]{Op::Write{next,..}=>*next,_=>unreachable!()};
    let halt=emit(c,Op::Halt);
    let count=inc(c,COUNT,resume);
    let bad=inc(c,LOSS,count);
    let b=emit(c,Op::Branch{test:2,nonzero:bad,zero:count});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let rhs=read(c,RESULT,1,d);let lhs=read(c,FEEDBACK,0,rhs);
    let mut monitor=halt;
    for i in (0..3_i64).rev(){
        let save=write(c,LOG+i,0,lhs);
        let v=read(c,FEEDBACK,0,save);
        monitor=compare(c,TASK,i+1,false,v,monitor);
    }
    c[w]=Op::Write{address:3,value:0,next:monitor};
    let done=constant(c,DONE,1,halt);
    let rolled=constant(c,ROLLED,1,done);
    let mut restore=rolled;
    for j in (0..3).rev(){
        let b=emit(c,Op::Branch{test:2,nonzero:halt,zero:restore});
        let d=emit(c,Op::Sub{dst:2,lhs:2,rhs:0,next:b});
        let r=emit(c,Op::ReadNext{dst:2,node:1,next:d});
        let p=emit(c,Op::PatchNext{node:1,target:0,next:r});
        let n=emit(c,Op::Const{dst:1,value:g.edges[j] as i64,next:p});
        restore=read(c,SAVE+j as i64,0,n);
    }
    let revoke=constant(c,ADOPT,0,restore);
    let revoke=constant(c,READY,0,revoke);
    let revoke=constant(c,VALID,0,revoke);
    let classify=compare(c,LOSS,2,true,done,revoke);
    let count=compare(c,COUNT,3,false,classify,halt);
    let chain=compare(c,CHAIN,1,false,count,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:chain};
    let mut entry=g.entry;
    for (key,value) in [(LOSS,0),(COUNT,0),(ROLLED,0),(DONE,0)]{
        entry=constant(c,key,value,entry);
    }
    for j in (0..3).rev(){
        let w=write(c,SAVE+j as i64,0,entry);
        let r=emit(c,Op::ReadNext{dst:0,node:1,next:w});
        entry=emit(c,Op::Const{dst:1,value:g.edges[j] as i64,next:r});
    }
    g.entry=entry;g
}
#[derive(Clone,Copy,Debug)]
enum Reply{New,Old,Outsider}
fn truth(r:Reply,[a,x,y]:[i64;3])->i64{match r{
    Reply::New=>if a==y{x}else{a},Reply::Old=>a,Reply::Outsider=>100}}
#[derive(Default)]
struct Run{steps:u64,edits:usize,outputs:Vec<i64>,feedback:Vec<i64>,saves:usize,
    first_restore:Option<u64>,rollback:Option<u64>,done:Option<u64>,ready:i64,adopt:i64,loss:i64,
    cells:usize,units:usize}
fn run(g:&compiled::Graph,history:&[[i64;4]],initial:Reply,later:Reply,error:Option<usize>,budget:u64)->Run{
    let mut w=World::with_strict_capacity(300,2200,2500).with_native_executable_edit_trace();
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:2000+(4*i+j) as i64,value:v}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        w.intervene(Intervention::SetCell{key:140+(row*6+d) as i64,value:i64::from(table[row*8..row*8+6].contains(&(d as i64)))}).unwrap();
    }}
    let mut r=Run::default();let mut expected=g.code.clone();
    let mut probes=vec![];let mut diag=vec![];let mut review=vec![];
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert_eq!(ev.origin,Origin::Internal(1));
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        match &ev.kind{
            EventKind::ExecutableEdgePatched{node,before,after}=>{
                assert!(r.edits<6);let j=r.edits%3;assert_eq!(*node,g.edges[j]);
                assert!(matches!(&expected[*node],Op::Const{next,..} if *next==*before));
                if r.edits<3{
                    assert_eq!(r.saves,3);assert_eq!(*after,g.bases[j]+[1,1,0][j]);
                }else{
                    assert_eq!(w.cell(READY),Some(0));assert_eq!(w.cell(VALID),Some(0));assert_eq!(w.cell(ADOPT),Some(0));
                    assert_eq!(w.cell(SAVE+j as i64),Some(*after as i64));
                    if r.edits==3{r.first_restore=Some(r.steps);}
                }
                expected[*node]=Op::Const{dst:3,value:0,next:*after};r.edits+=1;
            },
            EventKind::CellWritten{key,value}=>{
                assert!(![251,268,FEEDBACK].contains(key));
                match (*key,*value){
                    (k,v) if (SAVE..SAVE+3).contains(&k)=>{
                        let j=r.saves;assert_eq!(k,SAVE+j as i64);
                        assert!(matches!(&g.code[g.edges[j]],Op::Const{next,..} if *next==v as usize));r.saves+=1;
                    },
                    (250,n) if n>0=>{
                        let base=3000+5*(n-1);let row:[i64;5]=std::array::from_fn(|i|w.cell(base+i as i64).unwrap());
                        let v=truth(initial,[row[0],row[1],row[2]]);
                        w.intervene(Intervention::SetCell{key:251,value:v}).unwrap();probes.push(row);diag.push(v);
                    },
                    (264,n) if n>0=>{
                        let v=REVIEW[(n-1) as usize];
                        for (k,value) in [(222,v[0]),(223,v[1]),(224,v[2])]{w.intervene(Intervention::SetCell{key:k,value}).unwrap();}
                    },
                    (266,1)=>{
                        let v=REVIEW[review.len()];let label=truth(initial,v);
                        w.intervene(Intervention::SetCell{key:268,value:label}).unwrap();review.push(label);
                    },
                    (TASK,n) if n>0=>{
                        assert_eq!(n,r.outputs.len() as i64+1);
                        let v=HELD[(n-1) as usize];assert!(!history.iter().any(|h|h[..3]==v));
                        for (k,value) in [(401,v[0]),(402,v[1]),(403,v[2])]{w.intervene(Intervention::SetCell{key:k,value}).unwrap();}
                    },
                    (VALID,1)=>{
                        let i=r.outputs.len();let v=HELD[i];let p=w.cell(RESULT).unwrap();
                        assert_eq!(p,truth(Reply::New,v));assert_ne!(p,truth(Reply::Old,v));
                        let label=truth(if error==Some(i){match later{Reply::New=>Reply::Old,Reply::Old=>Reply::New,Reply::Outsider=>Reply::Outsider}}else{later},v);
                        w.intervene(Intervention::SetCell{key:FEEDBACK,value:label}).unwrap();
                        r.outputs.push(p);r.feedback.push(label);
                    },
                    (ROLLED,1)=>{assert_eq!(r.edits,6);assert!(r.rollback.replace(r.steps).is_none());},
                    (DONE,1)=>{assert_eq!(r.outputs.len(),3);assert!(r.done.replace(r.steps).is_none());},
                    _=>{},
                }
            },
            _=>{},
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.process(1).unwrap().code.nodes,expected);
    if r.rollback.is_some(){assert_eq!(expected,g.code);}
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){assert_eq!(w.cell(2000+(4*i+j) as i64),Some(v));}}
    for (i,row) in probes.iter().enumerate(){for (j,&v) in row.iter().enumerate(){assert_eq!(w.cell(3000+(5*i+j) as i64),Some(v));}}
    for (i,&v) in diag.iter().enumerate(){assert_eq!(w.cell(256+i as i64),Some(v));}
    for (i,&v) in review.iter().enumerate(){let x=REVIEW[i];let row=[x[0],x[1],x[2],truth(Reply::Old,x),truth(Reply::New,x),v];for (j,&v) in row.iter().enumerate(){assert_eq!(w.cell(3100+(6*i+j) as i64),Some(v));}}
    for (i,&v) in r.feedback.iter().enumerate(){assert_eq!(w.cell(LOG+i as i64),Some(v));}
    for j in 0..3{assert!(matches!(&g.code[g.edges[j]],Op::Const{next,..} if w.cell(SAVE+j as i64)==Some(*next as i64)));}
    r.ready=w.cell(READY).unwrap_or(0);r.adopt=w.cell(ADOPT).unwrap_or(0);r.loss=w.cell(LOSS).unwrap_or(0);
    assert_eq!(w.cell(ROLLED).unwrap_or(0),i64::from(r.rollback.is_some()));
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(r.done.is_some()));
    if r.done.is_some(){assert_eq!(r.loss,r.outputs.iter().zip(&r.feedback).filter(|(a,b)|a!=b).count() as i64);}
    r
}
#[test]
fn u26d_native_executable_revocation(){
    let g=graph();assert!(g.code.len()<=2200);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for (later,rollback) in [(Reply::New,false),(Reply::Old,true),(Reply::Outsider,true)]{
        for error in [None,Some(0),Some(1),Some(2)]{
            if matches!(later,Reply::Outsider)&&error.is_some(){continue;}
            let r=run(&g,&history,Reply::New,later,error,BUDGET);
            assert!(r.done.is_some());assert_eq!(r.rollback.is_some(),rollback);
            assert_eq!(r.edits,if rollback{6}else{3});assert_eq!(r.ready,i64::from(!rollback));assert_eq!(r.adopt,i64::from(!rollback));
            peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
            println!("U26D CASE later={later:?} error={error:?} loss={} rollback={rollback} edits={} steps={}",r.loss,r.edits,r.steps);
            if matches!(later,Reply::Old)&&error.is_none(){
                for (name,budget,edits) in [("restore",r.first_restore.unwrap()-1,3),("rollback_commit",r.rollback.unwrap()-1,6)]{
                    let cut=run(&g,&history,Reply::New,later,error,budget);
                    assert_eq!(cut.steps,budget);assert!(cut.rollback.is_none()&&cut.done.is_none());
                    assert_eq!(cut.edits,edits);assert_eq!((cut.ready,cut.adopt),(0,0));cases+=1;
                    println!("U26D CUT name={name} budget={budget} edits={edits} ready=0");
                }
            }
        }
    }
    let r=run(&g,&history,Reply::Old,Reply::New,None,BUDGET);
    assert_eq!(r.edits,0);assert!(r.outputs.is_empty()&&r.done.is_none());cases+=1;
    println!("U26D NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",g.code.len());
}
