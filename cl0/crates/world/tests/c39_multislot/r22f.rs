// C39-R22f — researcher-authored dispatch-only optimization, not self-edit.
// R22e native run 47471848394 (source 3ba8952): cold first 10157453 steps;
// PC985..1283=7802424 (76.82%); PC1017..1177=6584968.
// 200 compatible recipes, zero inner/outer errors. Four-slot first 10157784,
// repeat 4979, 1 hit. R22f uses same 2181 nodes and strict world capacities,
// identical enumeration/queries/certification, compares cold original versus
// changed dispatch only. No requirement of net savings: report negative cases.
// Known tasks chosen for diagnostic cost diversity, not generalization.
// Prior broad CI failures remain unresolved. B3/B4 NOT_MET.
#[test]
fn c39_r22f_paid_symbolic_dispatch_control(){
 // Same known hard task and three already executed R22d tasks. No heldout claim.
 let tasks=vec![vec![5,0,0,4,4],vec![2,5,1,4,5],vec![1,4,2,5,1],vec![5,4,0,2,5]];
 for (ti,p) in tasks.iter().enumerate(){
 let mut paired=Vec::new();
 for variant in [false,true]{
  let arm=0_i64;
  let mut w=World::with_strict_capacity(768,2304,3072);
  let mut code=actor();
  if variant {
   // PC1042 puts a valid grammar opcode in r3. r0=a,r1=x,r2 scratch.
   // Branch on d<4, then exact cases. All six handlers and continuation unchanged.
   code[1043]=Op::Const{dst:2,value:4,next:1044};
   code[1044]=Op::LessThan{dst:2,lhs:3,rhs:2,next:1045};
   code[1045]=Op::Branch{test:2,nonzero:1046,zero:1052};
   code[1046]=Op::Branch{test:3,nonzero:1047,zero:1055};
   code[1047]=Op::Const{dst:2,value:1,next:1048};
   code[1048]=Op::Sub{dst:3,lhs:3,rhs:2,next:1049};
   code[1049]=Op::Branch{test:3,nonzero:1050,zero:1056};
   code[1050]=Op::Sub{dst:3,lhs:3,rhs:2,next:1051};
   code[1051]=Op::Branch{test:3,nonzero:1060,zero:1057};
   code[1052]=Op::Const{dst:2,value:4,next:1053};
   code[1053]=Op::Sub{dst:3,lhs:3,rhs:2,next:1054};
   code[1054]=Op::Branch{test:3,nonzero:1064,zero:1063};
  }
  assert_eq!(code.len(),2181);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;
  for epoch in 0..1{
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let start=total;let mut counts=vec![0_u64;2181];let mut queries=Vec::new();let mut scans=0_u64;let mut hits=0_u64;let mut status=None;let mut peak=w.occupied_units();
   while total-start<32_000_000 && total<CREDIT{
    let pc=w.process(1).unwrap().pc as usize;
    counts[pc]+=1;if pc==1803{hits+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));peak=peak.max(w.occupied_units());
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(&p,input));queries.push(input);peak=peak.max(w.occupied_units());}
     if k==65{status=Some(v);break;}
    }
    if total-start==8_000_000{
     println!("R22F PREFIX task={ti} variant={variant} epoch={epoch} steps=8000000 next_pc={} scans={scans} labels={} hits={hits}",w.process(1).unwrap().pc,queries.len());
    }
   }
   let spent=total-start;assert_eq!(counts.iter().sum::<u64>(),spent);
   let mut selected=Vec::new();let(mut inner,mut outer)=(0_u64,0_u64);
   if status==Some(1){
    selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
    assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(&p,*v)));
    for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{
     if eval(&selected,[a,x,y])!=target(&p,[a,x,y]){if a.abs().max(x.abs()).max(y.abs())<=9{inner+=1;}else{outer+=1;}}
    }}}
    let mut compatible=0_u64;
    for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){
     let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();
     if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}
     if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(&p,*v)){continue;}
     compatible+=1;
     for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}
    }}
    println!("R22F CERT task={ti} variant={variant} epoch={epoch} compatible={compatible}");
   }
   let mut top:Vec<_>=counts.iter().copied().enumerate().collect();top.sort_by_key(|&(pc,n)|(std::cmp::Reverse(n),pc));top.truncate(20);
   println!("R22F RESULT task={ti} variant={variant} epoch={epoch} status={status:?} steps={spent} total={total} peak={peak} scans={scans} hits={hits} queries={queries:?} selected={selected:?} inner={inner} outer={outer} top={top:?}");
   let dispatch:u64=counts[1043..1055].iter().sum();
   let outside=spent-dispatch;
   println!("R22F COST task={ti} variant={variant} dispatch={dispatch} outside={outside}");
   paired.push((status,scans,hits,queries,selected,inner,outer,spent,dispatch,outside));
   if status.is_none(){break;}
  }
 }
 assert_eq!(paired.len(),2);
 let a=&paired[0];let b=&paired[1];
 assert_eq!((&a.0,a.1,a.2,&a.3,&a.4,a.5,a.6),(&b.0,b.1,b.2,&b.3,&b.4,b.5,b.6),"output drift task {ti}");
 assert_eq!(a.9,b.9,"non-dispatch cost drift task {ti}");
 assert_eq!(a.0,Some(1));
 println!("R22F PAIRED task={ti} base={} variant={} delta={}",a.7,b.7,a.7 as i64-b.7 as i64);
 }
}


