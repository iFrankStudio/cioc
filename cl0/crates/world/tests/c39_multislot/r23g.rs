// C39-R23g: shared-pool sleep contention and cooperative private custody.
// R23f1 native 47510747355, source f446825: both 16/16 sales; sleeping
// buyer steps 5184 vs polling 3493405, total 15489677 vs 18977791,
// seller net +515491 vs +515614; all 16 buyers benefit vs 14/16 polling.
// Isolate the resource mechanism in a small native 2x2 causal experiment.
// Buyer pays 5 instructions and parks 995 of its 1000 credits either
// in neutral pool or directly with a cooperative service actor. The
// service actor pays a fixed delay and wakes buyer with 1 or 996 credits.
// Third actor attempts an ordinary paid 995-credit draw; no privilege,
// injected credits, scheduler edits or host verdict. The custody arm
// assumes honest and solvent seller, not ownership-enforced escrow.
// No new life-policy or open-ended evolution claim.
#[test]
fn c39_r23g_quiescence_pool_contention(){
 for custody in [false,true]{for competing in [false,true]{
  let mut w=World::with_strict_capacity(32,64,128);
  let buyer=vec![
   Op::Const{dst:2,value:1,next:1},
   Op::SenseOwnCredits{dst:0,next:2},
   Op::Const{dst:1,value:3,next:3},
   Op::Sub{dst:0,lhs:0,rhs:1,next:4},
   if custody{Op::TransferCompute{recipient:2,amount:0,next:5}}else{Op::ReturnCompute{amount:0,next:5}},
   if custody{Op::Const{dst:1,value:1,next:6}}else{Op::TryDrawCompute{amount:0,dst:1,next:6}},
   Op::Const{dst:3,value:10,next:7},
   Op::Write{address:3,value:1,next:8},
   Op::Halt,
  ];
  let seller=vec![
   Op::Const{dst:0,value:20,next:1},
   Op::Const{dst:1,value:1,next:2},
   Op::Sub{dst:0,lhs:0,rhs:1,next:3},
   Op::Branch{test:0,nonzero:2,zero:4},
   Op::Const{dst:2,value:2,next:5},
   Op::Const{dst:3,value:if custody{996}else{1},next:6},
   Op::TransferCompute{recipient:2,amount:3,next:7},
   Op::Halt,
  ];
  let competitor=vec![
   Op::Const{dst:0,value:995,next:1},
   Op::TryDrawCompute{amount:0,dst:1,next:2},
   Op::Branch{test:1,nonzero:3,zero:1},
   Op::Halt,
  ];
  w.load(Process::new(1,seller,2000)).unwrap();
  w.load(Process::new(2,buyer,1000)).unwrap();
  if competing{w.load(Process::new(3,competitor,12)).unwrap();}
  let initial=3000+if competing{12}else{0};
  let(mut steps,mut sleeping_steps,mut parked,mut woke,mut competing_draws)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let mut buyer_draw=None;
  while steps<256{
   let before=w.process(2).unwrap().credits;
   let before_seller=w.process(1).unwrap().credits;
   let pool=w.available_compute_pool();
   if !w.step(){break;}
   steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-steps));
   let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
   if before==0&&e.process!=2&&w.process(2).unwrap().credits==0{sleeping_steps+=1;}
   if e.process==2&&e.pc==4{
    assert_eq!(before,996);assert_eq!(w.process(2).unwrap().credits,0);
    if custody{assert_eq!(w.process(1).unwrap().credits-before_seller,995);assert_eq!(w.available_compute_pool(),pool);}
    else{assert_eq!(w.available_compute_pool()-pool,995);}
    parked+=1;
   }
   if e.process==1&&e.pc==6{
    assert_eq!(before,0);assert_eq!(w.process(2).unwrap().credits,if custody{996}else{1});
    assert_eq!(before_seller-w.process(1).unwrap().credits,if custody{997}else{2});woke+=1;
   }
   if let EventKind::ComputeDrawTried{requested,success,..}=&e.kind{
    assert_eq!(*requested,995);
    if e.process==3&&*success{competing_draws+=1;}
    if e.process==2{assert!(buyer_draw.is_none());buyer_draw=Some(*success);}
   }
  }
  assert!(steps<256);assert_eq!(parked,1);assert_eq!(woke,1);assert!(sleeping_steps>0);
  let stranded=!custody&&competing;
  assert_eq!(competing_draws,u64::from(stranded));
  assert_eq!(buyer_draw,if custody{None}else{Some(!stranded)});
  assert_eq!(w.cell(10),if stranded{None}else{Some(1)});
  assert_eq!(w.process(2).unwrap().credits,if stranded{0}else{992});
  assert_eq!(w.process(2).unwrap().stopped,!stranded);
  assert_eq!(w.available_compute_pool(),0);
  println!("R23G custody={custody} competing={competing} steps={steps} sleeping_steps={sleeping_steps} parked={parked} woke={woke} competing_draws={competing_draws} buyer_draw={buyer_draw:?} stranded={stranded} buyer={} seller={} competitor={:?}",w.process(2).unwrap().credits,w.process(1).unwrap().credits,w.process(3).map(|p|p.credits));
 }}
}


