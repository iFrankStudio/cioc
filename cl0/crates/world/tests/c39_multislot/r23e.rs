// C39-R23e: demand shift, new knowledge versus cache-only service.
// R23d native 47487569691 source 7eaabad: 1M price 16 correct sales,
// seller +3915985, buyers 16093043 vs independent cold 95928680,
// world 12177058 incl 11990988 pretraining (saves 83751622).
// R23e reuses the one-shot buyer contract, introduces two additional
// previously studied recipes, interleaves them with known demand.
// Both arms prelearn the same two tasks at paid cost. After two records
// cache-only refuses misses; full learner acquires new models.
// Reference cold costs executed natively for all four tasks. For refusals,
// include counterfactual cold solve cost in adjusted buyer/world totals;
// no claim the declined buyer actually performed that solve.
// Fixed prices, scripted demand, external staged arrivals, no autonomous
// pricing or novelty guarantee. B3/B4 NOT_MET; broad CI remains red.
fn r23e_cold_costs()->[u64;4]{
 let streams=[vec![vec![1,4,2,5,1]],vec![vec![5,0,0,4,4]],vec![vec![0,0,0,3,4]],vec![vec![2,5,3,4,3]]];
 let mut costs=[0_u64;4];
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
   println!("R23E COLD stream={si} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} spent={} remaining={} selected={selected:?}",total-start,initial-total);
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
fn c39_r23e_shifted_demand_learning_gate(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let demand=[0_usize,1,2,3,0,1,2,3,0,1,2,3,0,1,2,3];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 for cache_only in [false,true]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // The same paid miss gate runs in both arms. Cache-only is enabled
  // when the second FIFO slot is valid, not by a host task identifier.
  // Before two learned records both arms can acquire knowledge.
  assert_eq!(code.len(),2184);
  code[1736]=Op::Const{dst:3,value:344,next:2184};
  code.extend([
   Op::Read{dst:0,address:3,next:2185},
   Op::Branch{test:0,nonzero:2186,zero:2189},
   Op::Const{dst:3,value:769,next:2187},
   Op::Read{dst:0,address:3,next:2188},
   Op::Branch{test:0,nonzero:1906,zero:2189},
   Op::Const{dst:0,value:0,next:1737},
  ]);
  assert_eq!(code.len(),2190);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let seller_initial=16_000_000_u64;let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,i64::from(cache_only))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  for epoch in 0..customers+2{
   let training=epoch<2;let index=if training{epoch as usize}else{demand[(epoch-2)as usize]};let p=&tasks[index];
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
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{assert_eq!(status,Some(1));set(&mut w,65,0);break;}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);}
   else{
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let cost=buyer_steps-prev_buyer+fee;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R23E SALE cache_only={cache_only} epoch={epoch} target={index} sold={sold} hits={hits} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(pending,0);assert_eq!(sales+refusals,customers);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps);
  assert_eq!(w.available_compute_pool(),customers*buyer_initial-buyer_cost);
  println!("R23E LIFE cache_only={cache_only} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
}

