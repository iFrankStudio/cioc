// C39-R22d: prospective unchanged-actor capacity/novelty stress.
// Frozen here before execution; 3 schedules x 4 arms x up to 8 epochs.
// No cost-dependent target selection; exact historical R22c syntax excluded,
// not global semantic novelty. Same grammar, training, resource cap and actor.
// Record ceiling failures and stop that same PID life; no replenishment or
// resampling. Compare only common completed epochs, report censoring explicitly.
// Not a test of B3/B4, disk recovery or adaptive eviction. Active/sham matching
// is a mechanism check, not an assertion of positive economic outcome.
// R22c native run 47360287710: 160 epochs; aggregate cold/one/four/sham
// 96214850/68690738/52018183/79410389 paid steps; four correct 36/40,
// wrong 2/40, unresolved 2/40; 34.49% cheaper than four-sham.
// Historical stream selection conditioned on feasibility; broad CI failed.
// R22d intentionally does not preflight and does not demand all lives finish.
#[test]
fn c39_r22d_prospective_multislot_stress(){
 let mut candidates=Vec::new();for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let p:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if p.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){candidates.push(p)}}}assert_eq!(candidates.len(),3739);
 // Prospective sequence generation, before any world runs. No preflight or replacement.
 let historical:Vec<Vec<i64>>=vec![vec![0,2,2,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![0,0,2],vec![5,2,3,0],vec![3,4,2,2],vec![4,4,5,1],vec![3,0,4,3],vec![4,4,4,4,1],vec![5,3,0,3,3],vec![5,4,1,0,2],vec![5,4,2,5,2]];
 let pool:Vec<_>=candidates.iter().filter(|p|p.len()==5&&!historical.contains(p)).cloned().collect();
 let mut seed=0xC39_22D_20261204_u64;let mut chosen=Vec::new();
 while chosen.len()<18{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;let p=pool[(seed%(pool.len() as u64))as usize].clone();if !chosen.contains(&p){chosen.push(p);}}
 let schedules=[vec![0,1,2,0,3,1,2,3],vec![4,5,6,7,8,9,4,5],vec![10,11,12,13,14,15,16,17]];
 let streams:Vec<Vec<Vec<i64>>>=schedules.iter().map(|s|s.iter().map(|&i|chosen[i].clone()).collect()).collect();
 println!("R22D FREEZE {streams:?}");
 let mut stats=[[[0_u64;11];4];3];
 let mut complete=[[0_usize;4];3];
 type ExpectedRow = (i64,Vec<[i64;3]>,Vec<i64>,i64,i64,u64);
 let mut outcomes:Vec<Vec<Vec<ExpectedRow>>>=vec![vec![vec![];4];3];
 for(si,stream)in streams.iter().enumerate(){for arm in 0..4{
 let mut w=World::with_strict_capacity(768,2304,3072);w.load(Process::new(1,actor(),CREDIT)).unwrap();
 for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm as i64)]{set(&mut w,k,v);}
 for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
 for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
 let mut total=0_u64;
 'life: for(i,p)in stream.iter().enumerate(){
 for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
 let start=total;let mut peak=w.occupied_units();let mut scans=0_usize;let(mut hits,mut replays,mut stores,mut evictions)=(0_u64,0_u64,0_u64,0_u64);let mut queries=Vec::new();let status;
 loop{if total-start>=8_000_000||total>=CREDIT{stats[si][arm][0]+=total-start;stats[si][arm][8]=stats[si][arm][8].max(peak as u64);println!("R22D CENSORED stream={si} arm={arm} epoch={i} steps={} total={total} pc={}",total-start,w.process(1).unwrap().pc);break 'life;}let pr=w.process(1).unwrap();let pc=pr.pc;if pc==1948{replays+=1;}
 if pc==1803{hits+=1;}
 if pc==2098{stores+=1;evictions+=u64::from(w.cell(w.cell(333).unwrap()+6)==Some(1));}
 if pc==602{let b=w.cell(306).unwrap();let q:Vec<_>=(0..w.cell(b-1).unwrap()).map(|j|w.cell(b+j).unwrap()).collect();assert_eq!(w.cell(23).unwrap(),eval(&q,[w.cell(10).unwrap(),w.cell(50).unwrap(),w.cell(51).unwrap()]));}
 if pc==1585{let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&a,*v)==target(p,*v)&&eval(&b,*v)==target(p,*v)));}
 assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));peak=peak.max(w.occupied_units());let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
 if k==360&&v==1{let actual:Vec<_>=(0..w.cell(310).unwrap()).map(|j|w.cell(400+j).unwrap()).collect();assert_eq!(actual,candidates[scans]);scans+=1;}
 if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);if w.cell(327)!=Some(1){let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert_ne!(eval(&a,input),eval(&b,input));}set(&mut w,v,target(p,input));queries.push(input);peak=peak.max(w.occupied_units());}
 if k==65{status=v;break}
 }}
 let(mut selected,mut errors,mut outer)=(Vec::new(),0_i64,0_i64);if status==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));if hits==0||arm==3{assert_eq!(scans,3739);}
 for q in &candidates{if !TRAIN.iter().chain(queries.iter()).all(|v|eval(q,*v)==target(p,*v)){continue}for x in -9..=9{for y in -9..=9{for a in -9..=9{assert_eq!(eval(q,[a,x,y]),eval(&selected,[a,x,y]));}}}}
 for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{let e=i64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));if a.abs().max(x.abs()).max(y.abs())<=9{errors+=e}else{outer+=e}}}}}
 complete[si][arm]+=1;
 outcomes[si][arm].push((status,queries.clone(),selected.clone(),errors,outer,hits));
 let s=&mut stats[si][arm];s[0]+=total-start;s[1]+=u64::from(status==1&&errors+outer==0);s[2]+=u64::from(status==1&&errors+outer>0);s[3]+=u64::from(status==3);s[4]+=u64::from(status==4);s[5]+=queries.len()as u64;s[6]+=hits;s[7]+=scans as u64;s[8]=s[8].max(peak as u64);s[9]+=stores;s[10]+=evictions;
 println!("R22D stream={si} arm={arm} epoch={i} status={status} steps={} hits={hits} queries={queries:?} selected={selected:?} errors={errors} outer={outer}",total-start);
 assert_eq!(w.process(1).unwrap().code.nodes.len(),2181);
 }
 }}
 for si in 0..3{
   let n=complete[si][2].min(complete[si][3]);
   for i in 0..n{assert_eq!(outcomes[si][2][i],outcomes[si][3][i],"active/sham mismatch {si}/{i}");}
 }
 println!("R22D COMPLETED {complete:?}");
 println!("R22D AGG [steps,correct,wrong,unresolved,provisional,labels,hits,scans,peak,stores,evictions] {stats:?}");
}


