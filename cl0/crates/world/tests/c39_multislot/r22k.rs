// C39-R22k: conditional release of idle reserve after a cold-start yield.
// R22j native 47476179836, source d33ebd4, 12M initial:
// fixed0 both exhausted after 1 correct; fixed1 4/7 and 2/7 correct;
// fixed3 4/7 and 0/7, respectively. Fixed3 cold-first retained 2918335
// credits but no valid memory and no useful output. At 16M fixed0/1
// both 7/7 in both streams, fixed3 6/7 in both.
// R22k uses identical known streams and initial inventories, same node
// count across fixed1/fixed3/adaptive arms. After reserve crossing with
// no valid first memory slot, pay for a single 3M->1M transition and yield;
// allow new tasks to exploit released resources. No task ID, no observer
// budget updates, no free credits. Condition is researcher-designed,
// not an optimal policy or a heldout result. Count correct recognition,
// exhaustion, reserve release and remaining credits separately.
// No requirement of positive outcome. B3/B4 NOT_MET, broad CI red.
#[test]
fn c39_r22k_memory_conditioned_reserve_release(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];let novel=vec![5,4,0,2,5];
 // Known tasks, deliberately contrasting prior memory and cold start.
 let streams=[vec![easy.clone(),hard.clone(),easy.clone(),novel.clone(),easy.clone(),hard.clone(),easy.clone()],
              vec![hard.clone(),easy.clone(),easy.clone(),novel.clone(),hard.clone(),easy.clone(),easy.clone()]];
 for initial in [12_000_000_u64,16_000_000]{
 for (si,tasks) in streams.iter().enumerate(){
 for mode in 0_i64..3{
  let reserve=if mode==0{1_000_000}else{3_000_000};
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // Fixed1/fixed3/adaptive3->1, common graph. When a reserve crossing
  // occurs with no valid bank entry, the actor may release 2M for future
  // exploration. It still yields the present task, without storing it.
  // First slot flag is sufficient here: FIFO starts at slot0 and never
  // invalidates a record except during a completed replacement.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2208},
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
   Op::Const{dst:3,value:342,next:2209},
   Op::Read{dst:1,address:3,next:2210},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2211},
   Op::Branch{test:2,nonzero:2212,zero:2188},
   Op::Const{dst:3,value:343,next:2213},
   Op::Read{dst:0,address:3,next:2214},
   Op::Branch{test:0,nonzero:2215,zero:1906},
   Op::Const{dst:3,value:705,next:2216},
   Op::Read{dst:0,address:3,next:2217},
   Op::Branch{test:0,nonzero:1906,zero:2218},
   Op::Const{dst:3,value:342,next:2219},
   Op::Read{dst:0,address:3,next:2220},
   Op::Const{dst:1,value:3_000_000,next:2221},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2222},
   Op::Branch{test:2,nonzero:1906,zero:2223},
   Op::Const{dst:0,value:1_000_000,next:2224},
   Op::Write{address:3,value:0,next:1906},
  ]);
  assert_eq!(code.len(),2225);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,8_000_000),(341,1),(342,reserve),(343,i64::from(mode==2))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut recognized=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut reserve_writes=0_u64;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let reserve_before=w.cell(342).unwrap();let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut reserve_crossed=false;
   while total-start<32_000_000&&total<initial{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}
    if pc==2098{stores+=1;}
    if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    if pc==2211&&w.process(1).unwrap().registers[2]!=0{reserve_crossed=true;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==342{assert_eq!(mode,2);assert!(reserve_crossed);assert_eq!(w.cell(705).unwrap_or(0),0);assert_eq!(v,1_000_000);reserve_writes+=1;assert_eq!(reserve_writes,1);}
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
     if errors==0{correct+=1;if hits>0{recognized+=1;}}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}
     if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22K RESULT initial={initial} stream={si} mode={mode} reserve_before={reserve_before} reserve_after={} reserve_crossed={reserve_crossed} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(342).unwrap(),w.cell(340).unwrap(),total-start,initial-total);
   if status==Some(4)&&(exposed>0||reserve_crossed){assert_eq!(stores,0,"aborted candidate must not be retained");}
   if reserve_crossed&&status==Some(4){reserve_yields+=1;}
   if status.is_none(){exhausted=total==initial;break;}
  }
  if mode!=2{assert_eq!(reserve_writes,0);}
  println!("R22K LIFE initial={initial} stream={si} mode={mode} reserve_writes={reserve_writes} reserve_final={} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} recognized={recognized} reserve_yields={reserve_yields} exhausted={exhausted} spent={total} remaining={}",w.cell(342).unwrap(),initial-total);
 }
 }
 }
}

