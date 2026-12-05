// C39-R22e: diagnose the actual R22d first-epoch ceiling failure.
// R22d native run 47365270061 / 145153258202, source 638d537f:
// all 4 arms of stream 0 stopped at 8M; other 8 lives completed 64/64
// epochs, all correct. Stream1 cold/one/four/sham 23860053/17023259/
// 17030805/23735974; stream2 13606673/13611858/13619714/13619714.
// Four slots did not beat one in either completed stream. No fresh target
// selection here: deliberately repeat the exact hard task [5,0,0,4,4].
// 32M observer allowance, same 64M initial inventory, no refills, same
// 2181-node actor and storage cap. 2 same-PID epochs (hard task repeated)
// in cold and four-slot arms. Observer PC counters have no actor visibility.
// Distinguish slow completion from unresolved or a second censoring;
// cost of the first 8M prefix remains included. This is diagnostic,
 // NOT heldout validation or a claim of algorithmic improvement.
#[test]
fn c39_r22e_hard_task_paid_cost_profile(){
 let p=vec![5,0,0,4,4];
 for arm in [0_i64,2]{
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,actor(),CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;
  for epoch in 0..2{
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(&p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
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
     println!("R22E PREFIX arm={arm} epoch={epoch} steps=8000000 next_pc={} scans={scans} labels={} hits={hits}",w.process(1).unwrap().pc,queries.len());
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
    println!("R22E CERT arm={arm} epoch={epoch} compatible={compatible}");
   }
   let mut top:Vec<_>=counts.iter().copied().enumerate().collect();top.sort_by_key(|&(pc,n)|(std::cmp::Reverse(n),pc));top.truncate(20);
   println!("R22E RESULT arm={arm} epoch={epoch} status={status:?} steps={spent} total={total} peak={peak} scans={scans} hits={hits} queries={queries:?} selected={selected:?} inner={inner} outer={outer} top={top:?}");
   println!("R22E PC_COUNTS arm={arm} epoch={epoch} {counts:?}");
   if status.is_none(){break;}
  }
 }
}

