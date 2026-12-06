// R23d: distinct one-shot buyers; seller pays learning before demand.
// R23c native 47486079933: same-capability recurring buyer self-production
// 14575770 vs purchase 32575773; changing 21017838 vs 39017850.
// Same buyer's repeat purchase is economically dominated.
// Each arriving buyer has a finite pre-budgeted external endowment;
// aggregate inventory includes not-yet-arrived buyers. Native Halt reclaims
// unused credit to neutral pool, which is never drawn. No host replenishment
// of the continuing seller. Cold reference actually executes solver+verifier
// separately for each target; comparison assumes independent one-shot needs,
// not buyers who could share or retain a recipe. Fixed known tasks/prices.
fn r23d_cold_costs()->[u64;2]{
 let streams=[vec![vec![1,4,2,5,1]],vec![vec![5,0,0,4,4]]];
 let mut costs=[0_u64;2];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];

 for (si,tasks) in streams.iter().enumerate(){
  let mut code=actor();let offset=code.len();assert_eq!(offset,2181);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:offset};}
  let verify=r23a_buyer(0);assert_eq!(verify.len(),179);
  for (i,op) in verify.into_iter().enumerate(){
   let relocated=match op{
    Op::Const{dst,value,next}=>Op::Const{dst,value,next:next+offset},
    Op::Read{dst,address,next}=>Op::Read{dst,address,next:next+offset},
    Op::Write{address,value,next}=>Op::Write{address,value,next:if i==178{496}else{next+offset}},
    Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:next+offset},
    Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:next+offset},
    Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:next+offset},
    Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:nonzero+offset,zero:zero+offset},
    Op::TransferCompute{next,..}=>Op::Const{dst:3,value:0,next:next+offset},
    _=>panic!("unexpected verifier opcode"),
   };code.push(relocated);
  }
  assert_eq!(code.len(),2360);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let initial=64_000_000_u64;w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut solver_steps,mut verification_steps,mut completed,mut correct,mut rejected,mut false_accepted)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let start=total;let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let mut hits=0_u64;
   while total<initial&&total-start<32_000_000{
    let pc=w.process(1).unwrap().pc;if pc==1803{hits+=1;}
    if pc<offset{solver_steps+=1;}else{verification_steps+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65&&pc<offset{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if k==353&&pc>=offset{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if k==65&&pc>=offset&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1)&&errors==0&&decision==Some(1){correct+=1;}
     if decision==Some(-1){rejected+=1;}
     if decision==Some(1)&&errors>0{false_accepted+=1;}break;}
    }
   }
   println!("R23D COLD stream={si} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} spent={} remaining={} selected={selected:?}",total-start,initial-total);
   assert_eq!(completed,epoch as u64+1);
  }
  assert_eq!(total,solver_steps+verification_steps);
  assert_eq!(w.process(1).unwrap().credits,initial-total);
  assert_eq!((completed,correct,rejected,false_accepted),(1,1,0,0));
  costs[si]=total;
 }
 costs
}

#[test]
fn c39_r23d_amortized_one_shot_service(){
 let cold=r23d_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 for reward in [500_000_i64,1_000_000]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let seller_initial=16_000_000_u64;let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  for epoch in 0..customers+2{
   let index=(epoch%2)as usize;let p=&tasks[index];let training=epoch<2;
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   if !training{let mut buyer=r23a_buyer(reward);buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);w.load(Process::new(id,buyer,buyer_initial)).unwrap();pending-=buyer_initial;}
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let prev_buyer=buyer_steps;let prev_sales=sales;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    assert!(total-start<32_000_000);assert!(w.process(1).unwrap().credits>0);let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{seller_steps+=1;if ev.pc==1803{hits+=1;}}else{assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert_eq!(*v,1);
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);
      if training{set(&mut w,65,0);break;}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,1);}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert_eq!(decision,Some(1));assert_eq!(w.cell(65),Some(0));break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);}
   else{
    assert_eq!(sales-prev_sales,1);assert_eq!(hits,1);assert_eq!(errors,0);correct_sales+=1;
    let cost=buyer_steps-prev_buyer+reward as u64;assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];if cost<cold[index]{positive_customers+=1;}
    println!("R23D SALE reward={reward} epoch={epoch} target={index} cold={} buyer_cost={cost} seller_remaining={} seller_net={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits,w.process(1).unwrap().credits as i64-seller_initial as i64);
   }
  }
  assert_eq!(pending,0);assert_eq!(sales,customers);assert_eq!(correct_sales,customers);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps);
  assert_eq!(w.available_compute_pool(),customers*buyer_initial-buyer_cost);
  println!("R23D LIFE reward={reward} cold={cold:?} sales={sales} correct_sales={correct_sales} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} buyer_saving={} positive_customers={positive_customers} world_spent={total} world_saving={}",transfers as i64-seller_steps as i64,reference as i64-buyer_cost as i64,reference as i64-total as i64);
 }
}

