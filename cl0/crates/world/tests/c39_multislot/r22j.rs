// C39-R22j: scarce-inventory reserve/recognition tradeoff.
// R22i native 47474737957, source 40d9333: fixed12 10/10 correct,
// 24089162 paid steps; restart 8/10, 40717118; same-epoch continuation
// 10/10, 24089194. Exact paired status/recipe/labels/hits/scans agreement.
// Each continuation life paid 16 additional instructions. No advantage
// over fixed12 in abundant inventory beyond conditional budget change.
// R22j freezes known early/late memory streams and 12M/16M total
// initial compute; 0/1M/3M reserve settings, common graph and strict caps,
// no credit replenishment. End a life at exhausted inventory, retaining
// incomplete epoch costs. A reserve is soft, does not prevent all exhaustion.
// Track correct recognition separately from exploration and missed tasks.
// This is researcher-selected reserve policy, not evolved or optimized.
// No heldout or strict survival claim. B3/B4 NOT_MET; broad CI remains red.
#[test]
fn c39_r22j_low_inventory_reserve_tradeoff(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];let novel=vec![5,4,0,2,5];
 // Known tasks, deliberately contrasting prior memory and cold start.
 let streams=[vec![easy.clone(),hard.clone(),easy.clone(),novel.clone(),easy.clone(),hard.clone(),easy.clone()],
              vec![hard.clone(),easy.clone(),easy.clone(),novel.clone(),hard.clone(),easy.clone(),easy.clone()]];
 for initial in [12_000_000_u64,16_000_000]{
 for (si,tasks) in streams.iter().enumerate(){
 for reserve in [0_i64,1_000_000,3_000_000]{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // All arms use R22i same-epoch extension. A paid candidate-boundary
  // check also compares actual remaining private compute to a reserve.
  // Recognition precedes enumeration; reserve is not a hard floor.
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
   Op::Branch{test:2,nonzero:1906,zero:2188},
  ]);
  assert_eq!(code.len(),2212);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,8_000_000),(341,1),(342,reserve)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut recognized=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut reserve_crossed=false;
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
   println!("R22J RESULT initial={initial} stream={si} reserve={reserve} reserve_crossed={reserve_crossed} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(340).unwrap(),total-start,initial-total);
   if status==Some(4)&&(exposed>0||reserve_crossed){assert_eq!(stores,0,"aborted candidate must not be retained");}
   if reserve_crossed&&status==Some(4){reserve_yields+=1;}
   if status.is_none(){exhausted=total==initial;break;}
  }
  println!("R22J LIFE initial={initial} stream={si} reserve={reserve} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} recognized={recognized} reserve_yields={reserve_yields} exhausted={exhausted} spent={total} remaining={}",initial-total);
 }
 }
 }
}

