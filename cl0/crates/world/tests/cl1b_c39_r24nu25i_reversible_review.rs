//! U25i: paid post-adoption review, with reversible data-model selection.
//! Feedback is supplied only after a real native held-out result event.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25h_provisional_adoption.rs"]
mod adoption;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
}
const OLD:i64=220;const NEW:i64=221;const A:i64=222;const X:i64=223;const Y:i64=224;
const OPRED:i64=231;const NPRED:i64=232;
const REQUEST:i64=250;const RESPONSE:i64=251;const DIAG_DONE:i64=255;
const FAMILY:i64=260;const MODEL:i64=261;const ADOPT:i64=262;
const TASK:i64=264;const RESULT:i64=265;const OUT_VALID:i64=266;const COMPLETE:i64=267;
const FEEDBACK:i64=268;const OLD_LOSS:i64=269;const NEW_LOSS:i64=270;
const REVIEW_COUNT:i64=271;const REVIEW_DONE:i64=272;
const REVIEW_LOG:i64=3100;const OUTPUT:i64=3000;const BEGIN:i64=2000;const RULE:i64=140;
const BUDGET:u64=5_000_000;
const HELD:[[i64;3];3]=[[6,-2,6],[-4,7,-4],[5,2,5]];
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
fn copy(c:&mut Vec<Op>,src:i64,dst:i64,next:usize)->usize{
    let w=write(c,dst,0,next);read(c,src,0,w)
}
fn equal(c:&mut Vec<Op>,key:i64,value:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,v)
}
fn less(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value:limit,next:d});read(c,key,0,v)
}
fn inc(c:&mut Vec<Op>,key:i64,next:usize)->usize{
    let w=write(c,key,0,next);let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let v=emit(c,Op::Const{dst:1,value:1,next:a});read(c,key,0,v)
}
fn mismatch(c:&mut Vec<Op>,label:i64,pred:i64,loss:i64,next:usize)->usize{
    let yes=inc(c,loss,next);
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:next});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let rhs=read(c,pred,1,d);read(c,label,0,rhs)
}
pub(crate) fn graph()->(Vec<Op>,usize){let (c,e,_,_)=graph_with_modes(false);(c,e)}
pub(crate) fn graph_with_modes(modes:bool)->(Vec<Op>,usize,usize,usize){graph_with_shared(modes,false)}
pub(crate) fn graph_with_shared(modes:bool,shared:bool)->(Vec<Op>,usize,usize,usize){graph_with_scope(modes,shared,false)}
pub(crate) fn graph_with_scope(modes:bool,shared:bool,tier:bool)->(Vec<Op>,usize,usize,usize){
    let (mut c,entry,pe,pr)=adoption::graph_with_scope(modes,shared,tier);
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    // Locate the actual native positive output commit, not initialization.
    let commits=c.iter().filter_map(|op|{
        if let Op::Const{dst:0,value:1,next:a}=op{
            if let Op::Const{dst:3,value:OUT_VALID,next:w}=&c[*a]{
                if matches!(&c[*w],Op::Write{address:3,value:0,..}){return Some(*w);}
            }
        }
        None
    }).collect::<Vec<_>>();
    assert_eq!(commits.len(),1);
    let w=commits[0];
    let resume=match &c[w]{Op::Write{next,..}=>*next,_=>unreachable!()};
    let halt=emit(&mut c,Op::Halt);
    let mut monitor=halt;
    for i in (0..3_i64).rev(){
        let base=REVIEW_LOG+6*i;
        let count=inc(&mut c,REVIEW_COUNT,resume);
        let n=mismatch(&mut c,base+5,base+4,NEW_LOSS,count);
        let o=mismatch(&mut c,base+5,base+3,OLD_LOSS,n);
        let mut save=o;
        for (j,k) in [A,X,Y,OPRED,NPRED,FEEDBACK].into_iter().enumerate().rev(){
            save=copy(&mut c,k,base+j as i64,save);
        }
        monitor=equal(&mut c,TASK,i+1,save,monitor);
    }
    c[w]=Op::Write{address:3,value:0,next:monitor};
    // A partial switch never has a valid adoption. Unknown invalidates
    // adoption but retains old descriptor and all historical records.
    let done=constant(&mut c,REVIEW_DONE,1,halt);
    let unknown=if tier{let request=constant(&mut c,201,1,done);equal(&mut c,114,1,request,done)}else{done};
    let revoke=constant(&mut c,ADOPT,0,unknown);
    let recommit=constant(&mut c,ADOPT,1,done);
    let old=copy(&mut c,OLD,MODEL,recommit);
    let old=constant(&mut c,FAMILY,1,old);
    let old=constant(&mut c,ADOPT,0,old);
    let old=equal(&mut c,FAMILY,1,done,old);
    let new=copy(&mut c,NEW,MODEL,recommit);
    let new=constant(&mut c,FAMILY,2,new);
    let new=constant(&mut c,ADOPT,0,new);
    let new=equal(&mut c,FAMILY,2,done,new);
    let old_ok=less(&mut c,NEW_LOSS,2,revoke,old);
    let old_bad=less(&mut c,NEW_LOSS,2,new,revoke);
    let classify=less(&mut c,OLD_LOSS,2,old_ok,old_bad);
    let clear=constant(&mut c,OUT_VALID,0,classify);
    let count=equal(&mut c,REVIEW_COUNT,3,clear,halt);
    let adopted=equal(&mut c,ADOPT,1,count,halt);
    let complete=equal(&mut c,COMPLETE,1,adopted,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:complete};
    let mut entry=entry;
    for (k,v) in [(OLD_LOSS,0),(NEW_LOSS,0),(REVIEW_COUNT,0),(REVIEW_DONE,0)]{
        entry=constant(&mut c,k,v,entry);
    }
    (c,entry,pe,pr)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Reply{Old,New,Outsider}
fn truth(reply:Reply,[a,x,y]:[i64;3])->i64{
    match reply{Reply::Old=>a,Reply::New=>if a==y{x}else{a},Reply::Outsider=>100}
}
fn response(reply:Reply,v:[i64;3],flip:bool)->i64{
    truth(if flip{match reply{Reply::Old=>Reply::New,Reply::New=>Reply::Old,Reply::Outsider=>Reply::Outsider}}else{reply},v)
}
#[derive(Default)]
struct Run{
    steps:u64,cells:usize,units:usize,diag:Vec<i64>,probes:Vec<[i64;5]>,
    tasks:usize,outputs:Vec<i64>,feedback:Vec<i64>,logs:Vec<[i64;6]>,
    commits:Vec<(u64,i64,i64)>,revoke:Option<u64>,review:Option<u64>,
    final_adopt:i64,family:i64,model:i64,loss:[i64;2],
    post_request:Option<u64>,post_commit:Option<u64>,post_result:Option<i64>,post_reads:[usize;2],post_writes:[usize;2],
    shallow:bool,scope:bool,full:bool,escalate:Option<u64>,
}
fn run(code:&[Op],entry:usize,history:&[[i64;4]],initial:Reply,later:Reply,error:Option<usize>,budget:u64)->Run{
    run_variant(code,entry,history,initial,later,error,budget,false)
}
fn run_variant(code:&[Op],entry:usize,history:&[[i64;4]],initial:Reply,later:Reply,error:Option<usize>,budget:u64,post:bool)->Run{
    run_scoped(code,entry,history,initial,later,error,budget,post,false)
}
fn run_scoped(code:&[Op],entry:usize,history:&[[i64;4]],initial:Reply,later:Reply,error:Option<usize>,budget:u64,post:bool,tier:bool)->Run{
    let mut w=World::with_strict_capacity(272,1800,2072);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value:v}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,
            value:i64::from(table[row*8..row*8+6].contains(&(d as i64)))}).unwrap();
    }}
    let mut r=Run::default();
    let mut feedback_reads=0;
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if let EventKind::CellRead{key,value}=&ev.kind{
            if r.post_request.is_some()&&r.post_commit.is_none(){
                if *key==OLD{r.post_reads[0]+=1;}
                if *key==NEW{r.post_reads[1]+=1;}
            }
            if *key==FEEDBACK{
                assert_eq!(r.feedback.len(),feedback_reads+1);
                assert_eq!(*value,r.feedback[feedback_reads]);feedback_reads+=1;
            }
        }
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert_ne!(*key,FEEDBACK);assert_ne!(*key,RESPONSE);
            if (REVIEW_LOG..REVIEW_LOG+18).contains(key){
                assert_eq!(r.outputs.len(),r.logs.len()+1);
                assert!((REVIEW_LOG+6*r.logs.len() as i64..REVIEW_LOG+6*r.logs.len() as i64+6).contains(key));
            }
            if r.post_request.is_some()&&r.post_commit.is_none(){
                if *key==OPRED{r.post_writes[0]+=1;}
                if *key==NPRED{r.post_writes[1]+=1;}
            }
            if tier&&r.scope{
                assert_eq!(w.cell(114),Some(i64::from(r.shallow)));
                assert_eq!(w.cell(112),Some(i64::from(r.full)));
                assert_eq!(w.cell(199),Some(i64::from(r.full)));
                assert_eq!(w.cell(200),Some(1));
                if r.shallow{assert_eq!(w.cell(113),Some(1));}
            }
            match (*key,*value){
                (114,1) if tier=>{assert_eq!(w.cell(113),Some(1));assert_eq!(w.cell(112),Some(0));assert!(!r.shallow);r.shallow=true;},
                (199,1) if tier=>{assert_eq!(w.cell(112),Some(1));assert!(!r.shallow);r.full=true;},
                (200,1) if tier=>{assert_ne!(r.shallow,r.full);assert_eq!(w.cell(197),Some(1));assert!(!r.scope);r.scope=true;},
                (201,1) if tier=>{
                    assert!(r.scope&&r.shallow&&!r.full);assert_eq!(w.cell(ADOPT),Some(0));
                    assert_eq!(r.diag.len(),3);assert!(r.commits.is_empty()||r.revoke.is_some());
                    assert!(r.escalate.replace(r.steps).is_none());
                },
                (POST_REQ,1)=>{
                    assert!(post&&r.review.is_some());assert_eq!(w.cell(ADOPT),Some(1));
                    if tier{assert!(r.scope&&r.escalate.is_none());}
                    assert_eq!(w.cell(239),w.cell(FAMILY));assert_eq!(w.cell(POST_VALID),Some(0));
                    assert_eq!(w.cell(233),Some(0));assert!(!history.iter().any(|h|h[..3]==POST_INPUT));
                    for (key,value) in [(A,POST_INPUT[0]),(X,POST_INPUT[1]),(Y,POST_INPUT[2])]{w.intervene(Intervention::SetCell{key,value}).unwrap();}
                    assert!(r.post_request.replace(r.steps).is_none());
                },
                (POST_VALID,1)=>{
                    assert!(r.post_request.is_some());assert_eq!(w.cell(233),Some(1));
                    let family=w.cell(FAMILY).unwrap();let v=w.cell(POST_RESULT).unwrap();
                    assert_eq!(v,truth(if family==1{Reply::Old}else{Reply::New},POST_INPUT));
                    let active=(family-1) as usize;assert!(r.post_reads[active]>0);assert_eq!(r.post_reads[1-active],0);
                    assert_eq!(r.post_writes[active],1);assert_eq!(r.post_writes[1-active],0);
                    r.post_result=Some(v);assert!(r.post_commit.replace(r.steps).is_none());
                },
                (REQUEST,n) if n>0=>{
                    assert_eq!(n,r.diag.len() as i64+1);
                    if tier{assert!(r.scope&&r.escalate.is_none());}
                    let base=OUTPUT+5*(n-1);
                    let row:[i64;5]=std::array::from_fn(|i|w.cell(base+i as i64).unwrap());
                    let v=truth(initial,[row[0],row[1],row[2]]);
                    w.intervene(Intervention::SetCell{key:RESPONSE,value:v}).unwrap();
                    r.diag.push(v);r.probes.push(row);
                },
                (ADOPT,0) if !r.commits.is_empty()=>{
                    assert_eq!(r.logs.len(),3);assert_eq!(w.cell(OUT_VALID),Some(0));
                    assert!(r.revoke.replace(r.steps).is_none());
                },
                (ADOPT,1)=>{
                    assert_eq!(w.cell(DIAG_DONE),Some(1));
                    if tier{assert!(r.scope&&r.escalate.is_none());}
                    if !r.commits.is_empty(){assert!(r.revoke.is_some());}
                    let f=w.cell(FAMILY).unwrap();let m=w.cell(MODEL).unwrap();
                    assert_eq!(w.cell(if f==1{OLD}else{NEW}),Some(m));
                    r.commits.push((r.steps,f,m));
                },
                (FAMILY,_)|(MODEL,_) if !r.commits.is_empty()=>{
                    assert_eq!(w.cell(ADOPT),Some(0));assert!(r.revoke.is_some());
                },
                (TASK,n) if n>0=>{
                    assert_eq!(r.commits.len(),1);assert_eq!(r.tasks,r.logs.len());
                    assert_eq!(n,r.tasks as i64+1);assert_eq!(w.cell(OUT_VALID),Some(0));
                    let v=HELD[r.tasks];
                    assert!(!history.iter().any(|h|h[..3]==v));assert!(!r.probes.iter().any(|h|h[..3]==v));
                    for (k,value) in [(A,v[0]),(X,v[1]),(Y,v[2])]{
                        w.intervene(Intervention::SetCell{key:k,value}).unwrap();
                    }
                    r.tasks+=1;
                },
                (OUT_VALID,1)=>{
                    assert_eq!(r.tasks,r.outputs.len()+1);assert_eq!(r.commits.len(),1);
                    let v=HELD[r.outputs.len()];
                    let f=r.commits[0].1;
                    let p=w.cell(RESULT).unwrap();
                    assert_eq!(p,truth(if f==1{Reply::Old}else{Reply::New},v));
                    assert_eq!(w.cell(OPRED),Some(truth(Reply::Old,v)));
                    assert_eq!(w.cell(NPRED),Some(truth(Reply::New,v)));
                    let feedback=response(later,v,error==Some(r.outputs.len()));
                    let inv=w.total_compute_inventory();
                    w.intervene(Intervention::SetCell{key:FEEDBACK,value:feedback}).unwrap();
                    assert_eq!(w.total_compute_inventory(),inv);
                    r.outputs.push(p);r.feedback.push(feedback);
                },
                (REVIEW_COUNT,n) if n>0=>{
                    assert_eq!(n,r.logs.len() as i64+1);assert_eq!(feedback_reads,r.logs.len()+1);
                    let base=REVIEW_LOG+6*(n-1);
                    let row:[i64;6]=std::array::from_fn(|i|w.cell(base+i as i64).unwrap());
                    let v=HELD[r.logs.len()];
                    assert_eq!(row,[v[0],v[1],v[2],truth(Reply::Old,v),truth(Reply::New,v),r.feedback[r.logs.len()]]);
                    r.logs.push(row);
                },
                (REVIEW_DONE,1)=>{
                    assert_eq!(r.logs.len(),3);assert!(r.review.replace(r.steps).is_none());
                    assert_eq!(w.cell(OUT_VALID),Some(0));
                },
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(v));
    }}
    for (i,row) in r.probes.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(OUTPUT+(5*i+j) as i64),Some(v));
    }}
    for (i,&v) in r.diag.iter().enumerate(){assert_eq!(w.cell(256+i as i64),Some(v));}
    for (i,row) in r.logs.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(REVIEW_LOG+(6*i+j) as i64),Some(v));
    }}
    if tier{
        assert_eq!(w.cell(201).unwrap_or(0),i64::from(r.escalate.is_some()));
        assert_eq!(w.cell(114).unwrap_or(0),i64::from(r.shallow));
        assert_eq!(w.cell(199).unwrap_or(0),i64::from(r.full));
        assert_eq!(w.cell(200).unwrap_or(0),i64::from(r.scope));
        if r.escalate.is_some(){assert_eq!(w.cell(ADOPT),Some(0));assert!(r.post_request.is_none());}
    }
    r.final_adopt=w.cell(ADOPT).unwrap_or(0);r.family=w.cell(FAMILY).unwrap_or(0);r.model=w.cell(MODEL).unwrap_or(-1);
    r.loss=[w.cell(OLD_LOSS).unwrap_or(0),w.cell(NEW_LOSS).unwrap_or(0)];
    assert_eq!(w.cell(REVIEW_DONE).unwrap_or(0),i64::from(r.review.is_some()));
    if r.review.is_some(){
        assert_eq!(r.loss,[r.logs.iter().filter(|v|v[3]!=v[5]).count() as i64,r.logs.iter().filter(|v|v[4]!=v[5]).count() as i64]);
        let expected=match (r.loss[0]<=1,r.loss[1]<=1){(true,false)=>1,(false,true)=>2,_=>0};
        assert_eq!(r.final_adopt,i64::from(expected!=0));
        if expected!=0{assert_eq!(r.family,expected);assert_eq!(r.model,if expected==1{1}else{90});}
        if !post{assert_eq!(r.steps,r.review.unwrap()+1);}
    }
    r
}
#[test]
fn u25i_native_reversible_review(){
    let (code,entry)=graph();assert!(code.len()<=1800);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for initial in [Reply::Old,Reply::New]{for later in [Reply::Old,Reply::New]{
        for error in [None,Some(0),Some(1),Some(2)]{
            let r=run(&code,entry,&history,initial,later,error,BUDGET);
            let switched=initial!=later;
            assert!(r.review.is_some());assert_eq!(r.final_adopt,1);
            assert_eq!(r.revoke.is_some(),switched);assert_eq!(r.commits.len(),if switched{2}else{1});
            assert_eq!(r.family,if later==Reply::Old{1}else{2});
            peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
            println!("U25I CASE initial={initial:?} later={later:?} error={error:?} loss={:?} switched={switched} family={} steps={}",r.loss,r.family,r.steps);
            if initial==Reply::New&&later==Reply::Old&&error.is_none(){
                for (name,budget,valid) in [("revoke",r.revoke.unwrap()-1,1),("recommit",r.commits[1].0-1,0),("review",r.review.unwrap()-1,1)]{
                    let cut=run(&code,entry,&history,initial,later,error,budget);
                    assert_eq!(cut.steps,budget);assert!(cut.review.is_none());assert_eq!(cut.final_adopt,valid);
                    println!("U25I CUT name={name} budget={budget} adopt={valid} review=0");cases+=1;
                }
            }
        }
    }}
    let r=run(&code,entry,&history,Reply::New,Reply::Outsider,None,BUDGET);
    assert!(r.review.is_some()&&r.revoke.is_some());assert_eq!(r.final_adopt,0);assert_eq!(r.loss,[3,3]);cases+=1;
    println!("U25I UNKNOWN loss={:?} adopt=0",r.loss);
    let no=run(&code,entry,&history,Reply::Outsider,Reply::Old,None,BUDGET);
    assert!(no.review.is_none()&&no.commits.is_empty()&&no.logs.is_empty());cases+=1;
    println!("U25I NO_ADOPTION review=0");
    for r in [&r,&no]{peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);}
    println!("U25I NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}

const POST_REQ:i64=273;const POST_RESULT:i64=274;const POST_VALID:i64=275;
const POST_INPUT:[i64;3]=[12,-5,12];
fn post_graph()->(Vec<Op>,usize){post_graph_shared(false)}
fn post_graph_shared(shared:bool)->(Vec<Op>,usize){post_graph_scope(shared,false)}
fn post_graph_scope(shared:bool,tier:bool)->(Vec<Op>,usize){
    let (mut c,mut entry,pe,pr)=graph_with_scope(true,shared,tier);
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let halt=emit(&mut c,Op::Halt);
    let commit=constant(&mut c,POST_VALID,1,halt);
    let left=copy(&mut c,OPRED,POST_RESULT,commit);
    let right=copy(&mut c,NPRED,POST_RESULT,commit);
    let choose=equal(&mut c,FAMILY,2,right,halt);
    let choose=equal(&mut c,FAMILY,1,left,choose);
    let valid=equal(&mut c,233,1,choose,halt);
    let original=c[pr].clone();let original=emit(&mut c,original);
    let route=equal(&mut c,POST_REQ,1,valid,original);
    c[pr]=Op::Const{dst:3,value:0,next:route};
    let request=constant(&mut c,POST_REQ,1,pe);
    let clear=constant(&mut c,233,0,request);
    let old=copy(&mut c,MODEL,OLD,clear);
    let new=copy(&mut c,MODEL,NEW,clear);
    let choose=equal(&mut c,FAMILY,2,new,halt);
    let choose=equal(&mut c,FAMILY,1,old,choose);
    let mode=copy(&mut c,FAMILY,239,choose);
    let adopt=equal(&mut c,ADOPT,1,mode,halt);
    let review=equal(&mut c,REVIEW_DONE,1,adopt,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:review};
    for (key,value) in [(POST_REQ,0),(POST_VALID,0)]{entry=constant(&mut c,key,value,entry);}
    assert!(c.len()<=1800);(c,entry)
}
#[test]
fn u28c_endogenous_post_review_prediction(){
    let (base,be)=graph();let (code,entry)=post_graph();
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;
    for (initial,later) in [(Reply::Old,Reply::Old),(Reply::Old,Reply::New),(Reply::New,Reply::Old),
        (Reply::New,Reply::New),(Reply::New,Reply::Outsider),(Reply::Outsider,Reply::Old)]{
        let a=run(&base,be,&history,initial,later,None,BUDGET);
        let r=run_variant(&code,entry,&history,initial,later,None,BUDGET,true);
        assert_eq!(a.diag,r.diag);assert_eq!(a.probes,r.probes);assert_eq!(a.outputs,r.outputs);assert_eq!(a.logs,r.logs);
        assert_eq!((a.final_adopt,a.family,a.model,a.loss),(r.final_adopt,r.family,r.model,r.loss));
        assert_eq!(r.post_commit.is_some(),r.final_adopt==1);
        assert_eq!(r.post_request.is_some(),r.final_adopt==1);
        peak=peak.max(r.steps);cases+=1;
        println!("U28C CASE initial={initial:?} later={later:?} family={} adopt={} result={:?} reads={:?} writes={:?} steps={}",r.family,r.final_adopt,r.post_result,r.post_reads,r.post_writes,r.steps);
        if let Some(commit)=r.post_commit{
            let cut=run_variant(&code,entry,&history,initial,later,None,commit-1,true);
            assert_eq!(cut.steps,commit-1);assert!(cut.post_request.is_some());assert!(cut.post_commit.is_none());cases+=1;
        }
    }
    println!("U28C NATIVE cases={cases} baseline={} shared_and_caller={} peak_paid_steps={peak}",base.len(),code.len());
}

fn matched_review(a:&Run,b:&Run){
    assert_eq!(a.diag,b.diag);assert_eq!(a.probes,b.probes);
    assert_eq!(a.outputs,b.outputs);assert_eq!(a.feedback,b.feedback);assert_eq!(a.logs,b.logs);
    assert_eq!(a.tasks,b.tasks);assert_eq!(a.review.is_some(),b.review.is_some());
    assert_eq!(a.revoke.is_some(),b.revoke.is_some());
    assert_eq!(a.commits.iter().map(|&(_,f,m)|(f,m)).collect::<Vec<_>>(),
        b.commits.iter().map(|&(_,f,m)|(f,m)).collect::<Vec<_>>());
    assert_eq!((a.final_adopt,a.family,a.model,a.loss),(b.final_adopt,b.family,b.model,b.loss));
    assert_eq!(a.post_request.is_some(),b.post_request.is_some());
    assert_eq!(a.post_commit.is_some(),b.post_commit.is_some());
    assert_eq!(a.post_result,b.post_result);assert_eq!(a.post_reads,b.post_reads);assert_eq!(a.post_writes,b.post_writes);
}
#[test]
fn u28f_shared_reviewed_prediction(){
    let (base,be)=post_graph();let (code,entry)=post_graph_shared(true);
    assert_eq!(base.len(),1772);assert!(code.len()<base.len());
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    let mut compare=|initial,later,error|{
        let a=run_variant(&base,be,&history,initial,later,error,BUDGET,true);
        let r=run_variant(&code,entry,&history,initial,later,error,BUDGET,true);
        matched_review(&a,&r);assert!(r.units<a.units);
        assert_eq!(r.post_commit.is_some(),r.final_adopt==1);
        assert_eq!(r.post_request.is_some(),r.final_adopt==1);
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U28F CASE initial={initial:?} later={later:?} error={error:?} family={} adopt={} result={:?} base_steps={} shared_steps={} base_units={} shared_units={}",
            r.family,r.final_adopt,r.post_result,a.steps,r.steps,a.units,r.units);
        if error.is_none(){
            if let (Some(ca),Some(cb))=(a.post_commit,r.post_commit){
                let x=run_variant(&base,be,&history,initial,later,error,ca-1,true);
                let y=run_variant(&code,entry,&history,initial,later,error,cb-1,true);
                assert_eq!(x.steps,ca-1);assert_eq!(y.steps,cb-1);
                assert!(x.post_request.is_some()&&y.post_request.is_some());
                assert!(x.post_commit.is_none()&&y.post_commit.is_none());
                matched_review(&x,&y);cases+=1;
            }
        }
    };
    for initial in [Reply::Old,Reply::New]{for later in [Reply::Old,Reply::New]{
        for error in [None,Some(0),Some(1),Some(2)]{compare(initial,later,error);}
    }}
    compare(Reply::New,Reply::Outsider,None);compare(Reply::Outsider,Reply::Old,None);
    assert_eq!(cases,22);
    println!("U28F NATIVE cases={cases} baseline_nodes={} shared_nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",base.len(),code.len());
}

#[test]
fn u30c_scoped_review_and_escalation(){
    let (base,be)=post_graph_shared(true);let (code,entry)=post_graph_scope(true,true);
    assert!(code.len()<=1800);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    let mut compare=|initial,later,error|{
        let a=run_variant(&base,be,&history,initial,later,error,BUDGET,true);
        let r=run_scoped(&code,entry,&history,initial,later,error,BUDGET,true,true);
        matched_review(&a,&r);
        assert!(r.shallow&&r.scope&&!r.full);
        let unknown=initial==Reply::Outsider||later==Reply::Outsider;
        assert_eq!(r.escalate.is_some(),unknown);
        assert_eq!(r.post_commit.is_some(),!unknown);
        assert!(r.steps<a.steps);
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U30C CASE initial={initial:?} later={later:?} error={error:?} adopt={} family={} result={:?} escalation={} full=false baseline_steps={} scoped_steps={} units={}",
            r.final_adopt,r.family,r.post_result,unknown,a.steps,r.steps,r.units);
        if error.is_none(){
            if let (Some(ca),Some(cb))=(a.post_commit,r.post_commit){
                let x=run_variant(&base,be,&history,initial,later,error,ca-1,true);
                let y=run_scoped(&code,entry,&history,initial,later,error,cb-1,true,true);
                matched_review(&x,&y);assert_eq!(y.steps,cb-1);
                assert!(y.shallow&&y.scope&&!y.full&&y.escalate.is_none());
                assert!(y.post_request.is_some()&&y.post_commit.is_none());cases+=1;
            }
            if let Some(t)=r.escalate{
                let cut=run_scoped(&code,entry,&history,initial,later,error,t-1,true,true);
                assert_eq!(cut.steps,t-1);assert!(cut.escalate.is_none()&&cut.post_request.is_none());
                assert_eq!(cut.final_adopt,0);assert!(cut.shallow&&cut.scope&&!cut.full);cases+=1;
            }
        }
    };
    for initial in [Reply::Old,Reply::New]{for later in [Reply::Old,Reply::New]{
        for error in [None,Some(0),Some(1),Some(2)]{compare(initial,later,error);}
    }}
    compare(Reply::New,Reply::Outsider,None);compare(Reply::Outsider,Reply::Old,None);
    assert_eq!(cases,24);
    println!("U30C NATIVE cases={cases} baseline_nodes={} scoped_nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",base.len(),code.len());
}
