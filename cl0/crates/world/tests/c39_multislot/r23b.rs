// C39-R23b: finite-resource service economics under two demand regimes.
// R23a native 47484683907 source fc696ae, zero-price producer exhausted
// after three correct epochs; 2M price completed seven (six correct,
// one outside-domain exception rejected), six paid sales, 12M transfer,
// producer cost 14575773 and final 9424227. Buyer cost 14575773 plus
// transfers; initial buyer 64M, final 37424227. No energy creation.
// R23b reuses exact paid verifier and producer, same initial inventory,
// compares three prices and two fixed demand streams. Distinct recipes
// need not be distinct functions. Count false paid separately from correct
// service and net balances; no assumption of buyer benefit or indefinite
// viability. Price is set by researcher, not negotiated or learned.
// No changes to old gate. B3/B4 NOT_MET; generic CI still red.
#[test]
fn c39_r23b_demand_and_price_economics(){
 // Both streams contain seven requests. Recurring demand repeats
 // two known tasks; changing demand contains seven distinct recipes.
 // These are frozen diagnostic streams, not blind or semantically disjoint.
 let streams=[
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![12],vec![1,4,2,5,1],vec![5,0,0,4,4]],
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3],vec![4,5,4,2,2],vec![4,4,4,4,3],vec![12]]
 ];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 for (si,tasks) in streams.iter().enumerate(){
 for reward in [1_000_000_i64,2_000_000,3_000_000]{
  let mut code=actor();
  // Status is held until the paid buyer acknowledges by clearing cell65.
  // Use same-PID reset after all terminal status values, including 2.
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let producer_initial=12_000_000_u64;let buyer_initial=64_000_000_u64;let initial=producer_initial+buyer_initial;
  w.load(Process::new(1,code,producer_initial)).unwrap();
  let buyer=r23a_buyer(reward);assert_eq!(buyer.len(),179);
  w.load(Process::new(2,buyer,buyer_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut producer_steps,mut buyer_steps,mut sales,mut transferred)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut completed,mut correct,mut wrong,mut rejected)=(0_u64,0_u64,0_u64,0_u64);let mut exhausted=false;let mut accepted=0_u64;let mut false_paid=0_u64;let mut recognition_correct=0_u64;
  'life: for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let start=total;let mut hits=0_u64;
   loop{
    if w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0||total-start>=40_000_000{exhausted=w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0;println!("R23B CENSORED stream={si} reward={reward} epoch={epoch} status={status:?} steps={} producer={} buyer={}",total-start,w.process(1).unwrap().credits,w.process(2).unwrap().credits);break 'life;}
    let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{producer_steps+=1;if ev.pc==1803{hits+=1;}}else{assert_eq!(ev.process,2);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transferred+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if ev.process==1&&k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&k==65{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if ev.process==2&&k==353{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if ev.process==2&&k==65&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1){if errors==0{correct+=1;}else{wrong+=1;}}
     if decision==Some(-1){rejected+=1;}
     if decision==Some(1){accepted+=1;if errors>0{false_paid+=1;}}
     if status==Some(1)&&errors==0&&hits>0{recognition_correct+=1;}
      println!("R23B EPOCH stream={si} reward={reward} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} producer={} buyer={} spent={} selected={selected:?}",w.process(1).unwrap().credits,w.process(2).unwrap().credits,total-start);break;}
    }
   }
  }
  assert_eq!(producer_steps+buyer_steps,total);
  assert_eq!(w.process(1).unwrap().credits,producer_initial+transferred-producer_steps);
  assert_eq!(w.process(2).unwrap().credits,buyer_initial-transferred-buyer_steps);
  println!("R23B LIFE stream={si} reward={reward} accepted={accepted} false_paid={false_paid} recognition_correct={recognition_correct} net_producer={} net_buyer={} net_world={} completed={completed} correct={correct} wrong={wrong} rejected={rejected} exhausted={exhausted} producer_steps={producer_steps} buyer_steps={buyer_steps} paid_sales={sales} transferred={transferred} producer={} buyer={}",transferred as i64-producer_steps as i64,-(transferred as i64)-(buyer_steps as i64),-(total as i64),w.process(1).unwrap().credits,w.process(2).unwrap().credits);
 }
 }
}


