//! U25g: one-process endogenous probe selection and bounded native diagnosis.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25fc_endogenous_handoff.rs"]
mod prep;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
}
const BOTH:i64=199;const READY:i64=198;const COUNT:i64=237;const SELECT_DONE:i64=238;
const OLD:i64=220;const NEW:i64=221;
const REQUEST:i64=250;const RESPONSE:i64=251;const OLD_LOSS:i64=252;const NEW_LOSS:i64=253;
const DECISION:i64=254;const DONE:i64=255;const LEDGER:i64=256;
const OUTPUT:i64=3000;const BEGIN:i64=2000;const RULE:i64=140;
const BUDGET:u64=5_000_000;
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
fn less(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value:limit,next:d});read(c,key,0,v)
}
fn mismatch(c:&mut Vec<Op>,label:i64,pred:i64,loss:i64,next:usize)->usize{
    let w=write(c,loss,0,next);
    let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let one=emit(c,Op::Const{dst:1,value:1,next:a});
    let inc=read(c,loss,0,one);
    let b=emit(c,Op::Branch{test:2,nonzero:inc,zero:next});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let rhs=read(c,pred,1,d);read(c,label,0,rhs)
}
pub(crate) fn graph_with_prediction()->(Vec<Op>,usize,usize,usize){graph_with_modes(false)}
pub(crate) fn graph_with_modes(modes:bool)->(Vec<Op>,usize,usize,usize){graph_with_shared(modes,false)}
pub(crate) fn graph_with_shared(modes:bool,shared:bool)->(Vec<Op>,usize,usize,usize){graph_with_scope(modes,shared,false)}
pub(crate) fn graph_with_scope(modes:bool,shared:bool,tier:bool)->(Vec<Op>,usize,usize,usize){
    let g=prep::graph_with_scope(modes,shared,tier);let pe=g.prediction_entry;let pr=g.prediction_return;let mut c=g.code;
    let exits=c.iter().enumerate().filter_map(|(i,op)|matches!(op,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert!(!exits.is_empty());
    let halt=emit(&mut c,Op::Halt);
    let done=constant(&mut c,DONE,1,halt);
    let unknown=if tier{let request=constant(&mut c,201,1,done);equal(&mut c,114,1,request,done)}else{done};
    let old=constant(&mut c,DECISION,1,done);
    let new=constant(&mut c,DECISION,2,done);
    let old_ok=less(&mut c,NEW_LOSS,2,unknown,old);
    let old_bad=less(&mut c,NEW_LOSS,2,new,unknown);
    let mut next=less(&mut c,OLD_LOSS,2,old_ok,old_bad);
    for i in (0..3_i64).rev(){
        let addr=OUTPUT+5*i;
        let n=mismatch(&mut c,LEDGER+i,addr+4,NEW_LOSS,next);
        let o=mismatch(&mut c,LEDGER+i,addr+3,OLD_LOSS,n);
        let save=write(&mut c,LEDGER+i,0,o);
        let r=read(&mut c,RESPONSE,0,save);
        next=constant(&mut c,REQUEST,i+1,r);
    }
    let count=equal(&mut c,COUNT,3,next,halt);
    let selected=equal(&mut c,SELECT_DONE,1,count,halt);
    let ready=equal(&mut c,READY,1,selected,halt);
    let both=equal(&mut c,if tier{200}else{BOTH},1,ready,halt);
    for i in exits{c[i]=Op::Const{dst:3,value:0,next:both};}
    let mut entry=g.entry;
    for (key,value) in [(REQUEST,0),(OLD_LOSS,0),(NEW_LOSS,0),(DECISION,0),(DONE,0)]{
        entry=constant(&mut c,key,value,entry);
    }
    if tier{entry=constant(&mut c,201,0,entry);}
    (c,entry,pe,pr)
}
fn graph()->(Vec<Op>,usize){let (c,e,_,_)=graph_with_prediction();(c,e)}
#[derive(Clone,Copy)]
enum Reply{Old,New,Outsider}
#[derive(Default)]
struct Run{
    steps:u64,cells:usize,units:usize,selection:Option<u64>,first_request:Option<u64>,
    final_request:Option<u64>,commit:Option<u64>,requests:Vec<[i64;5]>,
    responses:Vec<i64>,reads:usize,ledger:Vec<i64>,decision:i64,loss:[i64;2],
}
fn run(code:&[Op],entry:usize,history:&[[i64;4]],reply:Reply,error:Option<usize>,budget:u64)->Run{
    let mut w=World::with_strict_capacity(240,1400,1640);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (i,row) in history.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        let value=i64::from(table[row*8..row*8+6].contains(&(d as i64)));
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,value}).unwrap();
    }}
    assert!(w.cell(OLD).is_none()&&w.cell(NEW).is_none());
    let mut r=Run::default();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((100..=112).contains(key)||(120..125).contains(key)||(190..=199).contains(key)
                ||(220..=238).contains(key)||(OUTPUT..OUTPUT+15).contains(key)
                ||(250..=258).contains(key));
            assert_ne!(*key,RESPONSE,"guest may not write environment response");
            match (*key,*value){
                (SELECT_DONE,1)=>{assert!(r.selection.replace(r.steps).is_none());},
                (REQUEST,n) if n>0=>{
                    assert!(r.selection.is_some());assert_eq!(w.cell(BOTH),Some(1));
                    assert_eq!(w.cell(READY),Some(1));assert_eq!(w.cell(COUNT),Some(3));
                    assert_eq!(n,r.requests.len() as i64+1);assert_eq!(r.reads,r.requests.len());
                    assert_eq!(r.ledger.len(),r.requests.len());assert!((1..=3).contains(&n));
                    let addr=OUTPUT+5*(n-1);
                    let row:[i64;5]=std::array::from_fn(|i|w.cell(addr+i as i64).unwrap());
                    assert_ne!(row[3],row[4]);assert!(!history.iter().any(|h|h[..3]==row[..3]));
                    assert!(!r.requests.iter().any(|h|h[..3]==row[..3]));
                    assert_eq!(w.cell(OLD),Some(1));assert_eq!(w.cell(NEW),Some(90));
                    let [a,x,y,_,_]=row;
                    let actual_old=a;let actual_new=if a==y{x}else{a};
                    assert_eq!((row[3],row[4]),(actual_old,actual_new));
                    // Environment depends only on actual queried input and
                    // declared response law; predictions are not used as answers.
                    let flipped=error==Some((n-1) as usize);
                    let value=match reply{
                        Reply::Old=>if flipped{actual_new}else{actual_old},
                        Reply::New=>if flipped{actual_old}else{actual_new},
                        Reply::Outsider=>100,
                    };
                    let inventory=w.total_compute_inventory();
                    w.intervene(Intervention::SetCell{key:RESPONSE,value}).unwrap();
                    assert_eq!(w.total_compute_inventory(),inventory);
                    if n==1{r.first_request=Some(r.steps);}
                    if n==3{r.final_request=Some(r.steps);}
                    r.requests.push(row);r.responses.push(value);
                },
                (k,v) if (LEDGER..LEDGER+3).contains(&k)=>{
                    assert_eq!(k,LEDGER+r.ledger.len() as i64);
                    assert_eq!(r.reads,r.ledger.len()+1);
                    assert_eq!(v,r.responses[r.ledger.len()]);r.ledger.push(v);
                },
                (DONE,1)=>{
                    assert_eq!(r.ledger.len(),3);assert_eq!(r.reads,3);
                    assert!(r.commit.replace(r.steps).is_none());
                },
                _=>{},
            }
        }
        if let EventKind::CellRead{key,value}=&ev.kind{
            if *key==RESPONSE{
                assert_eq!(r.requests.len(),r.reads+1);
                assert_eq!(*value,r.responses[r.reads]);r.reads+=1;
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in history.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    for row in 0..7{for d in 0..6{
        assert_eq!(w.cell(RULE+(row*6+d) as i64),Some(i64::from(table[row*8..row*8+6].contains(&(d as i64)))));
    }}
    for (i,row) in r.requests.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(OUTPUT+(5*i+j) as i64),Some(value));
    }}
    r.decision=w.cell(DECISION).unwrap_or(0);
    r.loss=[w.cell(OLD_LOSS).unwrap_or(0),w.cell(NEW_LOSS).unwrap_or(0)];
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(r.commit.is_some()));
    if r.commit.is_some(){
        assert_eq!(r.steps,r.commit.unwrap()+1);
        assert_eq!(r.loss,[r.requests.iter().zip(&r.responses).filter(|(q,v)|q[3]!=**v).count() as i64,
                          r.requests.iter().zip(&r.responses).filter(|(q,v)|q[4]!=**v).count() as i64]);
        assert_eq!(r.decision,match (r.loss[0]<=1,r.loss[1]<=1){(true,false)=>1,(false,true)=>2,_=>0});
    }
    r
}
#[test]
fn u25g_native_bounded_diagnosis(){
    let (code,entry)=graph();assert!(code.len()<=1400);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut noisy_old=inputs.iter().map(|&[a,x,y]|[a,x,y,a]).collect::<Vec<_>>();
    assert_eq!(noisy_old[25],[-9,1,-9,-9]);noisy_old[25][3]=1;assert_eq!(noisy_old,history);
    let mut baseline=None;let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for (name,reply,want) in [("old",Reply::Old,1),("new",Reply::New,2)]{
        for error in [None,Some(0),Some(1),Some(2)]{
            let r=run(&code,entry,&history,reply,error,BUDGET);
            assert_eq!(r.requests.len(),3);assert_eq!(r.decision,want);assert!(r.commit.is_some());
            let prefix=(r.selection,r.first_request,r.requests.clone());
            if let Some(b)=&baseline{assert_eq!(&prefix,b);}else{baseline=Some(prefix);}
            peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
            println!("U25G CASE name={name} error={error:?} requests={} losses={:?} decision={} steps={}",r.requests.len(),r.loss,r.decision,r.steps);
            if name=="new"&&error.is_none(){
                for (label,budget) in [("last_request",r.final_request.unwrap()-1),("final_commit",r.commit.unwrap()-1)]{
                    let cut=run(&code,entry,&history,reply,error,budget);
                    assert!(cut.commit.is_none());assert_eq!(cut.steps,budget);
                    assert_eq!(cut.requests.len(),if label=="last_request"{2}else{3});
                    println!("U25G CUT name={label} budget={budget} done=0 requests={}",cut.requests.len());cases+=1;
                }
            }
        }
    }
    // Explicit out-of-assumption example: old truth but all three future
    // responses mimic the new model. Same observations, hence same decision.
    let spoof=run(&code,entry,&noisy_old,Reply::New,None,BUDGET);
    assert_eq!(spoof.decision,2);assert!(spoof.commit.is_some());cases+=1;
    println!("U25G SPOOF actual_old=true decision={}",spoof.decision);
    let outsider=run(&code,entry,&history,Reply::Outsider,None,BUDGET);
    assert_eq!(outsider.loss,[3,3]);assert_eq!(outsider.decision,0);assert!(outsider.commit.is_some());cases+=1;
    println!("U25G OUTSIDER losses={:?} decision=0",outsider.loss);
    let ineligible=inputs.iter().map(|&[a,x,y]|[a,x,y,a+x*y]).collect::<Vec<_>>();
    let r=run(&code,entry,&ineligible,Reply::New,None,BUDGET);
    assert!(r.requests.is_empty()&&r.commit.is_none());assert_eq!(r.decision,0);cases+=1;
    println!("U25G INELIGIBLE requests=0 done=0");
    for r in [&spoof,&outsider,&r]{peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);}
    println!("U25G NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}
