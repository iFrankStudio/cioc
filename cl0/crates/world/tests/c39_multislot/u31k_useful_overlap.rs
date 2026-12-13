//! U31k: compare productive overlap and serial waiting on matched workloads.
use super::*;
const SNAPSHOT:i64=487;const RECONCILED:i64=488;
const STOP_REASON:i64=489;
const COST_EST:i64=490;const COST_SAMPLE:i64=491;const COST_START:i64=492;const COST_CENSORED:i64=493;
const FLOOR:i64=20000;const MARGIN:i64=64;
fn task_input(n:i64)->[i64;3]{
    if n==1{return FRESH_INPUT;}
    let a=100+n;[a,-n,if n%2==0{a}else{a-1}]
}
fn const_write(c:&[Op],key:i64,value:i64)->(usize,usize,usize){
    let hits=c.iter().enumerate().filter_map(|(pc,op)|{
        if let Op::Const{dst:0,value:v,next:a}=op{
            if *v==value{
                if let Op::Const{dst:3,value:k,next:w}=&c[*a]{
                    if *k==key{if let Op::Write{address:3,value:0,next}=&c[*w]{return Some((pc,*w,*next));}}
                }
            }
        }
        None
    }).collect::<Vec<_>>();
    assert_eq!(hits.len(),1,"ambiguous constant write {key}={value}");
    hits[0]
}
fn workload_graph(overlap:bool,tasks:i64,guarded:bool,measured:bool)->(Vec<Op>,usize,Option<usize>,Option<usize>){
    assert!(!guarded||overlap);assert!(!measured||guarded);
    let (mut c,e)=seller_graph(false);
    let (req,_,predict)=const_write(&c,OWN_TASK,1);
    let (done,_,halt)=const_write(&c,OWN_DONE,1);
    assert!(matches!(c[halt],Op::Halt));
    let commit=constant(&mut c,RECONCILED,1,halt);
    let snapshot=write(&mut c,SNAPSHOT,0,commit);
    let reconcile=read(&mut c,RECEIPT,0,snapshot);
    let request=inc(&mut c,OWN_TASK,1,predict);
    let clear=constant(&mut c,513,0,request);
    let (admission,guard_pc)=if guarded{
        let stop=constant(&mut c,STOP_REASON,-3,reconcile);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:stop,zero:clear});
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
        let limit=if measured{
            let add=emit(&mut c,Op::Add{dst:1,lhs:1,rhs:2,next:cmp});
            let floor=emit(&mut c,Op::Const{dst:2,value:FLOOR,next:add});
            let estimate=read(&mut c,COST_EST,1,floor);
            write(&mut c,COST_START,0,estimate)
        }else{emit(&mut c,Op::Const{dst:1,value:RESERVE_GUARD,next:cmp})};
        let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:limit});
        (sense,Some(sense))
    }else{(clear,None)};
    c[req]=Op::Const{dst:3,value:0,next:admission};
    let finish=if guarded{constant(&mut c,STOP_REASON,1,reconcile)}else{reconcile};
    let (advance,sample_pc)=if measured{
        let b=emit(&mut c,Op::Branch{test:2,nonzero:req,zero:finish});
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
        let limit=emit(&mut c,Op::Const{dst:1,value:tasks,next:cmp});
        let post=read(&mut c,OWN_DONE,0,limit);
        let censored=inc(&mut c,COST_CENSORED,1,post);
        let estimate=write(&mut c,COST_EST,0,post);
        let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:estimate});
        let margin=emit(&mut c,Op::Const{dst:1,value:MARGIN,next:add});
        let sample=write(&mut c,COST_SAMPLE,0,margin);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:censored,zero:sample});
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
        let zero=emit(&mut c,Op::Const{dst:1,value:0,next:cmp});
        let diff=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:zero});
        let start=read(&mut c,COST_START,0,diff);
        let sense=emit(&mut c,Op::SenseOwnCredits{dst:1,next:start});
        (inc(&mut c,OWN_DONE,1,sense),Some(sense))
    }else{(inc_limit(&mut c,OWN_DONE,tasks,req,finish),None)};
    c[done]=Op::Const{dst:3,value:0,next:advance};
    if overlap{
        // Reuse the existing model-load continuation after WAITSTATUS.
        let (_,_,model)=const_write(&c,WAITSTATUS,-2);
        let start=constant(&mut c,WAITSTATUS,-5,model);
        let wakes=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::TransferCompute{..}).then_some(i)).collect::<Vec<_>>();
        assert_eq!(wakes.len(),1);
        c[wakes[0]]=Op::TransferCompute{recipient:2,amount:3,next:start};
    }
    let mut entry=constant(&mut c,RECONCILED,0,e);
    if measured{entry=constant(&mut c,COST_CENSORED,0,entry);entry=constant(&mut c,COST_EST,500,entry);}
    (c,entry,guard_pc,sample_pc)
}
#[derive(Default,Debug)]
struct WorkRun{
    seller:u64,buyer:u64,paid:u64,wakes:u64,rows:usize,
    wait:i64,status:i64,receipt:Option<i64>,snapshot:Option<i64>,reconciled:bool,
    requested:i64,completed:i64,results:Vec<i64>,at_done:u64,final_credit:u64,
    first_task:u64,last_task:u64,fee_step:u64,receipt_step:u64,before_fee:i64,
    first_task_seller:u64,last_task_seller:u64,nodes:usize,cells:usize,units:usize,
    stop_reason:Option<i64>,at_stop:u64,stop_step:u64,guards:Vec<u64>,
    allowances:Vec<u64>,samples:Vec<u64>,censored:usize,estimate:u64,
}
fn work_run(rows:&[[i64;4]],buyer_rows:&[[i64;4]],capital:u64,silent:bool,delay:i64,overlap:bool,tasks:i64)->WorkRun{
    work_run_configured(rows,buyer_rows,capital,silent,delay,overlap,tasks,false)
}
fn work_run_configured(rows:&[[i64;4]],buyer_rows:&[[i64;4]],capital:u64,silent:bool,delay:i64,overlap:bool,tasks:i64,guarded:bool)->WorkRun{
    work_run_policy(rows,buyer_rows,capital,silent,delay,overlap,tasks,guarded,false)
}
fn work_run_policy(rows:&[[i64;4]],buyer_rows:&[[i64;4]],capital:u64,silent:bool,delay:i64,overlap:bool,tasks:i64,guarded:bool,measured:bool)->WorkRun{
    let (sc,se,guard_pc,sample_pc)=workload_graph(overlap,tasks,guarded,measured);let (bc,be)=buyer(silent,delay);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.clone(),capital);p.pc=se;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,rows);install_rows(&mut w,V_BEGIN,buyer_rows);
    let mut r=WorkRun::default();r.nodes=sc.len()+bc.len();
    let mut offered=false;let mut last_receipt_read=None;
    let mut current_result=None;
    let mut sample_start:Option<(u64,u64,u64)>=None;
    let mut expected_sample:Option<i64>=None;
    let mut pending_estimate:Option<u64>=None;
    loop{
        let before=w.process(1).unwrap().credits;
        let buyer_before=w.process(2).unwrap().credits;
        let pool=w.available_compute_pool();
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        if ev.process==1{
            r.seller+=1;assert_eq!(pool,w.available_compute_pool());
            if guard_pc==Some(ev.pc){
                assert!(guarded&&r.stop_reason.is_none());assert_eq!(r.requested,r.completed);
                assert_eq!(r.guards.len(),r.completed as usize);
                let balance=w.process(1).unwrap().credits;
                r.guards.push(balance);
                let allowance=if measured{w.cell(COST_EST).unwrap() as u64}else{500};
                r.allowances.push(allowance);
                if measured{assert!(expected_sample.is_none()&&pending_estimate.is_none());sample_start=Some((r.seller,r.paid,balance));}
            }
            if sample_pc==Some(ev.pc){
                assert!(measured&&r.completed==r.requested&&expected_sample.is_none());
                let (start,paid,balance)=sample_start.take().unwrap();
                let spent=r.seller-start;let inflow=r.paid-paid;
                let observed=balance as i64-w.process(1).unwrap().credits as i64;
                assert_eq!(observed,spent as i64-inflow as i64);
                assert!(spent>0&&spent<KNOWLEDGE_PRICE as u64);
                assert_eq!(observed<0,inflow>0);
                expected_sample=Some(observed);
            }
            let gain=w.process(2).unwrap().credits.saturating_sub(buyer_before);
            if gain>0{assert!(offered);assert_eq!(gain,1);r.wakes+=gain;}
            assert_eq!(w.process(1).unwrap().credits,before-1-gain);
            if let EventKind::CellRead{key,..}=&ev.kind{
                if *key==RECEIPT{
                    if overlap{assert!(r.completed==tasks||guarded&&r.stop_reason.is_some());}
                    last_receipt_read=w.cell(RECEIPT);
                }
                assert!(!(V_BEGIN..V_END).contains(key));
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                match *key{
                    OFFER if *value==1=>{assert!(!offered);offered=true;assert_eq!(w.cell(LAST),Some(90));},
                    WAITCOUNT=>{if *value>0{assert!(!overlap);assert_eq!(*value,r.wait+1);}r.wait=*value;assert!(r.wait<=WAIT_LIMIT);},
                    WAITSTATUS if *value!=0=>{
                        assert_eq!(r.status,0);r.status=*value;
                        if overlap{assert_eq!(*value,-5);}else{
                            match *value{
                                1=>{assert_eq!(r.receipt,Some(1));assert_eq!(r.paid,KNOWLEDGE_PRICE as u64);},
                                -1=>{assert_eq!(r.receipt,Some(-1));assert_eq!(r.paid,0);},
                                -2=>assert_eq!(r.wait,WAIT_LIMIT),
                                -3=>assert!(before<RESERVE_GUARD as u64),
                                _=>panic!("invalid wait status"),
                            }
                        }
                    },
                    OWN_TASK if *value>0=>{
                        assert_eq!(*value,r.requested+1);assert_eq!(r.requested,r.completed);assert!(r.status!=0);
                        if guarded{assert!(r.stop_reason.is_none());assert_eq!(r.guards.len(),*value as usize);assert!(*r.guards.last().unwrap()>=FLOOR as u64+*r.allowances.last().unwrap());}
                        assert_eq!(w.cell(501),Some(90));assert_eq!(w.cell(513),Some(0));
                        let input=task_input(*value);
                        assert!(!rows.iter().any(|row|row[..3]==input));
                        for (i,&v) in input.iter().enumerate(){w.intervene(Intervention::SetCell{key:502+i as i64,value:v}).unwrap();}
                        r.requested=*value;assert!(current_result.is_none());
                        if *value==1{r.first_task=r.seller+r.buyer;r.first_task_seller=r.seller;}
                    },
                    OWN_RESULT=>{
                        assert_eq!(r.requested,r.completed+1);assert_eq!(w.cell(513),Some(1));
                        assert!(current_result.replace(*value).is_none());
                        let [a,x,y]=task_input(r.requested);assert_eq!(*value,if a==y{x}else{a});
                    },
                    OWN_DONE if *value>0=>{
                        assert_eq!(*value,r.completed+1);assert_eq!(*value,r.requested);
                        let result=current_result.take().unwrap();assert_eq!(w.cell(OWN_RESULT),Some(result));
                        r.results.push(result);r.completed=*value;
                        if r.paid==0{r.before_fee+=1;}
                        r.last_task=r.seller+r.buyer;r.last_task_seller=r.seller;r.at_done=w.process(1).unwrap().credits;
                    },
                    COST_START=>{assert!(measured);assert_eq!(*value,sample_start.unwrap().2 as i64);},
                    COST_SAMPLE=>{
                        assert!(measured);assert_eq!(expected_sample.take(),Some(*value));assert!(*value>0);
                        r.samples.push(*value as u64);pending_estimate=Some(*value as u64+MARGIN as u64);
                    },
                    COST_EST=>{
                        assert!(measured);
                        if r.estimate==0{assert_eq!(*value,500);}else{assert_eq!(pending_estimate.take(),Some(*value as u64));}
                        r.estimate=*value as u64;
                    },
                    COST_CENSORED=>{
                        assert!(measured);if *value>0{
                            assert!(expected_sample.take().unwrap()<0);assert_eq!(*value,r.censored as i64+1);
                            r.censored+=1;assert_eq!(w.cell(COST_EST),Some(r.estimate as i64));
                        }else{assert_eq!(r.censored,0);}
                    },
                    STOP_REASON=>{
                        assert!(guarded&&r.stop_reason.replace(*value).is_none());assert_eq!(r.requested,r.completed);
                        if *value==1{assert_eq!(r.completed,tasks);}else{
                            assert_eq!(*value,-3);assert!(r.completed<tasks);assert_eq!(r.guards.len(),r.completed as usize+1);
                            assert!(*r.guards.last().unwrap()<FLOOR as u64+*r.allowances.last().unwrap());
                        }
                        r.at_stop=w.process(1).unwrap().credits;r.stop_step=r.seller+r.buyer;
                    },
                    SNAPSHOT=>{
                        assert!(r.completed==tasks||guarded&&r.stop_reason.is_some());assert!(r.snapshot.replace(*value).is_none());
                        assert_eq!(Some(*value),last_receipt_read);
                    },
                    RECONCILED if *value==1=>{assert!(r.snapshot.is_some()&&!r.reconciled);r.reconciled=true;},
                    _=>{},
                }
            }
        }else{
            assert_eq!(ev.process,2);r.buyer+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{
                assert_eq!(gain,KNOWLEDGE_PRICE as u64);assert_eq!(r.paid,0);assert_eq!(r.rows,27);
                assert!(r.receipt.is_none());r.paid=gain;r.fee_step=r.seller+r.buyer;
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==S_VALID&&*value==1{
                    assert_eq!(w.cell(V_PTR),Some(V_BEGIN+4*r.rows as i64));
                    assert_eq!(w.cell(S_OUT),Some(rows[r.rows][3]));r.rows+=1;
                }
                if *key==RECEIPT{
                    assert!(r.receipt.replace(*value).is_none());assert_eq!(r.rows,27);
                    assert_eq!(r.paid,if *value==1{KNOWLEDGE_PRICE as u64}else{0});
                    r.receipt_step=r.seller+r.buyer;
                }
            }
        }
        assert_eq!(w.total_compute_inventory(),Some(capital+CAPITAL-r.seller-r.buyer));
    }
    assert!(offered&&r.reconciled);assert_eq!(r.wakes,1);assert_eq!(r.requested,r.completed);
    if guarded{assert!(r.stop_reason.is_some());assert!(r.completed<=tasks);}else{assert_eq!(r.completed,tasks);}
    assert_eq!(r.results.len(),r.completed as usize);assert!(current_result.is_none());
    if measured{
        assert_eq!(r.samples.len()+r.censored,r.completed as usize);
        assert!(expected_sample.is_none()&&pending_estimate.is_none());
        assert_eq!(sample_start.is_some(),r.stop_reason==Some(-3));
    }
    assert_eq!(w.cell(LAST),Some(90));assert_eq!(w.available_compute_pool(),0);
    r.final_credit=w.process(1).unwrap().credits;
    assert_eq!(r.final_credit,capital+r.paid-r.seller-r.wakes);
    assert_eq!(w.process(2).unwrap().credits,CAPITAL+r.wakes-r.paid-r.buyer);
    assert!(w.process(1).unwrap().stopped&&w.process(2).unwrap().stopped);
    assert_eq!(w.process(1).unwrap().code.nodes,sc);assert_eq!(w.process(2).unwrap().code.nodes,bc);
    check_rows(&w,BEGIN,rows);check_rows(&w,V_BEGIN,buyer_rows);
    r
}
#[test]
fn u31k_useful_work_overlaps_settlement(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut mismatch=rows.clone();mismatch[26][3]+=1000;
    for (name,capital,reject,silent,delay,tasks,snapshot) in [
        ("accepted",CAPITAL,false,false,0,40,1),
        ("rejected",CAPITAL,true,false,0,40,-1),
        ("silent",CAPITAL,false,true,0,40,0),
        ("delayed",CAPITAL,false,false,450,40,1),
        ("low_capital",39000,false,false,0,1,0)]{
        let history=if reject{&mismatch}else{&rows};
        let a=work_run(&rows,history,capital,silent,delay,false,tasks);
        let b=work_run(&rows,history,capital,silent,delay,true,tasks);
        assert_eq!(a.results,b.results);assert_eq!(a.paid,b.paid);assert_eq!(a.buyer,b.buyer);
        assert_eq!(a.receipt,b.receipt);assert_eq!(b.rows,27);
        println!("U31K CASE name={name} tasks={tasks} serial_steps={} overlap_steps={} serial_rounds={} overlap_rounds={} buyer_steps={} paid={} serial_snapshot={:?} overlap_snapshot={:?} final_receipt={:?} first_task={} last_task={} fee_step={} receipt_step={} tasks_before_fee={} at_done={} serial_final={} overlap_final={} nodes={} cells={} units={}",
            a.seller,b.seller,a.wait,b.wait,b.buyer,b.paid,a.snapshot,b.snapshot,b.receipt,b.first_task,b.last_task,b.fee_step,b.receipt_step,b.before_fee,b.at_done,a.final_credit,b.final_credit,b.nodes,b.cells,b.units);
        assert_eq!(b.wait,0);assert_eq!(b.status,-5);assert!(b.seller<a.seller);
        assert!(b.first_task_seller<a.first_task_seller);assert_eq!(b.snapshot,Some(snapshot));
        if name=="accepted"||name=="delayed"{
            assert!(b.first_task<b.fee_step&&b.receipt_step<b.last_task);
            assert!(b.before_fee>0&&b.before_fee<tasks);
        }
        if name=="low_capital"{
            assert!(b.at_done>=20000);assert!(b.last_task<b.fee_step);assert_eq!(b.before_fee,1);
        }
    }
    println!("U31K NATIVE cases=10 matched_workload=true seller_polling_overlap=0 fixed_task_horizon=true");
}

#[test]
fn u31l_resource_conditioned_task_admission(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,capital,silent,fixed_tasks) in [
        ("high_paid",CAPITAL,false,40),("medium_paid",42000,false,40),
        ("medium_silent",42000,true,40),("low_paid",39000,false,1),
        ("insufficient",38600,false,1)]{
        let a=work_run(&rows,&rows,capital,silent,0,true,fixed_tasks);
        let b=work_run_configured(&rows,&rows,capital,silent,0,true,40,true);
        let prefix=a.results.len().min(b.results.len());
        assert_eq!(a.results[..prefix],b.results[..prefix]);
        assert_eq!(a.paid,b.paid);assert_eq!(a.buyer,b.buyer);assert_eq!(a.receipt,b.receipt);
        assert_eq!(b.wait,0);assert_eq!(b.status,-5);assert!(b.at_stop>=20000);
        println!("U31L CASE name={name} capital={capital} fixed_tasks={} guarded_tasks={} reason={:?} guards={} fixed_steps={} guarded_steps={} buyer_steps={} paid={} fixed_final={} guarded_final={} at_stop={} stop_step={} fee_step={} snapshot={:?} common_prefix={prefix} nodes={} cells={} units={}",
            a.completed,b.completed,b.stop_reason,b.guards.len(),a.seller,b.seller,b.buyer,b.paid,a.final_credit,b.final_credit,b.at_stop,b.stop_step,b.fee_step,b.snapshot,b.nodes,b.cells,b.units);
        match name{
            "high_paid"|"medium_paid"=>{
                assert_eq!(b.completed,40);assert_eq!(b.stop_reason,Some(1));assert_eq!(b.snapshot,Some(1));
                assert!(b.fee_step<b.stop_step);assert_eq!(b.results,a.results);
            },
            "medium_silent"=>{
                assert!(b.completed>0&&b.completed<40);assert_eq!(b.stop_reason,Some(-3));
                assert_eq!(b.snapshot,Some(0));assert!(a.final_credit<20000);assert!(b.final_credit>=20000);
            },
            "low_paid"=>{
                assert!(b.completed>=1&&b.completed<40);assert_eq!(b.stop_reason,Some(-3));
                assert_eq!(b.snapshot,Some(0));assert!(b.stop_step<b.fee_step);
            },
            "insufficient"=>{
                assert_eq!(b.completed,0);assert_eq!(b.stop_reason,Some(-3));
                assert_eq!(b.snapshot,Some(0));assert!(b.stop_step<b.fee_step);assert!(b.results.is_empty());
            },
            _=>unreachable!(),
        }
    }
    println!("U31L NATIVE cases=10 native_admission=true fixed_guard={RESERVE_GUARD} horizon=40");
}

#[test]
fn u31m_observed_cost_admission(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,capital,silent) in [
        ("high_paid",CAPITAL,false),("medium_paid",42000,false),
        ("medium_silent",42000,true),("low_paid",39000,false),
        ("insufficient",38600,false)]{
        let a=work_run_configured(&rows,&rows,capital,silent,0,true,40,true);
        let b=work_run_policy(&rows,&rows,capital,silent,0,true,40,true,true);
        let prefix=a.results.len().min(b.results.len());
        assert_eq!(a.results[..prefix],b.results[..prefix]);assert_eq!(a.paid,b.paid);assert_eq!(a.buyer,b.buyer);
        assert_eq!(a.receipt,b.receipt);assert_eq!(b.wait,0);assert!(b.at_stop>=FLOOR as u64);
        println!("U31M CASE name={name} initial={capital} fixed_tasks={} measured_tasks={} fixed_steps={} measured_steps={} sample_count={} censored={} samples={:?} final_estimate={} stop_reason={:?} at_stop={} paid={} fixed_final={} measured_final={} before_fee={} nodes={} cells={} units={}",
            a.completed,b.completed,a.seller,b.seller,b.samples.len(),b.censored,b.samples,b.estimate,b.stop_reason,b.at_stop,b.paid,a.final_credit,b.final_credit,b.before_fee,b.nodes,b.cells,b.units);
        match name{
            "high_paid"|"medium_paid"=>{assert_eq!(b.completed,40);assert_eq!(b.stop_reason,Some(1));assert!(b.samples.len()>0);},
            "medium_silent"=>{assert!(b.completed>0&&b.completed<40);assert_eq!(b.censored,0);assert_eq!(b.stop_reason,Some(-3));},
            "low_paid"=>{assert!(b.completed>a.completed&&b.completed<40);assert_eq!(b.completed,b.before_fee);assert!(b.stop_step<b.fee_step);assert_eq!(b.stop_reason,Some(-3));},
            "insufficient"=>{assert_eq!(b.completed,0);assert_eq!(b.estimate,500);assert_eq!(b.stop_reason,Some(-3));},
            _=>unreachable!(),
        }
    }
    println!("U31M NATIVE cases=10 native_cost_samples=true empirical_margin={MARGIN} floor={FLOOR}");
}

#[path="u31n_standby.rs"]
mod u31n_standby;
