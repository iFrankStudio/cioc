//! U31n: bounded paid standby, without transferring private reserve.
use super::*;
const PAUSES:i64=494;const RESUMES:i64=495;const EMERGENCY_GUARD:i64=18050;
const NEXT_SAMPLE:i64=496;const SAMPLE_PERIOD:i64=8;
const PROFILE_PERIOD:i64=497;const CHANGE_LIMIT:i64=8;
fn standby_graph(measured:bool,sparse:bool,drift:bool,adaptive:bool)->(Vec<Op>,usize,usize,usize,Option<usize>,Option<usize>){
    assert!(!sparse||measured);assert!(!drift||measured);assert!(!adaptive||sparse);
    let (mut c,mut e,guard,mut sample)=workload_graph(true,40,true,measured);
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
    let limit=if measured{
        let add=emit(&mut c,Op::Add{dst:1,lhs:1,rhs:2,next:cmp});
        let floor=emit(&mut c,Op::Const{dst:2,value:FLOOR,next:add});
        read(&mut c,COST_EST,1,floor)
    }else{emit(&mut c,Op::Const{dst:1,value:RESERVE_GUARD,next:cmp})};
    c[retry]=Op::SenseOwnCredits{dst:0,next:limit};
    let pause=inc(&mut c,PAUSES,1,retry);
    let admitted=if drift{
        let mut extra=clear;
        for _ in 0..16{extra=emit(&mut c,Op::Const{dst:3,value:0,next:extra});}
        let b=emit(&mut c,Op::Branch{test:2,nonzero:clear,zero:extra});
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
        let limit=emit(&mut c,Op::Const{dst:1,value:8,next:cmp});
        read(&mut c,OWN_DONE,0,limit)
    }else{clear};
    c[branch]=Op::Branch{test:2,nonzero:pause,zero:admitted};
    let mut skip_pc=None;
    if sparse{
        let old=sample.unwrap();
        let post=c.iter().enumerate().filter_map(|(pc,op)|{
            if let Op::Const{dst:3,value:OWN_DONE,next:r}=op{
                if let Op::Read{dst:0,address:3,next:v}=&c[*r]{
                    if matches!(&c[*v],Op::Const{dst:1,value:40,..}){return Some(pc);}
                }
            }None
        }).collect::<Vec<_>>();
        assert_eq!(post.len(),1);
        let op=c[old].clone();let actual=emit(&mut c,op);
        let due=if adaptive{actual}else{inc(&mut c,NEXT_SAMPLE,SAMPLE_PERIOD,actual)};
        let skip=emit(&mut c,Op::Const{dst:3,value:0,next:post[0]});
        let b=emit(&mut c,Op::Branch{test:2,nonzero:skip,zero:due});
        let cmp=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let next=read(&mut c,NEXT_SAMPLE,1,cmp);
        let ordinal=read(&mut c,OWN_DONE,0,next);
        c[old]=Op::Const{dst:3,value:0,next:ordinal};
        sample=Some(actual);skip_pc=Some(skip);
        e=constant(&mut c,NEXT_SAMPLE,1,e);
        if adaptive{
            // Schedule only after a real sample or censor outcome. The old
            // allowance remains visible until the interval decision commits.
            let post=post[0];
            let writer=|c:&[Op],key:i64,next:Option<usize>|->(usize,usize){
                let hits=c.iter().filter_map(|op|{
                    if let Op::Const{dst:3,value,next:w}=op{
                        if *value==key{if let Op::Write{address:3,value:0,next:n}=&c[*w]{
                            if next.is_none()||next==Some(*n){return Some((*w,*n));}
                        }}
                    }None
                }).collect::<Vec<_>>();assert_eq!(hits.len(),1,"profile writer {key}");hits[0]
            };
            let (estimate_w,_)=writer(&c,COST_EST,Some(post));
            let (censored_w,_)=writer(&c,COST_CENSORED,Some(post));
            let (sample_w,margin)=writer(&c,COST_SAMPLE,None);
            let save_next=write(&mut c,NEXT_SAMPLE,0,post);
            let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:save_next});
            let period=read(&mut c,PROFILE_PERIOD,1,add);
            let schedule=read(&mut c,OWN_DONE,0,period);
            c[estimate_w]=Op::Write{address:3,value:0,next:schedule};
            let censored=constant(&mut c,PROFILE_PERIOD,4,schedule);
            c[censored_w]=Op::Write{address:3,value:0,next:censored};
            let reload=read(&mut c,COST_SAMPLE,0,margin);
            let stable=constant(&mut c,PROFILE_PERIOD,16,reload);
            let changed=constant(&mut c,PROFILE_PERIOD,2,reload);
            let first=constant(&mut c,PROFILE_PERIOD,8,reload);
            // d = new allowance - old allowance; change iff |d| >=8.
            let b=emit(&mut c,Op::Branch{test:0,nonzero:changed,zero:stable});
            let cmp=emit(&mut c,Op::LessThan{dst:0,lhs:2,rhs:1,next:b});
            let minus=emit(&mut c,Op::Const{dst:1,value:1-CHANGE_LIMIT,next:cmp});
            let b=emit(&mut c,Op::Branch{test:0,nonzero:minus,zero:changed});
            let cmp=emit(&mut c,Op::LessThan{dst:0,lhs:2,rhs:1,next:b});
            let plus=emit(&mut c,Op::Const{dst:1,value:CHANGE_LIMIT,next:cmp});
            let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:plus});
            let prev=read(&mut c,COST_EST,1,diff);
            let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:2,next:prev});
            let margin_value=emit(&mut c,Op::Const{dst:2,value:MARGIN,next:add});
            let current=read(&mut c,COST_SAMPLE,0,margin_value);
            let b=dispatch(&mut c,500,first,current);
            let choose=read(&mut c,COST_EST,0,b);
            c[sample_w]=Op::Write{address:3,value:0,next:choose};
        }
    }
    for key in [PAUSES,RESUMES]{e=constant(&mut c,key,0,e);}
    (c,e,guard,retry,sample,skip_pc)
}
#[derive(Default)]
struct Run{
    seller:u64,buyer:u64,paid:u64,wake:u64,rows:usize,
    requested:i64,completed:i64,results:Vec<i64>,receipt:Option<i64>,snapshot:Option<i64>,
    pauses:i64,resumes:i64,pause_ordinal:i64,pause_credit:u64,resume_credit:u64,
    pause_step:u64,resume_step:u64,fee_step:u64,stop_step:u64,at_stop:u64,
    senses:u64,min_sense:u64,last_sense:u64,guards:Vec<u64>,reason:Option<i64>,
    reconciled:bool,final_credit:u64,cells:usize,units:usize,
    allowances:Vec<u64>,samples:Vec<u64>,censored:usize,estimate:u64,last_allowance:u64,
    skipped:usize,sample_ordinals:Vec<i64>,sample_values:Vec<(i64,i64)>,next_sample:i64,
    periods:Vec<(i64,i64)>,profile_period:i64,
}
fn run_standby(rows:&[[i64;4]],capital:u64,silent:bool,delay:i64)->Run{
    run_standby_policy(rows,capital,silent,delay,false)
}
fn run_standby_policy(rows:&[[i64;4]],capital:u64,silent:bool,delay:i64,measured:bool)->Run{
    run_standby_profile(rows,capital,silent,delay,measured,false,false)
}
fn run_standby_profile(rows:&[[i64;4]],capital:u64,silent:bool,delay:i64,measured:bool,sparse:bool,drift:bool)->Run{
    run_standby_adaptive(rows,capital,silent,delay,measured,sparse,drift,false)
}
fn run_standby_adaptive(rows:&[[i64;4]],capital:u64,silent:bool,delay:i64,measured:bool,sparse:bool,drift:bool,adaptive:bool)->Run{
    let (sc,se,guard,retry,sample,skip_pc)=standby_graph(measured,sparse,drift,adaptive);let (bc,be)=buyer(silent,delay);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.clone(),capital);p.pc=se;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,rows);install_rows(&mut w,V_BEGIN,rows);
    let mut r=Run::default();let mut offered=false;let mut result=None;
    let mut last_receipt_read=None;
    let mut sample_start:Option<(u64,u64,u64)>=None;
    let mut expected_sample:Option<i64>=None;
    let mut pending_estimate:Option<u64>=None;
    let mut expected_period:Option<i64>=None;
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
                let balance=w.process(1).unwrap().credits;
                r.guards.push(balance);
                r.allowances.push(if measured{w.cell(COST_EST).unwrap() as u64}else{500});
                if measured{assert!(sample_start.is_none()&&expected_sample.is_none()&&pending_estimate.is_none());sample_start=Some((r.seller,r.paid,balance));}
            }
            if ev.pc==retry{
                assert_eq!(r.pauses,r.resumes+1);assert_eq!(r.requested,r.completed);
                assert_eq!(r.completed,r.pause_ordinal);r.senses+=1;r.last_sense=w.process(1).unwrap().credits;
                r.min_sense=if r.senses==1{r.last_sense}else{r.min_sense.min(r.last_sense)};
                r.last_allowance=if measured{w.cell(COST_EST).unwrap() as u64}else{500};
            }
            if skip_pc==Some(ev.pc){
                assert!(sparse&&r.completed==r.requested);if adaptive{assert_ne!(r.completed,r.next_sample);}else{assert_ne!((r.completed-1)%SAMPLE_PERIOD,0);}
                assert!(sample_start.take().is_some());assert!(expected_sample.is_none()&&pending_estimate.is_none());
                assert_eq!(w.cell(COST_EST),Some(r.estimate as i64));r.skipped+=1;
            }
            if sample==Some(ev.pc){
                assert!(measured&&r.requested==r.completed&&expected_sample.is_none());
                let (start,paid,balance)=sample_start.take().unwrap();
                let spent=r.seller-start;let inflow=r.paid-paid;
                let observed=balance as i64-w.process(1).unwrap().credits as i64;
                assert_eq!(observed,spent as i64-inflow as i64);
                assert!(spent>0&&spent<KNOWLEDGE_PRICE as u64);
                assert_eq!(observed<0,inflow>0);expected_sample=Some(observed);
                if adaptive{assert_eq!(r.next_sample,r.completed);assert!(expected_period.is_none());}
                else if sparse{assert_eq!((r.completed-1)%SAMPLE_PERIOD,0);assert_eq!(r.next_sample,r.completed+SAMPLE_PERIOD);}
                r.sample_ordinals.push(r.completed);r.sample_values.push((r.completed,observed));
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
                        assert_eq!(r.requested,r.completed);assert!(*r.guards.last().unwrap()<FLOOR as u64+*r.allowances.last().unwrap());
                        if measured{assert!(sample_start.take().is_some());}
                        r.pauses=*value;r.pause_ordinal=r.completed;r.pause_credit=w.process(1).unwrap().credits;
                        r.pause_step=r.seller+r.buyer;
                    },
                    RESUMES if *value>0=>{
                        assert_eq!(r.pauses,r.resumes+1);assert_eq!(*value,r.resumes+1);
                        assert_eq!(r.requested,r.completed);assert_eq!(r.completed,r.pause_ordinal);
                        assert!(r.last_sense>=FLOOR as u64+r.last_allowance&&r.paid>0&&r.fee_step>r.pause_step);
                        r.resumes=*value;r.resume_credit=w.process(1).unwrap().credits;r.resume_step=r.seller+r.buyer;
                    },
                    OWN_TASK if *value>0=>{
                        assert_eq!(*value,r.requested+1);assert_eq!(r.requested,r.completed);assert_eq!(r.pauses,r.resumes);
                        assert_eq!(r.guards.len(),*value as usize+r.resumes as usize);
                        assert!(*r.guards.last().unwrap()>=FLOOR as u64+*r.allowances.last().unwrap());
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
                    NEXT_SAMPLE=>{
                        assert!(sparse);if r.next_sample==0{assert_eq!(*value,1);}else{
                            assert_eq!(r.completed,r.next_sample);
                            assert_eq!(*value,r.next_sample+if adaptive{r.profile_period}else{SAMPLE_PERIOD});
                        }r.next_sample=*value;
                    },
                    PROFILE_PERIOD=>{
                        assert!(adaptive);assert_eq!(expected_period.take(),Some(*value));
                        r.profile_period=*value;r.periods.push((r.completed,*value));
                    },
                    COST_START=>{assert!(measured);assert_eq!(*value,sample_start.unwrap().2 as i64);},
                    COST_SAMPLE=>{
                        assert!(measured);assert_eq!(expected_sample.take(),Some(*value));assert!(*value>0);
                        r.samples.push(*value as u64);let allowance=*value as u64+MARGIN as u64;
                        if adaptive{expected_period=Some(if r.estimate==500{8}else if (allowance as i64-r.estimate as i64).abs()>=CHANGE_LIMIT{2}else{16});}
                        pending_estimate=Some(allowance);
                    },
                    COST_EST=>{
                        assert!(measured);if r.estimate==0{assert_eq!(*value,500);}else{assert_eq!(pending_estimate.take(),Some(*value as u64));}
                        r.estimate=*value as u64;
                    },
                    COST_CENSORED=>{
                        assert!(measured);if *value>0{
                            assert!(expected_sample.take().unwrap()<0);assert_eq!(*value,r.censored as i64+1);
                            r.censored+=1;assert_eq!(w.cell(COST_EST),Some(r.estimate as i64));
                            if adaptive{expected_period=Some(4);}
                        }else{assert_eq!(r.censored,0);}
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
    if measured{assert_eq!(r.samples.len()+r.censored+r.skipped,r.completed as usize);assert!(sample_start.is_none()&&expected_sample.is_none()&&pending_estimate.is_none());}
    if adaptive{
        assert!(expected_period.is_none());assert_eq!(r.periods.len(),r.sample_ordinals.len());
        let mut due=1;
        for &(ordinal,period) in &r.periods{assert_eq!(ordinal,due);due+=period;}
        assert_eq!(r.next_sample,due);assert!(due>r.completed);
    }else if sparse{assert_eq!(r.sample_ordinals,(1..=r.completed).step_by(SAMPLE_PERIOD as usize).collect::<Vec<_>>());}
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

#[test]
fn u31o_measured_standby_composition(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,capital,silent,delay) in [
        ("high_paid",CAPITAL,false,0),("low_paid",39000,false,0),
        ("initial_insufficient",38600,false,0),("medium_silent",42000,true,0),
        ("low_delayed",39000,false,450)]{
        let a=run_standby(&rows,capital,silent,delay);
        let b=run_standby_policy(&rows,capital,silent,delay,true);
        let prefix=a.results.len().min(b.results.len());
        assert_eq!(a.results[..prefix],b.results[..prefix]);assert_eq!(a.paid,b.paid);
        assert_eq!(a.buyer,b.buyer);assert_eq!(a.receipt,b.receipt);
        println!("U31O CASE name={name} initial={capital} fixed_tasks={} measured_tasks={} fixed_pause_ordinal={} measured_pause_ordinal={} pauses={} resumes={} fixed_senses={} measured_senses={} min_standby={} fixed_steps={} measured_steps={} fixed_final={} measured_final={} at_stop={} samples={:?} censored={} estimate={} reason={:?} snapshot={:?} common_prefix={prefix} cells={} units={}",
            a.completed,b.completed,a.pause_ordinal,b.pause_ordinal,b.pauses,b.resumes,a.senses,b.senses,b.min_sense,a.seller,b.seller,a.final_credit,b.final_credit,b.at_stop,b.samples,b.censored,b.estimate,b.reason,b.snapshot,b.cells,b.units);
        assert!(b.at_stop>=18000&&b.final_credit>=18000);
        if b.senses>0{assert!(b.min_sense>=18000);}
        match name{
            "high_paid"=>{assert_eq!((b.completed,b.pauses,b.resumes),(40,0,0));assert_eq!(b.results,a.results);},
            "low_paid"|"initial_insufficient"=>{
                assert_eq!((b.completed,b.pauses,b.resumes),(40,1,1));
                assert!(b.pause_step<b.fee_step&&b.fee_step<b.resume_step);
                assert_eq!(b.reason,Some(1));assert_eq!(b.snapshot,Some(1));
                if name=="low_paid"{assert!(b.pause_ordinal>a.pause_ordinal);}
            },
            "medium_silent"|"low_delayed"=>{
                assert_eq!((b.pauses,b.resumes),(1,0));assert_eq!(b.reason,Some(-3));assert_eq!(b.snapshot,Some(0));
                if name=="medium_silent"{assert_eq!(b.paid,0);}else{assert!(b.stop_step<b.fee_step);}
            },
            _=>unreachable!(),
        }
    }
    println!("U31O NATIVE cases=10 observed_cost=true paid_standby=true emergency_guard={EMERGENCY_GUARD}");
}

#[test]
fn u31p_sparse_cost_profiling(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,capital,silent,delay,drift) in [
        ("high_paid",CAPITAL,false,0,false),("low_paid",39000,false,0,false),
        ("initial_insufficient",38600,false,0,false),("medium_silent",42000,true,0,false),
        ("low_delayed",39000,false,450,false),("controlled_shift",CAPITAL,false,0,true)]{
        let a=run_standby_profile(&rows,capital,silent,delay,true,false,drift);
        let b=run_standby_profile(&rows,capital,silent,delay,true,true,drift);
        let prefix=a.results.len().min(b.results.len());
        assert_eq!(a.results[..prefix],b.results[..prefix]);assert_eq!(a.paid,b.paid);
        assert_eq!(a.buyer,b.buyer);assert_eq!(a.receipt,b.receipt);
        println!("U31P CASE name={name} capital={capital} full_tasks={} sparse_tasks={} full_steps={} sparse_steps={} full_final={} sparse_final={} pause_ordinal={} pauses={} resumes={} senses={} sampled={:?} skipped={} censored={} estimate={} at_stop={} reason={:?} common_prefix={prefix} cells={} units={}",
            a.completed,b.completed,a.seller,b.seller,a.final_credit,b.final_credit,b.pause_ordinal,b.pauses,b.resumes,b.senses,b.sample_values,b.skipped,b.censored,b.estimate,b.at_stop,b.reason,b.cells,b.units);
        assert!(b.at_stop>=18000&&b.final_credit>=18000);
        if b.senses>0{assert!(b.min_sense>=18000);}
        match name{
            "high_paid"|"controlled_shift"=>{
                assert_eq!((b.completed,b.pauses,b.resumes),(40,0,0));assert_eq!(a.results,b.results);
                assert_eq!(b.sample_ordinals,vec![1,9,17,25,33]);assert_eq!(b.skipped,35);
                assert!(b.seller<a.seller);
                if drift{assert!(b.sample_values[1].1>b.sample_values[0].1);}
            },
            "low_paid"|"initial_insufficient"=>{
                assert_eq!((b.completed,b.pauses,b.resumes),(40,1,1));
                assert!(b.pause_step<b.fee_step&&b.fee_step<b.resume_step);
                assert_eq!(b.reason,Some(1));assert_eq!(b.snapshot,Some(1));
                if name=="low_paid"{assert!(b.pause_ordinal>=1);}
            },
            "medium_silent"|"low_delayed"=>{
                assert_eq!((b.pauses,b.resumes),(1,0));assert_eq!(b.reason,Some(-3));assert_eq!(b.snapshot,Some(0));
                if name=="medium_silent"{assert_eq!(b.paid,0);}else{assert!(b.stop_step<b.fee_step);}
            },
            _=>unreachable!(),
        }
    }
    println!("U31P NATIVE cases=12 sparse_period={SAMPLE_PERIOD} controlled_shift=true");
}

#[test]
fn u31q_feedback_controlled_sampling(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,capital,silent,delay,drift) in [
        ("high_paid",CAPITAL,false,0,false),("low_paid",39000,false,0,false),
        ("initial_insufficient",38600,false,0,false),("medium_silent",42000,true,0,false),
        ("low_delayed",39000,false,450,false),("controlled_shift",CAPITAL,false,0,true)]{
        let a=run_standby_profile(&rows,capital,silent,delay,true,true,drift);
        let b=run_standby_adaptive(&rows,capital,silent,delay,true,true,drift,true);
        let prefix=a.results.len().min(b.results.len());
        assert_eq!(a.results[..prefix],b.results[..prefix]);assert_eq!(a.paid,b.paid);
        assert_eq!(a.buyer,b.buyer);assert_eq!(a.receipt,b.receipt);
        println!("U31Q CASE name={name} initial={capital} fixed_tasks={} adaptive_tasks={} fixed_steps={} adaptive_steps={} fixed_samples={:?} adaptive_samples={:?} periods={:?} skipped={} censored={} allowance={} pauses={} resumes={} pause_ordinal={} at_stop={} fixed_final={} adaptive_final={} common_prefix={prefix} cells={} units={}",
            a.completed,b.completed,a.seller,b.seller,a.sample_values,b.sample_values,b.periods,b.skipped,b.censored,b.estimate,b.pauses,b.resumes,b.pause_ordinal,b.at_stop,a.final_credit,b.final_credit,b.cells,b.units);
        assert!(b.at_stop>=18000&&b.final_credit>=18000);
        if b.senses>0{assert!(b.min_sense>=18000);}
        match name{
            "high_paid"|"controlled_shift"=>{
                assert_eq!((b.completed,b.pauses,b.resumes),(40,0,0));assert_eq!(a.results,b.results);
                if drift{
                    assert!(b.sample_values[1].1>b.sample_values[0].1);
                    assert_eq!(b.periods[..3],[(1,8),(9,2),(11,16)]);
                }
            },
            "low_paid"|"initial_insufficient"=>{
                assert_eq!((b.completed,b.pauses,b.resumes),(40,1,1));
                assert!(b.pause_step<b.fee_step&&b.fee_step<b.resume_step);
                assert_eq!(b.reason,Some(1));assert_eq!(b.snapshot,Some(1));
            },
            "medium_silent"|"low_delayed"=>{
                assert_eq!((b.pauses,b.resumes),(1,0));assert_eq!(b.reason,Some(-3));assert_eq!(b.snapshot,Some(0));
                if name=="medium_silent"{assert_eq!(b.paid,0);}else{assert!(b.stop_step<b.fee_step);}
            },
            _=>unreachable!(),
        }
    }
    println!("U31Q NATIVE cases=12 feedback_period=true change_limit={CHANGE_LIMIT} fixed_policy_rules=true");
}
