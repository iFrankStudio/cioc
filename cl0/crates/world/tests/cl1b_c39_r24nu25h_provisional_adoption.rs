//! U25h: provisional native data-model adoption and held-out execution.
//! The accepted predictor is reused, not copied or replaced by host code.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25g_bounded_diagnosis.rs"]
mod diagnosis;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
}
const OLD:i64=220;const NEW:i64=221;const A:i64=222;const X:i64=223;const Y:i64=224;
const OPRED:i64=231;const NPRED:i64=232;const VALID:i64=233;
const REQUEST:i64=250;const RESPONSE:i64=251;const DECISION:i64=254;const DIAG_DONE:i64=255;
const FAMILY:i64=260;const MODEL:i64=261;const ADOPT:i64=262;const PHASE:i64=263;
const TASK:i64=264;const RESULT:i64=265;const OUT_VALID:i64=266;const COMPLETE:i64=267;
const OUTPUT:i64=3000;const BEGIN:i64=2000;const RULE:i64=140;const BUDGET:u64=5_000_000;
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
pub(crate) fn graph()->(Vec<Op>,usize){let (c,e,_,_)=graph_with_modes(false);(c,e)}
pub(crate) fn graph_with_modes(modes:bool)->(Vec<Op>,usize,usize,usize){graph_with_shared(modes,false)}
pub(crate) fn graph_with_shared(modes:bool,shared:bool)->(Vec<Op>,usize,usize,usize){graph_with_scope(modes,shared,false)}
pub(crate) fn graph_with_scope(modes:bool,shared:bool,tier:bool)->(Vec<Op>,usize,usize,usize){
    let (mut c,entry,pe,pr)=diagnosis::graph_with_scope(modes,shared,tier);
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let original=c[pr].clone();
    assert!(matches!(&original,Op::Const{dst:3,value:0,..}));
    let halt=emit(&mut c,Op::Halt);
    let complete=constant(&mut c,COMPLETE,1,halt);
    let task=emit(&mut c,Op::Halt);
    let inc=write(&mut c,TASK,0,task);
    let a=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:inc});
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:a});
    let increment=read(&mut c,TASK,0,one);
    let reset=constant(&mut c,OUT_VALID,0,increment);
    let next=equal(&mut c,TASK,3,complete,reset);
    let valid=constant(&mut c,OUT_VALID,1,next);
    let left=copy(&mut c,OPRED,RESULT,valid);
    let right=copy(&mut c,NPRED,RESULT,valid);
    let chosen=equal(&mut c,FAMILY,2,right,halt);
    let chosen=equal(&mut c,FAMILY,1,left,chosen);
    let pred_valid=equal(&mut c,VALID,1,chosen,halt);
    let original=emit(&mut c,original);
    let route=equal(&mut c,PHASE,1,pred_valid,original);
    c[pr]=Op::Const{dst:3,value:0,next:route};
    let old=copy(&mut c,MODEL,OLD,pe);
    let new=copy(&mut c,MODEL,NEW,pe);
    let choice=equal(&mut c,FAMILY,2,new,halt);
    let choice=equal(&mut c,FAMILY,1,old,choice);
    // TASK write is the request event. OUT_VALID is reset before each
    // result, including before the first held-out input.
    c[task]=Op::Const{dst:3,value:0,next:choice};
    let first=constant(&mut c,TASK,1,task);
    let phase=constant(&mut c,PHASE,1,first);
    let adopt=constant(&mut c,ADOPT,1,phase);
    let old=copy(&mut c,OLD,MODEL,adopt);
    let old=constant(&mut c,FAMILY,1,old);
    let new=copy(&mut c,NEW,MODEL,adopt);
    let new=constant(&mut c,FAMILY,2,new);
    let decision=equal(&mut c,DECISION,2,new,halt);
    let decision=equal(&mut c,DECISION,1,old,decision);
    let gate=equal(&mut c,DIAG_DONE,1,decision,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:gate};
    let mut entry=entry;
    for (k,v) in [(FAMILY,0),(MODEL,-1),(ADOPT,0),(PHASE,0),(TASK,0),(OUT_VALID,0),(COMPLETE,0)]{
        entry=constant(&mut c,k,v,entry);
    }
    (c,entry,pe,pr)
}
#[derive(Clone,Copy)]
enum Reply{Old,New,Outsider}
const HELD:[[i64;3];3]=[[6,-2,6],[-4,7,-4],[5,2,-3]];
fn truth(reply:Reply,[a,x,y]:[i64;3])->i64{
    match reply{Reply::Old=>a,Reply::New=>if a==y{x}else{a},Reply::Outsider=>100}
}
#[derive(Default)]
struct Run{
    steps:u64,cells:usize,units:usize,diag:Option<u64>,adopt:Option<u64>,
    first_valid:Option<u64>,last_valid:Option<u64>,complete:Option<u64>,
    requests:Vec<[i64;5]>,responses:Vec<i64>,tasks:usize,outputs:Vec<i64>,
    family:i64,model:i64,
}
fn run(code:&[Op],entry:usize,history:&[[i64;4]],reply:Reply,error:Option<usize>,budget:u64)->Run{
    let mut w=World::with_strict_capacity(256,1500,1756);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value:v}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        let value=i64::from(table[row*8..row*8+6].contains(&(d as i64)));
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,value}).unwrap();
    }}
    let mut r=Run::default();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert_ne!(*key,RESPONSE);
            match (*key,*value){
                (REQUEST,n) if n>0=>{
                    assert!(r.adopt.is_none());assert_eq!(n,r.requests.len() as i64+1);
                    let addr=OUTPUT+5*(n-1);
                    let row:[i64;5]=std::array::from_fn(|i|w.cell(addr+i as i64).unwrap());
                    let v=[row[0],row[1],row[2]];
                    let response=if error==Some((n-1) as usize){
                        truth(match reply{Reply::Old=>Reply::New,Reply::New=>Reply::Old,Reply::Outsider=>Reply::Outsider},v)
                    }else{truth(reply,v)};
                    w.intervene(Intervention::SetCell{key:RESPONSE,value:response}).unwrap();
                    r.requests.push(row);r.responses.push(response);
                },
                (DIAG_DONE,1)=>{assert_eq!(r.requests.len(),3);assert!(r.diag.replace(r.steps).is_none());},
                (ADOPT,1)=>{
                    assert!(r.diag.is_some());assert!(r.adopt.replace(r.steps).is_none());
                    r.family=w.cell(FAMILY).unwrap();r.model=w.cell(MODEL).unwrap();
                    assert_eq!(w.cell(DECISION),Some(r.family));
                    assert_eq!(w.cell(if r.family==1{OLD}else{NEW}),Some(r.model));
                },
                (TASK,n) if n>0=>{
                    assert!(r.adopt.is_some());assert_eq!(n,r.tasks as i64+1);
                    assert_eq!(w.cell(OUT_VALID),Some(0));
                    assert_eq!(r.tasks,r.outputs.len());
                    let v=HELD[r.tasks];assert!(!history.iter().any(|h|h[..3]==v));
                    assert!(!r.requests.iter().any(|h|h[..3]==v));
                    for (k,value) in [(A,v[0]),(X,v[1]),(Y,v[2])]{
                        w.intervene(Intervention::SetCell{key:k,value}).unwrap();
                    }
                    r.tasks+=1;
                },
                (OUT_VALID,1)=>{
                    assert!(r.adopt.is_some());assert_eq!(r.tasks,r.outputs.len()+1);
                    assert_eq!(w.cell(VALID),Some(1));assert_eq!(w.cell(ADOPT),Some(1));
                    assert_eq!(w.cell(MODEL),Some(r.model));assert_eq!(w.cell(FAMILY),Some(r.family));
                    let value=w.cell(RESULT).unwrap();
                    let v=HELD[r.outputs.len()];
                    assert_eq!(value,truth(if r.family==1{Reply::Old}else{Reply::New},v));
                    assert_eq!(w.cell(if r.family==1{OLD}else{NEW}),Some(r.model));
                    r.outputs.push(value);if r.first_valid.is_none(){r.first_valid=Some(r.steps);}
                    r.last_valid=Some(r.steps);
                },
                (COMPLETE,1)=>{assert_eq!(r.outputs.len(),3);assert!(r.complete.replace(r.steps).is_none());},
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(v));
    }}
    for (i,row) in r.requests.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(OUTPUT+(5*i+j) as i64),Some(v));
    }}
    for (i,&v) in r.responses.iter().enumerate(){assert_eq!(w.cell(256+i as i64),Some(v));}
    assert_eq!(w.cell(ADOPT).unwrap_or(0),i64::from(r.adopt.is_some()));
    assert_eq!(w.cell(COMPLETE).unwrap_or(0),i64::from(r.complete.is_some()));
    r
}
#[test]
fn u25h_native_provisional_adoption(){
    let (code,entry)=graph();assert!(code.len()<=1500);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for (name,reply,family,model) in [("old",Reply::Old,1,1),("new",Reply::New,2,90)]{
        for error in [None,Some(0),Some(1),Some(2)]{
            let r=run(&code,entry,&history,reply,error,BUDGET);
            assert!(r.complete.is_some());assert_eq!((r.family,r.model),(family,model));
            assert_eq!(r.outputs,HELD.map(|v|truth(reply,v)));
            peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
            println!("U25H CASE name={name} error={error:?} family={} model={} outputs={:?} steps={}",r.family,r.model,r.outputs,r.steps);
            if name=="new"&&error.is_none(){
                for (name,budget) in [("adopt",r.adopt.unwrap()-1),("final_output",r.last_valid.unwrap()-1)]{
                    let cut=run(&code,entry,&history,reply,error,budget);
                    assert_eq!(cut.steps,budget);assert!(cut.complete.is_none());
                    assert_eq!(cut.adopt.is_some(),name=="final_output");
                    assert_eq!(cut.outputs.len(),if name=="adopt"{0}else{2});
                    println!("U25H CUT name={name} budget={budget} outputs={}",cut.outputs.len());cases+=1;
                }
            }
        }
    }
    let outsider=run(&code,entry,&history,Reply::Outsider,None,BUDGET);
    assert!(outsider.diag.is_some()&&outsider.adopt.is_none()&&outsider.outputs.is_empty());cases+=1;
    let ineligible=inputs.iter().map(|&[a,x,y]|[a,x,y,a+x*y]).collect::<Vec<_>>();
    let r=run(&code,entry,&ineligible,Reply::New,None,BUDGET);
    assert!(r.diag.is_none()&&r.adopt.is_none()&&r.outputs.is_empty());cases+=1;
    let spoof=run(&code,entry,&history,Reply::New,None,BUDGET);
    let wrong=spoof.outputs.iter().zip(HELD).filter(|(p,v)|**p!=truth(Reply::Old,*v)).count();
    assert_eq!(wrong,2);cases+=1;
    println!("U25H SPOOF true_old=true family={} heldout_wrong={wrong}",spoof.family);
    for r in [&outsider,&r,&spoof]{peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);}
    println!("U25H NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}
