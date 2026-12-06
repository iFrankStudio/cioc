// C39-R22h: failure-driven budget escalation, same-PID persistence.
// R22g native run 47473096855, source 4dcfe26:
// fixed8 yield 2 correct / 2 provisional / 18495141 instructions;
// no-yield 4 correct / 12039201 instructions. Yield discarded work and
// prevented acquisition of reusable memory. R22h tests a paid persistent
// 8M->12M transition triggered only by the actor's own threshold event.
// Compare fixed8, fixed12, adaptive, both early and delayed hard tasks.
// Known diagnostic streams, no holdout; no requirement to beat fixed12.
// No task-specific budget oracle, but two levels and transition are designed.
// B3/B4 NOT_MET. Do not call an escalated fixed rule autonomous invention.
#[test]
fn c39_r22h_failure_driven_budget_escalation(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];
 let streams=[vec![hard.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()],
              vec![easy.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()]];
 for (si,tasks) in streams.iter().enumerate(){
 for mode in 0_i64..3{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // cell340 is persistent paid budget; cell341 enables adaptation.
  // All modes share the same graph. A threshold hit, not task identity,
  // triggers the adaptive write. No observer writes after initialization.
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
   Op::Const{dst:3,value:341,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Branch{test:0,nonzero:2195,zero:1906},
   Op::Const{dst:0,value:12_000_000,next:2196},
   Op::Const{dst:3,value:340,next:2197},
   Op::Write{address:3,value:0,next:1906},
  ]);
  assert_eq!(code.len(),2198);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,if mode==1{12_000_000}else{8_000_000}),(341,i64::from(mode==2))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;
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
     if k==340{assert_eq!(mode,2);assert_eq!(v,12_000_000);budget_writes+=1;}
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
     if errors==0{correct+=1;}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}
     if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22H RESULT stream={si} mode={mode} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(340).unwrap(),total-start,CREDIT-total);
   if status==Some(4)&&exposed>0{assert_eq!(stores,0,"aborted candidate must not be retained");}
   if status.is_none(){break;}
  }
  println!("R22H LIFE stream={si} mode={mode} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} spent={total}");
  if mode!=2{assert_eq!(budget_writes,0);}
 }
 }
}

