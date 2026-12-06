// C39-R22i: continuation instead of abandoning already-paid search.
// R22h native 47474441530, source 1ed138d: fixed8 5/10 correct,
// 45315692 steps; fixed12 10/10, 24089162; adaptive 8/10, 40717108.
// Both adaptive lives performed exactly one persistent 8M->12M write.
// R22i holds the known early/late streams, 64M initial credits, capacities,
// actor search/certification and memory protocol fixed. Compare fixed12,
// next-epoch escalation and within-epoch extension. Same graph across arms.
// Exact outcome trace agreement fixed12 vs resume is required here;
// no requirement to save instructions vs fixed12. The continuation rule
// and allowed levels are researcher-designed, no claim of self-invention.
// No task-specific oracle or host edits to budget after initialization.
// If 12M is exceeded, all modes yield; no claim of a strict reserve floor.
// B3/B4 NOT_MET; generic focused CI was still red at R22h.
#[test]
fn c39_r22i_same_epoch_budget_continuation(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];
 let streams=[vec![hard.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()],
              vec![easy.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()]];
 for (si,tasks) in streams.iter().enumerate(){
 let mut paired=Vec::new();
 for mode in 0_i64..3{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // Modes 0=fixed12, 1=escalate and abandon, 2=escalate and continue.
  // The two escalation modes change the same persistent budget cell only
  // after a paid threshold check. If already 12M, all modes yield.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2188},
   Op::Const{dst:3,value:339,next:2189},
   Op::Read{dst:1,address:3,next:2190},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2191},
   Op::Branch{test:2,nonzero:2192,zero:549},
   Op::Const{dst:3,value:340,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Const{dst:1,value:8_000_000,next:2195},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2196},
   Op::Branch{test:2,nonzero:1906,zero:2197},
   Op::Const{dst:0,value:12_000_000,next:2198},
   Op::Const{dst:3,value:340,next:2199},
   Op::Write{address:3,value:0,next:2200},
   Op::Const{dst:3,value:341,next:2201},
   Op::Read{dst:0,address:3,next:2202},
   Op::Branch{test:0,nonzero:2203,zero:1906},
   // Extend the original epoch's threshold by exactly 4M. Neither
   // candidate index nor query ledger nor validated memory is reset.
   Op::Const{dst:3,value:339,next:2204},
   Op::Read{dst:0,address:3,next:2205},
   Op::Const{dst:1,value:4_000_000,next:2206},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2207},
   Op::Write{address:3,value:0,next:549},
  ]);
  assert_eq!(code.len(),2208);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,if mode==0{12_000_000}else{8_000_000}),(341,i64::from(mode==2))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut outcomes=Vec::new();
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);
   while total-start<32_000_000&&total<CREDIT{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}
    if pc==2098{stores+=1;}
    if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_ne!(mode,0);assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if hits==0{assert_eq!(scans,3739);}
     if errors==0{correct+=1;}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}
     if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22I RESULT stream={si} mode={mode} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(340).unwrap(),total-start,CREDIT-total);
   if status==Some(4)&&exposed>0{assert_eq!(stores,0,"aborted candidate must not be retained");}
   outcomes.push((status,scans,hits,queries,selected,errors));
   if status.is_none(){break;}
  }
  println!("R22I LIFE stream={si} mode={mode} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} spent={total}");
  if mode==0{assert_eq!(budget_writes,0);}
  paired.push((outcomes,total,correct,yields));
 }
 assert_eq!(paired.len(),3);
 assert_eq!(paired[0].0,paired[2].0,"same-epoch continuation outcome drift stream {si}");
 println!("R22I PAIRED stream={si} fixed={} restart={} resume={} correct={:?}",paired[0].1,paired[1].1,paired[2].1,[paired[0].2,paired[1].2,paired[2].2]);
 }
}

