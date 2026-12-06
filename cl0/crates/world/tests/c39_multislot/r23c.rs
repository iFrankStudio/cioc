// C39-R23c: opportunity cost of purchase versus self-production.
// R23b native 47485015757, source a7b95f8. Price 3M: repeated demand
// producer net +3424227, buyer net -32575773; changing demand producer
// net -3017850, buyer net -39017850. Both six correct, one rejected.
// Buyers pay for polling as well as transfers. To measure a concrete
// alternative, give a single actor the buyer's 64M initial endowment,
// the same producer algorithm and four-slot bank, and exactly the
// buyer's paid three-label verifier. No external award, no free verdict,
// no second actor, and the same strict world storage/node caps.
// The solo verifier has all original instructions except a no-transfer
// instruction in place of the purchase, and returns directly to entry.
// Compare actual native paid steps to R23b's completed 3M-price lives.
// Not a claim that all buyers could already construct a producer.
// No host scheduling change; known tasks, no new generalization claim.
#[test]
fn c39_r23c_buyer_self_production_counterfactual(){
 let streams=[
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![12],vec![1,4,2,5,1],vec![5,0,0,4,4]],
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3],vec![4,5,4,2,2],vec![4,4,4,4,3],vec![12]]
 ];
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
   println!("R23C EPOCH stream={si} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} spent={} remaining={} selected={selected:?}",total-start,initial-total);
   assert_eq!(completed,epoch as u64+1);
  }
  assert_eq!(total,solver_steps+verification_steps);
  assert_eq!(w.process(1).unwrap().credits,initial-total);
  let exchange_buyer=[32_575_773_i64,39_017_850][si];
  let exchange_world=[29_151_546_i64,42_035_700][si];
  println!("R23C LIFE stream={si} completed={completed} correct={correct} rejected={rejected} false_accepted={false_accepted} solver_steps={solver_steps} verification_steps={verification_steps} solo_spent={total} prior_buyer_cost={exchange_buyer} prior_world_cost={exchange_world} buyer_saving={} world_saving={}",exchange_buyer-total as i64,exchange_world-total as i64);
  assert_eq!((completed,correct,rejected,false_accepted),(7,6,1,0));
 }
}

