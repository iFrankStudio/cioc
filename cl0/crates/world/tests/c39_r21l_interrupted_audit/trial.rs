
const TRAIN:[[i64;3];24]=[[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]];
const COLS:[[i64;2];16]=[[-3,-2],[-1,-3],[1,-4],[2,4],[4,3],[-3,2],[-1,1],[1,0],[3,-1],[-4,-2],[-2,-3],[0,-4],[1,4],[3,3],[-4,2],[-2,1]];
const TABLE:[i64;56]=[0,1,2,3,4,5,6,6,0,2,2,3,4,5,6,6,1,1,2,3,4,5,6,6,2,2,2,4,4,5,6,6,3,3,3,3,4,5,6,6,0,1,2,3,4,5,6,6,0,1,2,3,4,5,6,6];
#[derive(Debug,PartialEq,Eq)]
struct Outcome{status:i64,selected:Vec<i64>,probes:Vec<[i64;3]>,audits:Vec<[i64;3]>,emitted:usize,errors:Option<u64>,outer:Option<u64>,steps:u64,peak:usize,pauses:u64,audit_pauses:u64,draws:u64,injected:u64,refutations:u64,promotions:u64,both_fail:u64,certs:u64,extensions:u64}
fn trial(p:&[i64],arm:usize,candidates:&[Vec<i64>])->Outcome{
 let initial=if arm<2{TOTAL}else{INITIAL};
 let mut w=World::with_strict_capacity(512,1792,2304).with_pool_paid_draw().with_recoverable_draw_shortage();
 w.load(Process::new(1,actor(),initial)).unwrap();
 for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,4),(322,i64::from(arm!=0))]{set(&mut w,k,v);}
 for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
 for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
 for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
 let(mut steps,mut peak,mut emitted,mut pauses,mut audit_pauses,mut draws,mut injected)=(0_u64,w.occupied_units(),0_usize,0_u64,0_u64,0_u64,initial);
 let(mut refutations,mut promotions,mut both_fail,mut certs,mut extensions)=(0_u64,0_u64,0_u64,0_u64,0_u64);
 let mut probes=Vec::new();let mut audits=Vec::new();let mut status=0_i64;
 loop{
  assert!(steps<=TOTAL);let pr=w.process(1).unwrap();let pc=pr.pc;
  if pc==1670{extensions+=1;}
  if pc==1618{refutations+=1;}
  if pc==1642&&w.cell(324)==Some(1){promotions+=1;}
  if pc==1636{both_fail+=1;}
  if pc==1585{let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert!(TRAIN.iter().chain(probes.iter()).chain(audits.iter()).all(|v|eval(&a,*v)==target(p,*v)&&eval(&b,*v)==target(p,*v)));}
  if pc==1517{certs+=1;let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();for x in -9..=9{for y in -9..=9{for v in -9..=9{assert_eq!(eval(&a,[v,x,y]),eval(&b,[v,x,y]));}}}}
  if pc==932{let mut edge=match pr.code.nodes[pc]{Op::Const{next,..}=>next,_=>panic!("entry")};let len=w.cell(399).unwrap()as usize;for j in 0..len{assert_eq!(edge,935+6*j+w.cell(400+j as i64).unwrap()as usize);edge=match pr.code.nodes[edge]{Op::Add{next,..}|Op::Sub{next,..}|Op::LessThan{next,..}=>next,_=>panic!("slot")};}assert_eq!(edge,933);}
  if pc==602{let b=w.cell(306).unwrap();let len=w.cell(b-1).unwrap()as usize;let q:Vec<_>=(0..len).map(|j|w.cell(b+j as i64).unwrap()).collect();assert_eq!(w.cell(23).unwrap(),eval(&q,[w.cell(10).unwrap(),w.cell(50).unwrap(),w.cell(51).unwrap()]));}
  if !w.step(){
   let pr=w.process(1).unwrap();assert!(!pr.stopped);assert_eq!(pr.credits,0);assert_eq!(w.total_compute_inventory(),Some(injected-steps));assert!(arm>=2,"unexpected continuous depletion");assert!(DRAWS.contains(&pr.pc),"unexpected depletion at {}",pr.pc);assert_eq!(w.cell(321),Some(1));assert!(w.cell(65).is_none());
   let before=pr.clone();let pool=w.available_compute_pool();assert!(pool<CHUNK+1);
   let keys:Vec<i64>=(0..600).chain(1000..1176).chain(2000..2160).collect();
   let snapshot:Vec<_>=keys.iter().map(|k|w.cell(*k)).collect();let occupied=w.occupied_units();
   for _ in 0..3{assert!(!w.step());let after=w.process(1).unwrap();assert_eq!(after.pc,before.pc);assert_eq!(after.registers,before.registers);assert_eq!(after.code.nodes,before.code.nodes);assert_eq!(after.credits,0);assert_eq!(w.available_compute_pool(),pool);assert_eq!(w.occupied_units(),occupied);assert_eq!(keys.iter().map(|k|w.cell(*k)).collect::<Vec<_>>(),snapshot);}
   pauses+=1;audit_pauses+=u64::from(w.cell(324)==Some(1));
   if arm==3||injected==TOTAL{break}
   let addition=CHUNK.min(TOTAL-injected);w.intervene(Intervention::SetComputePool{credits:pool+addition}).unwrap();injected+=addition;assert_eq!(w.total_compute_inventory(),Some(injected-steps));continue
  }
  steps+=1;assert_eq!(w.total_compute_inventory(),Some(injected-steps));let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)|EventKind::DrawDeferred{..}));if DRAWS.contains(&pc){draws+=1;assert_eq!(w.process(1).unwrap().credits,CHUNK);}
  let event=match &ev.kind{EventKind::CellWritten{key,value}=>Some((*key,*value)),_=>None};
  if let Some((key,value))=event{
   if key==360{if value==1{let len=w.cell(310).unwrap()as usize;let actual:Vec<_>=(0..len).map(|j|w.cell(400+j as i64).unwrap()).collect();assert_eq!(actual,candidates[emitted]);emitted+=1;}else{assert_eq!(value,-1);assert_eq!(emitted,candidates.len());}}
   if key==64{assert_eq!(value,2099+4*(probes.len()+audits.len())as i64);let input=[w.cell(value-3).unwrap(),w.cell(value-2).unwrap(),w.cell(value-1).unwrap()];assert!(!TRAIN.contains(&input)&&!probes.contains(&input)&&!audits.contains(&input));assert!(w.cell(value).is_none());if w.cell(324)==Some(1){assert!(audits.len()<8);let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert_ne!(eval(&a,input),eval(&b,input));audits.push(input);}else{assert!(probes.len()<8);assert!(COLS.contains(&[input[1],input[2]])&&(-4..=4).contains(&input[0]));probes.push(input);}set(&mut w,value,target(p,input));}
   if key==65{status=value;peak=peak.max(w.occupied_units());break}
  }
  peak=peak.max(w.occupied_units());
 }
 let(mut errors,mut outer)=(None,None);let mut selected=Vec::new();
 if status==1{let len=w.cell(99).unwrap()as usize;selected=(0..len).map(|j|w.cell(100+j as i64).unwrap()).collect();assert!(TRAIN.iter().chain(probes.iter()).chain(audits.iter()).all(|v|eval(&selected,*v)==target(p,*v)));let(mut n,mut o)=(0_u64,0_u64);for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{let e=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));if a.abs().max(x.abs()).max(y.abs())>9{o+=e}else{n+=e}}}}errors=Some(n);outer=Some(o);}
 if status==-1{assert_eq!(emitted,3739);}
 if status==3{assert_eq!(w.cell(300),Some(0));}
 assert_eq!(w.process(1).unwrap().code.nodes.len(),1736);assert_eq!(w.total_compute_inventory(),Some(injected-steps));assert!(peak<=2304);
 Outcome{status,selected,probes,audits,emitted,errors,outer,steps,peak,pauses,audit_pauses,draws,injected,refutations,promotions,both_fail,certs,extensions}
}
