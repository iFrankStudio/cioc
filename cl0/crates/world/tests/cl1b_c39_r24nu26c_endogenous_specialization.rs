//! U26c: endogenous reviewed structural model drives real native code edits.
//! The host supplies only environment responses and task inputs.
use cl0_world::{EventKind,Intervention,Op,Origin,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25i_reversible_review.rs"]
mod review;
#[allow(dead_code)]
#[path="cl1b_c39_r24nu26a_executable_specialization.rs"]
mod specialization;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
}
const REQUEST:i64=250;const RESPONSE:i64=251;
const FAMILY:i64=260;const MODEL:i64=261;const ADOPT:i64=262;
const TASK:i64=264;const OUT_VALID:i64=266;const FEEDBACK:i64=268;const REVIEW_DONE:i64=272;
const S:i64=400;const SPEC_READY:i64=S+7;const SPEC_RESULT:i64=S+8;const SPEC_VALID:i64=S+9;
const SPEC_TASK:i64=410;const CHAIN_DONE:i64=411;
const BEGIN:i64=2000;const RULE:i64=140;const OUTPUT:i64=3000;
const BUDGET:u64=5_000_000;
const REVIEW:[[i64;3];3]=[[6,-2,6],[-4,7,-4],[5,2,5]];
const HELD:[[i64;3];3]=[[11,-8,11],[7,-3,2],[-8,9,-8]];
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
fn equal(c:&mut Vec<Op>,key:i64,value:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,v)
}
pub(crate) struct Graph{pub(crate) code:Vec<Op>,pub(crate) entry:usize,pub(crate) spec_entry:usize,pub(crate) edges:[usize;3],pub(crate) bases:[usize;3]}
#[path="c39_multislot/static_quotient.rs"]
mod static_quotient;
pub(crate) fn graph()->Graph{graph_with_quotient(false)}
pub(crate) fn graph_with_quotient(compact:bool)->Graph{graph_with_shared(compact,false)}
pub(crate) fn graph_with_shared(compact:bool,shared:bool)->Graph{graph_with_scope(compact,shared,false)}
pub(crate) fn graph_with_scope(compact:bool,shared:bool,tier:bool)->Graph{
    let (c,entry,_,_)=review::graph_with_scope(false,shared,tier);
    let (mut c,entry)=if compact{static_quotient::quotient(c,entry)}else{(c,entry)};
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let halt=emit(&mut c,Op::Halt);
    let done=constant(&mut c,CHAIN_DONE,1,halt);
    let again=emit(&mut c,Op::Halt);
    let next=equal(&mut c,SPEC_TASK,3,done,again);
    let success=equal(&mut c,SPEC_VALID,1,next,halt);
    let first=emit(&mut c,Op::Halt);
    let family=equal(&mut c,FAMILY,2,first,halt);
    let adopted=equal(&mut c,ADOPT,1,family,halt);
    let gate=equal(&mut c,REVIEW_DONE,1,adopted,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:gate};
    let mut entry=entry;
    for (k,v) in [(CHAIN_DONE,0),(SPEC_TASK,0),(SPEC_READY,0),(SPEC_VALID,0)]{
        entry=constant(&mut c,k,v,entry);
    }
    let mut spec=specialization::append(c,S,success,halt);
    let c=&mut spec.code;
    let request=constant(c,SPEC_TASK,1,spec.entry);
    let copy=write(c,S,0,request);let model=read(c,MODEL,0,copy);
    c[first]=Op::Const{dst:3,value:0,next:model};
    let guard=spec.edges[0];
    let w=write(c,SPEC_TASK,0,guard);
    let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let one=emit(c,Op::Const{dst:1,value:1,next:a});
    let inc=read(c,SPEC_TASK,0,one);
    let reset=constant(c,SPEC_VALID,0,inc);
    c[again]=Op::Const{dst:3,value:0,next:reset};
    Graph{code:spec.code,entry,spec_entry:spec.entry,edges:spec.edges,bases:spec.bases}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Reply{Old,New,Outsider}
fn truth(r:Reply,[a,x,y]:[i64;3])->i64{match r{
    Reply::Old=>a,Reply::New=>if a==y{x}else{a},Reply::Outsider=>100}}
#[derive(Default)]
struct Run{
    steps:u64,cells:usize,units:usize,diag:Vec<i64>,probes:Vec<[i64;5]>,
    feedback:Vec<i64>,review_tasks:usize,review:Option<u64>,model:Option<i64>,
    tasks:usize,outputs:Vec<i64>,edits:usize,suppressed:usize,
    ready:Option<u64>,done:Option<u64>,first_task:Option<u64>,
    family:i64,adopt:i64,
}
fn run(g:&Graph,history:&[[i64;4]],initial:Reply,later:Reply,disabled:bool,budget:u64)->Run{
    let mut w=World::with_strict_capacity(288,2000,2288).with_native_executable_edit_trace();
    if disabled{w=w.with_native_patchnext_disabled();}
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value:v}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,
            value:i64::from(table[row*8..row*8+6].contains(&(d as i64)))}).unwrap();
    }}
    let mut r=Run::default();let mut expected=g.code.clone();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert_eq!(ev.origin,Origin::Internal(1));
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        match &ev.kind{
            EventKind::ExecutableEdgePatched{node,before,after}=>{
                assert!(!disabled&&r.review.is_some());assert!(r.edits<3);
                assert_eq!(r.tasks,1);assert_eq!(*node,g.edges[r.edits]);
                assert!(matches!(&expected[*node],Op::Const{next,..} if *next==*before));
                let id=r.model.unwrap();let d=[id/81,(id%81)/9,id%9][r.edits] as usize;
                assert_eq!(*after,g.bases[r.edits]+d);
                expected[*node]=Op::Const{dst:3,value:0,next:*after};r.edits+=1;
            },
            EventKind::NativeCodeEditSuppressed{..}=>{assert!(disabled&&r.review.is_some());r.suppressed+=1;},
            EventKind::CellWritten{key,value}=>{
                assert_ne!(*key,RESPONSE);assert_ne!(*key,FEEDBACK);
                match (*key,*value){
                    (REQUEST,n) if n>0=>{
                        assert_eq!(n,r.diag.len() as i64+1);
                        let base=OUTPUT+5*(n-1);
                        let row:[i64;5]=std::array::from_fn(|i|w.cell(base+i as i64).unwrap());
                        let v=truth(initial,[row[0],row[1],row[2]]);
                        w.intervene(Intervention::SetCell{key:RESPONSE,value:v}).unwrap();
                        r.diag.push(v);r.probes.push(row);
                    },
                    (TASK,n) if n>0=>{
                        assert_eq!(n,r.review_tasks as i64+1);
                        let v=REVIEW[r.review_tasks];
                        for (k,value) in [(222,v[0]),(223,v[1]),(224,v[2])]{
                            w.intervene(Intervention::SetCell{key:k,value}).unwrap();
                        }
                        r.review_tasks+=1;
                    },
                    (OUT_VALID,1)=>{
                        assert_eq!(r.review_tasks,r.feedback.len()+1);
                        let v=truth(later,REVIEW[r.feedback.len()]);
                        w.intervene(Intervention::SetCell{key:FEEDBACK,value:v}).unwrap();r.feedback.push(v);
                    },
                    (REVIEW_DONE,1)=>{
                        assert_eq!(r.feedback.len(),3);assert!(r.review.replace(r.steps).is_none());
                        r.family=w.cell(FAMILY).unwrap();r.adopt=w.cell(ADOPT).unwrap();
                    },
                    (S,v)=>{
                        assert!(r.review.is_some());assert_eq!((r.adopt,r.family),(1,2));
                        assert_eq!(w.cell(MODEL),Some(v));assert!(r.model.replace(v).is_none());
                    },
                    (SPEC_TASK,n) if n>0=>{
                        assert!(r.model.is_some());assert_eq!(n,r.tasks as i64+1);
                        assert_eq!(r.outputs.len(),r.tasks);assert_eq!(w.cell(SPEC_VALID),Some(0));
                        let v=HELD[r.tasks];
                        assert!(!history.iter().any(|h|h[..3]==v));assert!(!REVIEW.contains(&v));
                        assert!(!r.probes.iter().any(|h|h[..3]==v));
                        for (k,value) in [(S+1,v[0]),(S+2,v[1]),(S+3,v[2])]{
                            w.intervene(Intervention::SetCell{key:k,value}).unwrap();
                        }
                        if n==1{r.first_task=Some(r.steps);}else{assert_eq!(r.edits,3);}
                        r.tasks+=1;
                    },
                    (SPEC_READY,1)=>{
                        assert_eq!(r.edits,3);assert!(r.ready.replace(r.steps).is_none());
                    },
                    (SPEC_VALID,1)=>{
                        assert!(r.ready.is_some());assert_eq!(r.tasks,r.outputs.len()+1);
                        let v=w.cell(SPEC_RESULT).unwrap();assert_eq!(v,truth(Reply::New,HELD[r.outputs.len()]));
                        r.outputs.push(v);
                    },
                    (CHAIN_DONE,1)=>{assert_eq!(r.outputs.len(),3);assert!(r.done.replace(r.steps).is_none());},
                    _=>{},
                }
            },
            EventKind::CellRead{key,..} if r.ready.is_some()=>{
                assert!(![S,S+4,S+5,S+6].contains(key),"compiled execution read descriptor or decoder scratch");
            },
            _=>{},
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.process(1).unwrap().code.nodes,expected);
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(v));
    }}
    for (i,row) in r.probes.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(OUTPUT+(5*i+j) as i64),Some(v));
    }}
    for (i,&v) in r.diag.iter().enumerate(){assert_eq!(w.cell(256+i as i64),Some(v));}
    for (i,&v) in r.feedback.iter().enumerate(){
        let input=REVIEW[i];let row=[input[0],input[1],input[2],truth(Reply::Old,input),truth(Reply::New,input),v];
        for (j,&value) in row.iter().enumerate(){assert_eq!(w.cell(3100+(6*i+j) as i64),Some(value));}
    }
    assert_eq!(w.cell(CHAIN_DONE).unwrap_or(0),i64::from(r.done.is_some()));
    r
}
#[test]
fn u26c_endogenous_executable_specialization(){
    let g=graph();assert!(g.code.len()<=2000);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for (initial,later) in [(Reply::New,Reply::New),(Reply::Old,Reply::New),(Reply::Old,Reply::Old),
        (Reply::New,Reply::Old),(Reply::New,Reply::Outsider),(Reply::Outsider,Reply::New)]{
        let r=run(&g,&history,initial,later,false,BUDGET);
        let eligible=initial!=Reply::Outsider&&later==Reply::New;
        assert_eq!(r.done.is_some(),eligible);
        assert_eq!(r.tasks,if eligible{3}else{0});assert_eq!(r.edits,if eligible{3}else{0});
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U26C CASE initial={initial:?} later={later:?} eligible={eligible} edits={} outputs={:?} steps={}",r.edits,r.outputs,r.steps);
        if eligible{
            assert_eq!(r.model,Some(90));assert_eq!(r.outputs,HELD.map(|v|truth(Reply::New,v)));
            let cut=run(&g,&history,initial,later,true,BUDGET);
            assert_eq!(cut.review,r.review);assert_eq!(cut.first_task,r.first_task);
            assert_eq!(cut.diag,r.diag);assert_eq!(cut.feedback,r.feedback);assert_eq!(cut.model,r.model);
            assert_eq!(cut.suppressed,1);assert_eq!(cut.edits,0);assert!(cut.ready.is_none()&&cut.done.is_none()&&cut.outputs.is_empty());
            println!("U26C SUPPRESS initial={initial:?} steps={} edits=0 outputs=0",cut.steps);cases+=1;
            if initial==Reply::New{
                for (label,budget) in [("ready",r.ready.unwrap()-1),("final",r.done.unwrap()-1)]{
                    let cut=run(&g,&history,initial,later,false,budget);
                    assert_eq!(cut.steps,budget);assert!(cut.done.is_none());assert_eq!(cut.edits,3);
                    assert_eq!(cut.outputs.len(),if label=="ready"{0}else{3});
                    println!("U26C CUT name={label} budget={budget} outputs={} done=0",cut.outputs.len());cases+=1;
                }
            }
        }
    }
    println!("U26C NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",g.code.len());
}
