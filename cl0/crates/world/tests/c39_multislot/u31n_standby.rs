//! U31n: bounded paid standby, without transferring private reserve.
use super::*;
const PAUSES:i64=494;const RESUMES:i64=495;const EMERGENCY_GUARD:i64=18050;
fn standby_graph()->(Vec<Op>,usize,usize,usize){
    let (mut c,mut e,guard,_)=workload_graph(true,40,true,false);
    let guard=guard.unwrap();
    let (stop,_,_)=const_write(&c,STOP_REASON,-3);
    let branches=c.iter().enumerate().filter_map(|(pc,op)|{
        if let Op::Branch{test:2,nonzero,zero}=op{
            if *nonzero==stop{return Some((pc,*zero));}
        }None
    }).collect::<Vec<_>>();
    assert_eq!(branches.len(),1);
    let (branch,clear)=branches[0];
    let retry=emit(&mut c,Op::Halt);
    let resume=inc(&mut c,RESUMES,1,guard);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:stop,zero:retry});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let limit=emit(&mut c,Op::Const{dst:1,value:EMERGENCY_GUARD,next:cmp});
    let b=emit(&mut c,Op::Branch{test:2,nonzero:limit,zero:resume});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let limit=emit(&mut c,Op::Const{dst:1,value:RESERVE_GUARD,next:cmp});
    c[retry]=Op::SenseOwnCredits{dst:0,next:limit};
    let pause=inc(&mut c,PAUSES,1,retry);
    c[branch]=Op::Branch{test:2,nonzero:pause,zero:clear};
    for key in [PAUSES,RESUMES]{e=constant(&mut c,key,0,e);}
    (c,e,guard,retry)
}
#[derive(Default)]
struct Run{
    seller:u64,buyer:u64,paid:u64,wake:u64,rows:usize,
    requested:i64,completed:i64,results:Vec<i64>,receipt:Option<i64>,snapshot:Option<i64>,
    pauses:i64,resumes:i64,pause_ordinal:i64,pause_credit:u64,resume_credit:u64,
    pause_step:u64,resume_step:u64,fee_step:u64,stop_step:u64,at_stop:u64,
    senses:u64,min_sense:u64,last_sense:u64,guards:Vec<u64>,reason:Option<i64>,
    reconciled:bool,final_credit:u64,cells:usize,units:usize,
}
fn run_standby(rows:&[[i64;4]],capital:u64,silent:bool,delay:i64)->Run{
    let (sc,se,guard,retry)=standby_graph();let (bc,be)=buyer(silent,delay);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.clone(),capital);p.pc=se;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,rows);install_rows(&mut w,V_BEGIN,rows);
    let mut r=Run::default();let mut offered=false;let mut result=None;
    let mut last_receipt_read=None;
    loop{
        let before=w.process(1).unwrap().credits;let cb=w.process(2).unwrap().credits;
        let pool=w.available_compute_pool();
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        if ev.process==1{
            r.seller+=1;assert_eq!(pool,w.available_compute_pool());
            let gain=w.process(2).unwrap().credits.saturating_sub(cb);
            if gain>0{assert!(offered);assert_eq!(gain,1);r.wake+=gain;}
            assert_eq!(w.process(1).unwrap().credits,before-1-gain);
            if ev.pc==guard{
                assert_eq!(r.pauses,r.resumes);assert_eq!(r.requested,r.completed);
                assert_eq!(r.guards.len(),r.completed as usize+r.resumes as usize);
                r.guards.push(w.process(1).unwrap().credits);
            }
            if ev.pc==retry{
                assert_eq!(r.pauses,r.resumes+1);assert_eq!(r.requested,r.completed);
                assert_eq!(r.completed,r.pause_ordinal);r.senses+=1;r.last_sense=w.process(1).unwrap().credits;
                r.min_sense=if r.senses==1{r.last_sense}else{r.min_sense.min(r.last_sense)};
            }
            if let EventKind::CellRead{key,..}=&ev.kind{
                assert!(!(V_BEGIN..V_END).contains(key));
                if *key==RECEIPT{assert!(r.reason.is_some());last_receipt_read=w.cell(RECEIPT);}
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                match *key{
                    OFFER if *value==1=>{assert!(!offered);offered=true;assert_eq!(w.cell(LAST),Some(90));},
                    WAITCOUNT=>assert_eq!(*value,0),
                    WAITSTATUS if *value!=0=>assert_eq!(*value,-5),
                    PAUSES if *value>0=>{
                        assert_eq!(r.pauses,r.resumes);assert_eq!(*value,r.pauses+1);
                        assert_eq!(r.requested,r.completed);assert!(*r.guards.last().unwrap()<RESERVE_GUARD as u64);
                        r.pauses=*value;r.pause_ordinal=r.completed;r.pause_credit=w.process(1).unwrap().credits;
                        r.pause_step=r.seller+r.buyer;
                    },
                    RESUMES if *value>0=>{
                        assert_eq!(r.pauses,r.resumes+1);assert_eq!(*value,r.resumes+1);
                        assert_eq!(r.requested,r.completed);assert_eq!(r.completed,r.pause_ordinal);
                        assert!(r.last_sense>=RESERVE_GUARD as u64&&r.paid>0&&r.fee_step>r.pause_step);
                        r.resumes=*value;r.resume_credit=w.process(1).unwrap().credits;r.resume_step=r.seller+r.buyer;
                    },
                    OWN_TASK if *value>0=>{
                        assert_eq!(*value,r.requested+1);assert_eq!(r.requested,r.completed);assert_eq!(r.pauses,r.resumes);
                        assert_eq!(r.guards.len(),*value as usize+r.resumes as usize);
                        assert!(*r.guards.last().unwrap()>=RESERVE_GUARD as u64);
                        assert_eq!(w.cell(501),Some(90));assert_eq!(w.cell(513),Some(0));assert!(result.is_none());
                        let input=task_input(*value);assert!(!rows.iter().any(|row|row[..3]==input));
                        for (i,&v) in input.iter().enumerate(){w.intervene(Intervention::SetCell{key:502+i as i64,value:v}).unwrap();}
                        r.requested=*value;
                    },
                    OWN_RESULT=>{
                        assert_eq!(r.requested,r.completed+1);assert_eq!(w.cell(513),Some(1));
                        let [a,x,y]=task_input(r.requested);assert_eq!(*value,if a==y{x}else{a});
                        assert!(result.replace(*value).is_none());
                    },
                    OWN_DONE if *value>0=>{
                        assert_eq!(*value,r.completed+1);assert_eq!(*value,r.requested);
                        let v=result.take().unwrap();assert_eq!(w.cell(OWN_RESULT),Some(v));
                        r.results.push(v);r.completed=*value;
                    },
                    STOP_REASON=>{
                        assert!(r.reason.replace(*value).is_none());assert_eq!(r.requested,r.completed);
                        if *value==1{assert_eq!(r.completed,40);assert_eq!(r.pauses,r.resumes);}
                        else{assert_eq!(*value,-3);assert_eq!(r.pauses,r.resumes+1);assert!(r.last_sense<EMERGENCY_GUARD as u64);}
                        r.at_stop=w.process(1).unwrap().credits;r.stop_step=r.seller+r.buyer;
                    },
                    SNAPSHOT=>{assert!(r.reason.is_some());assert!(r.snapshot.replace(*value).is_none());assert_eq!(Some(*value),last_receipt_read);},
                    RECONCILED if *value==1=>{assert!(r.snapshot.is_some()&&!r.reconciled);r.reconciled=true;},
                    _=>{},
                }
            }
        }else{
            assert_eq!(ev.process,2);r.buyer+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{assert_eq!(gain,KNOWLEDGE_PRICE as u64);assert_eq!(r.paid,0);assert_eq!(r.rows,27);assert!(r.receipt.is_none());r.paid=gain;r.fee_step=r.seller+r.buyer;}
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==S_VALID&&*value==1{
                    assert_eq!(w.cell(V_PTR),Some(V_BEGIN+4*r.rows as i64));assert_eq!(w.cell(S_OUT),Some(rows[r.rows][3]));r.rows+=1;
                }
                if *key==RECEIPT{assert!(r.receipt.replace(*value).is_none());assert_eq!(*value,1);assert_eq!(r.paid,KNOWLEDGE_PRICE as u64);}
            }
        }
        assert_eq!(w.total_compute_inventory(),Some(capital+CAPITAL-r.seller-r.buyer));
    }
    assert!(offered&&r.reconciled);assert_eq!(r.wake,1);assert_eq!(r.rows,27);assert_eq!(r.requested,r.completed);
    assert_eq!(r.results.len(),r.completed as usize);assert!(result.is_none());
    assert_eq!(w.cell(LAST),Some(90));assert_eq!(w.available_compute_pool(),0);
    r.final_credit=w.process(1).unwrap().credits;
    assert_eq!(r.final_credit,capital+r.paid-r.seller-r.wake);
    assert_eq!(w.process(2).unwrap().credits,CAPITAL+r.wake-r.paid-r.buyer);
    assert!(w.process(1).unwrap().stopped&&w.process(2).unwrap().stopped);
    assert_eq!(w.process(1).unwrap().code.nodes,sc);assert_eq!(w.process(2).unwrap().code.nodes,bc);
    check_rows(&w,BEGIN,rows);check_rows(&w,V_BEGIN,rows);
    r
}
#[test]
fn u31n_bounded_standby_continuation(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,capital,silent,delay) in [
        ("high_paid",CAPITAL,false,0),("low_paid",39000,false,0),
        ("initial_insufficient",38600,false,0),("medium_silent",42000,true,0),
        ("low_delayed",39000,false,450)]{
        let a=work_run_configured(&rows,&rows,capital,silent,delay,true,40,true);
        let b=run_standby(&rows,capital,silent,delay);
        let prefix=a.results.len().min(b.results.len());
        assert_eq!(a.results[..prefix],b.results[..prefix]);
        assert_eq!(a.paid,b.paid);assert_eq!(a.buyer,b.buyer);assert_eq!(a.receipt,b.receipt);
        println!("U31N CASE name={name} capital={capital} terminal_tasks={} standby_tasks={} pauses={} resumes={} pause_ordinal={} pause_credit={} resume_credit={} pause_step={} resume_step={} fee_step={} standby_senses={} min_standby={} terminal_steps={} standby_steps={} terminal_final={} standby_final={} at_stop={} reason={:?} snapshot={:?} common_prefix={prefix} cells={} units={}",
            a.completed,b.completed,b.pauses,b.resumes,b.pause_ordinal,b.pause_credit,b.resume_credit,b.pause_step,b.resume_step,b.fee_step,b.senses,b.min_sense,a.seller,b.seller,a.final_credit,b.final_credit,b.at_stop,b.reason,b.snapshot,b.cells,b.units);
        assert!(b.at_stop>=18000&&b.final_credit>=18000);
        if b.senses>0{assert!(b.min_sense>=18000);}
        match name{
            "high_paid"=>{assert_eq!((b.completed,b.pauses,b.resumes),(40,0,0));assert_eq!(b.results,a.results);},
            "low_paid"|"initial_insufficient"=>{
                assert_eq!((b.completed,b.pauses,b.resumes),(40,1,1));assert_eq!(b.pause_ordinal,a.completed);
                assert!(b.pause_step<b.fee_step&&b.fee_step<b.resume_step);
                assert!(b.completed>a.completed);assert_eq!(b.reason,Some(1));assert_eq!(b.snapshot,Some(1));
            },
            "medium_silent"=>{
                assert_eq!(b.completed,a.completed);assert_eq!((b.pauses,b.resumes),(1,0));
                assert_eq!(b.reason,Some(-3));assert_eq!(b.snapshot,Some(0));assert!(b.final_credit<a.final_credit);assert_eq!(b.paid,0);
            },
            "low_delayed"=>{
                assert_eq!(b.completed,a.completed);assert_eq!((b.pauses,b.resumes),(1,0));
                assert_eq!(b.reason,Some(-3));assert_eq!(b.snapshot,Some(0));assert!(b.stop_step<b.fee_step);
            },
            _=>unreachable!(),
        }
    }
    println!("U31N NATIVE cases=10 paid_standby=true emergency_guard={EMERGENCY_GUARD} private_reserve=true");
}
