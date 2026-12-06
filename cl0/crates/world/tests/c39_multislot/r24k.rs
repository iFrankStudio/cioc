// C39-R24k: actual customer-funded exploration, not a quote heuristic.
// R24j native job 145698538745: 29 tests passed. Offer-sum policy8
// failed to recover hard capability at persistent 1M offers, and
// transient 5M net +35.807M vs refusal +48.389M and retry +50.792M.
// Observed offers alone neither fund exploration nor guarantee demand.
// R24k returns to R24c cold start, no reserve, initial seller 6M.
// Same hard-first demand order, hard reward 6M, easy/other reward 1M.
// First hard buyer makes 0/2M/5M upfront actual native transfer;
// pays remaining reward only on verified result. Total successful price
// identical across arms; no new compute; all buyer endowments identical.
// Easy-first without advance is diagnostic reference only, not an
// additional matched treatment. Upfront paid even on failure and
// separately accounted as lost advance. All remaining buyer deposit
// can strand on seller exhaustion; inventory lock not burned compute.
// No refunds, trust guarantees, autonomous lending or seller selection;
// cooperative externally scripted financing, not general ROI learning.
// R24k is a resource exchange mechanism test, not B3/B4 attainment.
// Generic CI manifest remains red.
#[test]
fn c39_r24k_customer_financed_cold_start(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let sleeping=true;
 for seller_initial in [6_000_000_u64]{
 for (stream,demand) in streams.iter().enumerate(){
 for advance in [0_i64,2_000_000,5_000_000]{
 if stream==0&&advance!=0{continue;}
 let policy=0_i64;
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let mut reserve_activations=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;let mut advances=0_u64;let mut lost_advances=0_u64;
  'life:
  for epoch in 0..customers{
   let training=false;let index=demand[epoch as usize];let p=&tasks[index];
   let reward=if index==1{6_000_000_i64}else{1_000_000};
   let upfront=if epoch==0&&index==1{advance}else{0};
   let final_fee=reward-upfront;
   let deposit=buyer_initial-upfront as u64-8;
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch+2; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(final_fee);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
          // Four identical paid nodes in every arm, including zero transfer.
     customer.code.nodes.extend([
      Op::Const{dst:2,value:1,next:186},
      Op::Const{dst:3,value:upfront,next:187},
      Op::TransferCompute{recipient:2,amount:3,next:188},
      Op::Const{dst:0,value:0,next:180},
     ]);
     customer.pc=185;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_advances=advances;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     assert_eq!(sales,prev_sales,"censored before payment in these frozen cases");
     attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];
     let paid_advance=advances-prev_advances;
     lost_advances+=paid_advance;
     buyer_cost+=buyer_steps-prev_buyer+paid_advance-(wakes-prev_wakes);
     println!("R24K CENSORED stream={stream} initial={seller_initial} advance={advance} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}
     if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,deposit);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),deposit);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;
     if ev.pc==187{assert_eq!(gain,upfront as u64);advances+=gain;transfers+=gain;}
     else if gain>0{assert_eq!(gain,final_fee as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==345{assert_eq!(policy,2);assert!(!training);assert!(transfers>0);assert_eq!(*v,1_000_000);reserve_activations+=1;assert_eq!(reserve_activations,1);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("R24K TRAIN_REFUSED stream={stream} initial={seller_initial} advance={advance} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    assert_eq!(advances-prev_advances,upfront as u64);
    let fee=upfront as u64+if sold{final_fee as u64}else{0};
    if !sold{lost_advances+=upfront as u64;}
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R24K SALE stream={stream} initial={seller_initial} advance={advance} epoch={epoch} target={index} sold={sold} hits={hits} upfront={upfront} final_fee={final_fee} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sunk,0);assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  let unserved=customers-attempted;
  let unarrived_reference=demand.iter().skip(attempted as usize).map(|&i|cold[i]).sum::<u64>();
  let full_reference=demand.iter().map(|&i|cold[i]).sum::<u64>();
  assert_eq!(reference+unarrived_reference,full_reference);
  assert_eq!(buyer_cost,buyer_steps+transfers-wakes);
  // The stranded deposit is an inventory lock, not burned compute.
  // Do not treat the counterfactual fallback as actual completed work.
  let full_fallback=fallback+unarrived_reference;
  println!("R24K FULL stream={stream} initial={seller_initial} advance={advance} unserved={unserved} full_reference={full_reference} full_fallback={full_fallback} full_adjusted_world_saving={} pool={} ",full_reference as i64-total as i64-full_fallback as i64,w.available_compute_pool());
  println!("R24K LIFE stream={stream} initial={seller_initial} advance={advance} attempted={attempted} stranded={stranded} reserve_yields={reserve_yields} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} advances={advances} lost_advances={lost_advances} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
 }
}

