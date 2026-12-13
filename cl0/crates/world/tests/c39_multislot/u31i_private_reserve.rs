//! U31i: retain private compute, bound the paid wait, and continue useful work.
use super::*;
const OWN_TASK:i64=480;const OWN_RESULT:i64=481;const OWN_DONE:i64=482;
const WAITCOUNT:i64=483;const WAITSTATUS:i64=484;
const WAIT_LIMIT:i64=200;const RESERVE_GUARD:i64=20500;
const LAST_PROGRESS:i64=485;const STALL_COUNT:i64=486;const STALL_LIMIT:i64=8;
const FRESH_INPUT:[i64;3]=[12,-5,12];

fn seller_graph(adaptive:bool)->(Vec<Op>,usize){
    let (mut c,e,_)=first_fit_graph(false);
    let (pred,pe,_)=shared_prediction::graph_with_core(true);
    let base=c.len();
    for op in pred{
        c.push(match op{
            Op::Halt=>Op::Halt,
            Op::Const{dst,value,next}=>Op::Const{dst,value:if dst==3&&(100..=114).contains(&value){value+400}else{value},next:base+next},
            Op::Read{dst,address,next}=>Op::Read{dst,address,next:base+next},
            Op::Write{address,value,next}=>Op::Write{address,value,next:base+next},
            Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:base+next},
            Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:base+next},
            Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:base+next},
            Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:base+nonzero,zero:base+zero},
            _=>panic!("unsupported predictor opcode"),
        });
    }
    let halt=emit(&mut c,Op::Halt);
    let done=constant(&mut c,OWN_DONE,1,halt);
    let save=write(&mut c,OWN_RESULT,0,done);
    let result=read(&mut c,512,0,save);
    let b=emit(&mut c,Op::Branch{test:0,nonzero:result,zero:halt});
    let valid=read(&mut c,513,0,b);
    c[base]=Op::Const{dst:3,value:0,next:valid};
    let request=constant(&mut c,OWN_TASK,1,base+pe);
    let mode=constant(&mut c,514,2,request);
    let save=write(&mut c,501,0,mode);
    let model=read(&mut c,LAST,0,save);
    let status=write(&mut c,WAITSTATUS,0,model);
    let timeout=constant(&mut c,WAITSTATUS,-2,model);
    let reserve=constant(&mut c,WAITSTATUS,-3,model);
    let poll=emit(&mut c,Op::Halt);
    let count=inc_limit(&mut c,WAITCOUNT,WAIT_LIMIT,poll,timeout);
    let progress=if adaptive{
        let stalled=constant(&mut c,WAITSTATUS,-4,model);
        let unchanged=inc_limit(&mut c,STALL_COUNT,STALL_LIMIT,count,stalled);
        let reset=constant(&mut c,STALL_COUNT,0,count);
        let changed=write(&mut c,LAST_PROGRESS,0,reset);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:changed,zero:unchanged});
        let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let previous=read(&mut c,LAST_PROGRESS,1,diff);
        read(&mut c,V_PTR,0,previous)
    }else{count};
    let b=emit(&mut c,Op::Branch{test:2,nonzero:reserve,zero:progress});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let limit=emit(&mut c,Op::Const{dst:1,value:RESERVE_GUARD,next:cmp});
    let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:limit});
    let b=emit(&mut c,Op::Branch{test:0,nonzero:status,zero:sense});
    let receipt=read(&mut c,RECEIPT,0,b);
    c[poll]=Op::Const{dst:3,value:0,next:receipt};
    let wake=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:poll});
    let one=emit(&mut c,Op::Const{dst:3,value:1,next:wake});
    let recipient=emit(&mut c,Op::Const{dst:2,value:2,next:one});
    let b=dispatch(&mut c,1,recipient,halt);
    let gate=read(&mut c,OFFER,0,b);
    c[0]=Op::Const{dst:3,value:0,next:gate};
    let mut entry=e;
    for key in [RECEIPT,WAITCOUNT,WAITSTATUS,OWN_TASK,OWN_DONE]{entry=constant(&mut c,key,0,entry);}
    if adaptive{for key in [V_PTR,LAST_PROGRESS,STALL_COUNT]{entry=constant(&mut c,key,0,entry);}}
    (c,entry)
}

fn buyer(silent:bool,delay:i64)->(Vec<Op>,usize){
    let (mut c,e)=buyer_graph();
    if silent{
        let transfers=c.iter().enumerate().filter_map(|(i,op)|matches!(op,Op::TransferCompute{..}).then_some(i)).collect::<Vec<_>>();
        assert_eq!(transfers.len(),1);
        c[transfers[0]]=Op::Halt;
    }
    if delay>0{
        let draws=c.iter().enumerate().filter_map(|(i,op)|matches!(op,Op::DrawCompute{..}).then_some(i)).collect::<Vec<_>>();
        assert_eq!(draws.len(),1);let draw=draws[0];
        let next=match c[draw]{Op::DrawCompute{next,..}=>next,_=>unreachable!()};
        let head=emit(&mut c,Op::Halt);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:head,zero:next});
        c[head]=Op::Sub{dst:2,lhs:2,rhs:1,next:b};
        let one=emit(&mut c,Op::Const{dst:1,value:1,next:head});
        let start=emit(&mut c,Op::Const{dst:2,value:delay,next:one});
        c[draw]=Op::DrawCompute{amount:0,next:start};
    }
    (c,e)
}

#[derive(Default,Debug)]
struct Run{
    seller:u64,buyer:u64,paid:u64,wake:u64,rows:usize,wait:i64,status:i64,
    receipt:Option<i64>,done:bool,task:bool,late_fee:bool,at_done:u64,final_credit:u64,
    status_step:u64,fee_step:u64,nodes:usize,cells:usize,units:usize,
    observed:i64,observations:usize,stall:i64,buyer_ptr:i64,
}
fn run(rows:&[[i64;4]],buyer_rows:&[[i64;4]],capital:u64,silent:bool)->Run{
    run_policy(rows,buyer_rows,capital,silent,false,0)
}
fn run_policy(rows:&[[i64;4]],buyer_rows:&[[i64;4]],capital:u64,silent:bool,adaptive:bool,delay:i64)->Run{
    let (sc,se)=seller_graph(adaptive);let (bc,be)=buyer(silent,delay);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.clone(),capital);p.pc=se;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,rows);install_rows(&mut w,V_BEGIN,buyer_rows);
    let mut r=Run::default();r.nodes=sc.len()+bc.len();
    let mut offered=false;
    loop{
        let before=w.process(1).unwrap().credits;
        let buyer_before=w.process(2).unwrap().credits;
        let pool=w.available_compute_pool();
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        if ev.process==1{
            r.seller+=1;
            assert_eq!(pool,w.available_compute_pool());
            let gain=w.process(2).unwrap().credits.saturating_sub(buyer_before);
            if gain>0{assert!(offered);assert_eq!(gain,1);r.wake+=gain;}
            assert_eq!(w.process(1).unwrap().credits,before-1-gain);
            if let EventKind::CellWritten{key,value}=&ev.kind{
                match *key{
                    OFFER if *value==1=>{assert!(!offered);offered=true;assert_eq!(w.cell(LAST),Some(90));},
                    WAITCOUNT=>{if *value>0{assert_eq!(*value,r.wait+1);}r.wait=*value;assert!(r.wait<=WAIT_LIMIT);},
                    LAST_PROGRESS=>{
                        assert!(adaptive);if *value>0{
                            assert!(*value>r.observed&&*value<=r.buyer_ptr);r.observations+=1;
                        }r.observed=*value;
                    },
                    STALL_COUNT=>{assert!(adaptive);if *value>0{assert_eq!(*value,r.stall+1);}r.stall=*value;assert!(r.stall<=STALL_LIMIT);},
                    WAITSTATUS if *value!=0=>{
                        assert_eq!(r.status,0);r.status=*value;r.status_step=r.seller+r.buyer;
                        match r.status{
                            1=>{assert_eq!(r.receipt,Some(1));assert_eq!(r.paid,KNOWLEDGE_PRICE as u64);},
                            -1=>{assert_eq!(r.receipt,Some(-1));assert_eq!(r.paid,0);},
                            -2=>{assert_eq!(r.wait,WAIT_LIMIT);assert!(r.receipt.is_none());},
                            -3=>{assert!(before<RESERVE_GUARD as u64);assert!(r.receipt.is_none());},
                            -4=>{assert!(adaptive);assert_eq!(r.stall,STALL_LIMIT);assert!(r.receipt.is_none());},
                            _=>panic!("invalid wait status"),
                        }
                    },
                    OWN_TASK if *value==1=>{
                        assert!(!r.task&&r.status!=0);assert_eq!(w.cell(501),Some(90));
                        assert!(!rows.iter().any(|row|row[..3]==FRESH_INPUT));
                        for (i,&v) in FRESH_INPUT.iter().enumerate(){
                            w.intervene(Intervention::SetCell{key:502+i as i64,value:v}).unwrap();
                        }
                        r.task=true;
                    },
                    OWN_RESULT=>{assert!(r.task&&!r.done);assert_eq!(*value,-5);},
                    OWN_DONE if *value==1=>{
                        assert!(r.task&&!r.done);assert_eq!(w.cell(OWN_RESULT),Some(-5));
                        r.done=true;r.at_done=w.process(1).unwrap().credits;
                    },
                    _=>{},
                }
            }
        }else{
            assert_eq!(ev.process,2);r.buyer+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{
                assert_eq!(gain,KNOWLEDGE_PRICE as u64);assert_eq!(r.paid,0);
                assert_eq!(r.rows,27);assert!(r.receipt.is_none());
                r.paid=gain;r.fee_step=r.seller+r.buyer;r.late_fee=r.status!=0;
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==V_PTR{
                    assert_eq!(*value,if r.buyer_ptr==0{V_BEGIN}else{r.buyer_ptr+4});r.buyer_ptr=*value;
                }
                if *key==S_VALID&&*value==1{
                    assert_eq!(w.cell(V_PTR),Some(V_BEGIN+4*r.rows as i64));
                    assert_eq!(w.cell(S_OUT),Some(rows[r.rows][3]));r.rows+=1;
                }
                if *key==RECEIPT{
                    assert!(r.receipt.replace(*value).is_none());assert_eq!(r.rows,27);
                    assert_eq!(r.paid,if *value==1{KNOWLEDGE_PRICE as u64}else{0});
                }
            }
        }
        assert_eq!(w.total_compute_inventory(),Some(capital+CAPITAL-r.seller-r.buyer));
    }
    assert!(offered&&r.task&&r.done);assert_eq!(r.wake,1);
    assert_eq!(w.cell(LAST),Some(90));assert_eq!(w.available_compute_pool(),0);
    r.final_credit=w.process(1).unwrap().credits;
    assert_eq!(r.final_credit,capital+r.paid-r.seller-r.wake);
    assert_eq!(w.process(2).unwrap().credits,CAPITAL+r.wake-r.paid-r.buyer);
    assert!(w.process(1).unwrap().stopped&&w.process(2).unwrap().stopped);
    assert_eq!(w.process(1).unwrap().code.nodes,sc);assert_eq!(w.process(2).unwrap().code.nodes,bc);
    check_rows(&w,BEGIN,rows);check_rows(&w,V_BEGIN,buyer_rows);
    r
}

#[test]
fn u31i_private_reserve_bounded_continuation(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut mismatch=rows.clone();mismatch[26][3]+=1000;
    for (name,capital,reject,silent,status) in [
        ("accepted",CAPITAL,false,false,1),("rejected",CAPITAL,true,false,-1),
        ("silent",CAPITAL,false,true,-2),("reserve_exit",39000,false,false,-3)]{
        let r=run(&rows,if reject{&mismatch}else{&rows},capital,silent);
        assert_eq!(r.status,status);assert_eq!(r.rows,27);
        assert_eq!(r.receipt,if silent{None}else{Some(if reject{-1}else{1})});
        assert_eq!(r.paid,if reject||silent{0}else{KNOWLEDGE_PRICE as u64});
        assert_eq!(r.late_fee,name=="reserve_exit");
        if name=="reserve_exit"{assert!(r.at_done>=20000&&r.at_done<RESERVE_GUARD as u64);assert!(r.fee_step>r.status_step);}
        println!("U31I CASE name={name} capital={capital} status={} rounds={} paid={} late_fee={} seller_steps={} buyer_steps={} at_done={} final_credit={} own_result=-5 nodes={} cells={} units={}",r.status,r.wait,r.paid,r.late_fee,r.seller,r.buyer,r.at_done,r.final_credit,r.nodes,r.cells,r.units);
    }
    println!("U31I NATIVE cases=4 private_reserve=true paid_wait=true bounded_continuation=true");
}

#[test]
fn u31j_progress_conditioned_waiting(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut mismatch=rows.clone();mismatch[26][3]+=1000;
    for (name,capital,reject,silent,delay,expected_fixed,expected_adaptive) in [
        ("accepted",CAPITAL,false,false,0,1,1),
        ("rejected",CAPITAL,true,false,0,-1,-1),
        ("silent",CAPITAL,false,true,0,-2,-4),
        ("reserve_exit",39000,false,false,0,-3,-3),
        ("delayed",CAPITAL,false,false,450,1,-4)]{
        let history=if reject{&mismatch}else{&rows};
        let a=run_policy(&rows,history,capital,silent,false,delay);
        let b=run_policy(&rows,history,capital,silent,true,delay);
        assert_eq!(a.rows,27);assert_eq!(b.rows,27);
        assert_eq!(a.receipt,b.receipt);assert_eq!(a.paid,b.paid);assert_eq!(a.buyer,b.buyer);
        assert!(a.done&&b.done);
        println!("U31J CASE name={name} capital={capital} fixed_status={} adaptive_status={} fixed_rounds={} adaptive_rounds={} progress_observations={} stall={} fixed_steps={} adaptive_steps={} buyer_steps={} paid={} fixed_late={} adaptive_late={} fixed_at_done={} adaptive_at_done={} fixed_final={} adaptive_final={} nodes={} cells={} units={}",
            a.status,b.status,a.wait,b.wait,b.observations,b.stall,a.seller,b.seller,b.buyer,b.paid,a.late_fee,b.late_fee,a.at_done,b.at_done,a.final_credit,b.final_credit,b.nodes,b.cells,b.units);
        assert_eq!(a.status,expected_fixed);assert_eq!(b.status,expected_adaptive);
        if name=="accepted"||name=="rejected"{assert!(b.observations>0&&!b.late_fee);}
        if name=="silent"{assert!(b.seller<a.seller);assert!(b.observations>0);assert_eq!(b.stall,STALL_LIMIT);}
        if name=="reserve_exit"{assert!(b.at_done>=20000&&b.at_done<RESERVE_GUARD as u64);assert!(b.late_fee);}
        if name=="delayed"{assert!(!a.late_fee&&b.late_fee);assert_eq!(b.observations,0);}
    }
    println!("U31J NATIVE cases=10 progress_conditioned=true fixed_thresholds=true trusted_progress=false");
}

#[path="u31k_useful_overlap.rs"]
mod u31k_useful_overlap;
