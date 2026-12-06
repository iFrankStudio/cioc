// C39-R22g: paid self-budgeted provisional yield at a safe enumeration boundary.
// R22f native 47472448174 source dae21f8: 4 known-task paired deltas
// +152524,+220346,-1444,+6022; all outputs and non-dispatch costs match.
// Do not incorporate the mixed-benefit dispatch variant in this experiment.
// Common initial source/paid meter; control branch suppresses the yield
// (both branches continue); active branch permits status4, never status1.
// Each epoch's own-credit measurement is paid; no host-derived cost signal.
// Check only at candidate boundary, so 8M is a soft limit, not a hard bound.
// 4-slot bank retained, same initial inventory, no replenishment. Hard/easy
// alternating known tasks; measure lost hard-task learning as well as progress.
// This is a researcher-designed regulation mechanism, not autonomous invention.
#[test]
fn c39_r22g_paid_budget_yield(){
 let tasks=vec![vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1]];
 for active in [false,true]{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // Epoch entry saves own-credit balance minus 8M in fresh cell339.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2186};
  code.extend([
   Op::Const{dst:1,value:8_000_000,next:2182},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2183},
   Op::Const{dst:3,value:339,next:2184},
   Op::Write{address:3,value:0,next:2185},
   Op::Const{dst:0,value:0,next:497},
   // Candidate emission already paid; do not validate an unfinished candidate.
   Op::SenseOwnCredits{dst:0,next:2187},
   Op::Const{dst:3,value:339,next:2188},
   Op::Read{dst:1,address:3,next:2189},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2190},
   Op::Branch{test:2,nonzero:if active{1906}else{549},zero:549},
  ]);
  assert_eq!(code.len(),2191);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);
   while total-start<32_000_000&&total<CREDIT{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}
    if pc==2098{stores+=1;}
    if pc==2186{checks+=1;}
    if pc==2190 && w.total_compute_inventory().unwrap() < w.cell(339).unwrap() as u64{exposed+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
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
    }else if s==4{yields+=1;}
   }
   println!("R22G RESULT active={active} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",total-start,CREDIT-total);
   if active&&status==Some(4)&&exposed>0{assert_eq!(stores,0,"aborted candidate must not be retained");}
   if status.is_none(){break;}
  }
  println!("R22G LIFE active={active} completed={completed} correct={correct} provisional={yields} spent={total}");
 }
}

