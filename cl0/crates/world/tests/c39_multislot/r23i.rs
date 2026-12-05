// C39-R23i: split custody and partial-refund recovery under fail-stop faults.
// R23h native 47511655972 source 0ea30a5: independent trustee recovered
// after seller halt (60 paid checks), but trustee halt stranded the buyer.
// Three equal shares, all debited by native transfers from the same buyer.
// Every live custodian returns its share after its own charged delay.
// Fault mask freezes all eight possible fail-stop combinations in advance.
// Buyer uses actual credit sensing, not a host recovery verdict. A bounded
// local work episode requires 500 credits; one returned share permits
// a lower-cost response but not that work. Two shares suffice.
// Compare single custody with split custody at matched total endowment.
// Extra trustee instruction/storage costs are counted. No promise of
// protection against dishonest trustees, no autonomous custody discovery.
#[test]
fn c39_r23i_split_custody_partial_recovery(){
 for split in [false,true]{for mask in 0_u32..8{
  let mut w=World::with_strict_capacity(32,64,192);
  // Initial credit 910: nine instructions before sleep, 901 held.
  // In both arms run exactly the same deposit sequence.
  // Split: 300+300+301; single: 0+0+901 to last custodian.
  let buyer=vec![
   Op::Const{dst:2,value:2,next:1},
   Op::Const{dst:0,value:if split{300}else{0},next:2},
   Op::TransferCompute{recipient:2,amount:0,next:3},
   Op::Const{dst:2,value:3,next:4},
   Op::TransferCompute{recipient:2,amount:0,next:5},
   Op::Const{dst:2,value:4,next:6},
   Op::Const{dst:0,value:if split{301}else{901},next:7},
   Op::Const{dst:1,value:0,next:8},
   Op::TransferCompute{recipient:2,amount:0,next:9},
   // Paid wake/recovery marker, then allow other refunds to arrive.
   // Wait for 20 charged iterations before evaluating real balance.
   Op::Const{dst:0,value:20,next:10},
   Op::Const{dst:1,value:1,next:11},
   Op::Sub{dst:0,lhs:0,rhs:1,next:12},
   Op::Branch{test:0,nonzero:11,zero:13},
   Op::SenseOwnCredits{dst:0,next:14},
   Op::Const{dst:1,value:500,next:15},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:16},
   Op::Branch{test:2,nonzero:17,zero:20},
   Op::Const{dst:3,value:10,next:18},
   Op::Const{dst:1,value:1,next:19},
   Op::Write{address:3,value:1,next:26},
   Op::Const{dst:3,value:10,next:21},
   Op::Const{dst:1,value:2,next:22},
   Op::Write{address:3,value:1,next:23},
   // A real additional 400 instructions, not a simulated workload.
   Op::Const{dst:0,value:199,next:24},
   Op::Sub{dst:0,lhs:0,rhs:2,next:25},
   Op::Branch{test:0,nonzero:24,zero:26},
   Op::Halt,
  ];
  // At the full-work branch register 2 is zero. Set it to one
  // for the paid countdown, leaving the earlier comparison unchanged.
  let mut buyer=buyer;
  buyer[23]=Op::Const{dst:0,value:199,next:27};
  buyer.push(Op::Const{dst:2,value:1,next:24});
  w.load(Process::new(1,buyer,910)).unwrap();
  for i in 0..3{
   let quantity=if split{if i==2{301}else{300}}else{if i==2{901}else{0}};
   let mut trustee=vec![
    Op::Const{dst:0,value:20+i as i64,next:1},
    Op::Const{dst:1,value:1,next:2},
    Op::Sub{dst:0,lhs:0,rhs:1,next:3},
    Op::Branch{test:0,nonzero:2,zero:4},
    Op::Const{dst:2,value:1,next:5},
    Op::Const{dst:3,value:quantity,next:6},
    Op::TransferCompute{recipient:2,amount:3,next:7},
    Op::Halt,
   ];
   if mask&(1<<i)!=0{trustee[4]=Op::Halt;}
   w.load(Process::new(2+i as u64,trustee,200)).unwrap();
  }
  let initial=1510_u64;
  let(mut steps,mut buyer_steps,mut deposited,mut refunded,mut wakes,mut parked_steps)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);
  let mut sensed=None;
  while steps<1024{
   let before=w.process(1).unwrap().credits;
   if !w.step(){break;}
   steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-steps));assert_eq!(w.available_compute_pool(),0);
   let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
   let after=w.process(1).unwrap().credits;
   if e.process==1{
    buyer_steps+=1;
    if [2,4,8].contains(&e.pc){deposited+=before-after-1;}
    if e.pc==8{assert_eq!(after,0);}
    if e.pc==13{sensed=Some(after);}
   }else{
    if before==0&&after==0{parked_steps+=1;}
    if after>before{
     assert_eq!(e.pc,6);refunded+=after-before;
     if before==0{wakes+=1;}
    }
   }
  }
  assert!(steps<1024);assert_eq!(deposited,901);
  let expected=if split{(0..3).filter(|i|mask&(1<<i)==0).map(|i|if i==2{301}else{300}).sum::<u64>()}else{if mask&4==0{901}else{0}};
  assert_eq!(refunded,expected);assert_eq!(wakes,u64::from(expected>0));assert!(parked_steps>0);
  let outcome=if expected==0{None}else if expected>=600{Some(2)}else{Some(1)};
  assert_eq!(w.cell(10),outcome);
  assert_eq!(w.process(1).unwrap().stopped,expected>0);
  assert_eq!(w.process(1).unwrap().credits,910+refunded-deposited-buyer_steps);
  if outcome==Some(2){assert!(sensed.unwrap()>=500);assert!(buyer_steps>=400);}
  if outcome==Some(1){assert!(sensed.unwrap()<500);}
  println!("R23I split={split} mask={mask:03b} deposited={deposited} refunded={refunded} wakes={wakes} parked_steps={parked_steps} sensed={sensed:?} outcome={outcome:?} buyer_steps={buyer_steps} world_steps={steps} remaining={}",w.process(1).unwrap().credits);
 }}
}

