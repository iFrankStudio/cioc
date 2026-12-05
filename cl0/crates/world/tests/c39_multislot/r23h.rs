// C39-R23h: separate service execution from sleep-budget custody.
// R23g native 47511082069 source 8e69696: all four contention cases
// matched expectations. Public pool plus competing draw stranded buyer
// at zero after wake; direct private custody recovered 992 credits.
// Direct custody remains dependent on the same service actor's liveness.
// A separate trustee can return the deposit after service publication
// or a bounded paid polling deadline even when the seller has halted.
// The deadline is a number of charged observations, not wall-clock time.
// No host-mediated wake, refund, scheduling changes, pool refill, or
// guaranteed property rights. Test trustee failure as an explicit negative
// control; honest solvent trustee and a single staged buyer are assumptions.
// This is a resource/liveness gate, not a full C39 service economics run.
#[test]
fn c39_r23h_independent_custody_liveness(){
 for (independent,service_fault,trustee_fault) in [
  (false,false,false),(false,true,false),
  (true,false,false),(true,true,false),(true,false,true),(true,true,true)
 ]{
  let mut w=World::with_strict_capacity(32,64,128);
  let buyer=vec![
   Op::Const{dst:2,value:if independent{3}else{1},next:1},
   Op::SenseOwnCredits{dst:0,next:2},
   Op::Const{dst:1,value:3,next:3},
   Op::Sub{dst:0,lhs:0,rhs:1,next:4},
   Op::TransferCompute{recipient:2,amount:0,next:5},
   Op::Const{dst:3,value:10,next:6},
   Op::Const{dst:1,value:1,next:7},
   Op::Write{address:3,value:1,next:8},
   Op::Halt,
  ];
  let mut seller=vec![
   Op::Const{dst:0,value:20,next:1},
   Op::Const{dst:1,value:1,next:2},
   Op::Sub{dst:0,lhs:0,rhs:1,next:3},
   Op::Branch{test:0,nonzero:2,zero:4},
   Op::Const{dst:3,value:11,next:5},
   Op::Const{dst:2,value:1,next:6},
   Op::Write{address:3,value:2,next:if independent{10}else{7}},
   Op::Const{dst:2,value:2,next:8},
   Op::Const{dst:3,value:996,next:9},
   Op::TransferCompute{recipient:2,amount:3,next:10},
   Op::Halt,
  ];
  if service_fault{seller[4]=Op::Halt;}
  let mut trustee=vec![
   Op::Const{dst:0,value:60,next:1},
   Op::Const{dst:3,value:11,next:2},
   Op::Read{dst:1,address:3,next:3},
   Op::Branch{test:1,nonzero:8,zero:4},
   Op::Const{dst:1,value:1,next:5},
   Op::Sub{dst:0,lhs:0,rhs:1,next:6},
   Op::Branch{test:0,nonzero:2,zero:7},
   Op::Const{dst:1,value:2,next:8},
   Op::Const{dst:3,value:12,next:9},
   Op::Write{address:3,value:1,next:10},
   Op::Const{dst:2,value:2,next:11},
   Op::Const{dst:3,value:996,next:12},
   Op::TransferCompute{recipient:2,amount:3,next:13},
   Op::Halt,
  ];
  if trustee_fault{trustee[8]=Op::Halt;}
  w.load(Process::new(1,seller,2000)).unwrap();
  w.load(Process::new(2,buyer,1000)).unwrap();
  if independent{w.load(Process::new(3,trustee,2000)).unwrap();}
  set(&mut w,11,0);set(&mut w,12,0);
  let initial=3000_u64+if independent{2000}else{0};
  let(mut steps,mut buyer_steps,mut seller_steps,mut trustee_steps)=(0_u64,0_u64,0_u64,0_u64);
  let(mut deposits,mut wakes,mut parked_steps,mut checks)=(0_u64,0_u64,0_u64,0_u64);
  let mut returned_by=None;
  while steps<1024{
   let before=w.process(2).unwrap().credits;
   let recipient=if independent{3}else{1};
   let custodian_before=w.process(recipient).unwrap().credits;
   if !w.step(){break;}
   steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-steps));
   assert_eq!(w.available_compute_pool(),0);
   let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
   match e.process{1=>seller_steps+=1,2=>buyer_steps+=1,3=>trustee_steps+=1,_=>panic!("unknown actor")}
   if before==0&&w.process(2).unwrap().credits==0{assert_ne!(e.process,2);parked_steps+=1;}
   if e.process==3&&e.pc==2{checks+=1;}
   if e.process==2&&e.pc==4{
    assert_eq!(before,996);assert_eq!(w.process(2).unwrap().credits,0);
    assert_eq!(w.process(recipient).unwrap().credits-custodian_before,995);deposits+=1;
   }
   if (e.process==1&&e.pc==9)||(e.process==3&&e.pc==12){
    assert_eq!(e.process,recipient);assert_eq!(before,0);
    assert_eq!(w.process(2).unwrap().credits,996);
    assert_eq!(custodian_before-w.process(recipient).unwrap().credits,997);
    assert!(returned_by.is_none());returned_by=Some(e.process);wakes+=1;
   }
  }
  assert!(steps<1024);assert_eq!(steps,buyer_steps+seller_steps+trustee_steps);
  assert_eq!(deposits,1);assert!(parked_steps>0);
  let recovered=if independent{!trustee_fault}else{!service_fault};
  assert_eq!(wakes,u64::from(recovered));
  assert_eq!(returned_by,if recovered{Some(if independent{3}else{1})}else{None});
  assert_eq!(w.cell(11),Some(i64::from(!service_fault)));
  let receipt=if independent&&!trustee_fault{if service_fault{2}else{1}}else{0};
  assert_eq!(w.cell(12),Some(receipt));
  assert_eq!(w.cell(10),if recovered{Some(1)}else{None});
  assert_eq!(buyer_steps,if recovered{9}else{5});
  assert_eq!(w.process(2).unwrap().credits,if recovered{992}else{0});
  assert_eq!(w.process(2).unwrap().stopped,recovered);
  if independent&&service_fault{assert_eq!(checks,60);}
  if !independent{assert_eq!(checks,0);}
  println!("R23H independent={independent} service_fault={service_fault} trustee_fault={trustee_fault} recovered={recovered} service_status={} receipt={receipt} returned_by={returned_by:?} buyer_steps={buyer_steps} seller_steps={seller_steps} trustee_steps={trustee_steps} checks={checks} parked_steps={parked_steps} steps={steps} buyer={} seller={} trustee={:?}",w.cell(11).unwrap(),w.process(2).unwrap().credits,w.process(1).unwrap().credits,w.process(3).map(|p|p.credits));
 }
}


