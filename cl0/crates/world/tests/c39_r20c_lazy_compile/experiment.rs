#[test]
fn c39_r20c_native_lazy_compile(){
 let recipes:Vec<Vec<i64>>=vec![vec![],vec![4],vec![0,5,3,3,4],vec![5,3,3,4],vec![0,0,0,0,0],vec![1,2,3,4,5],vec![6],vec![7],vec![3,1,1],vec![3,3,2,2],vec![0,4,3,3,3],vec![3,4,4],vec![0,3,5,5],vec![1,1,4,1,0],vec![4,2,1],vec![3,4,3,2],vec![1,4,4,4,3],vec![4,5,4],vec![0,5,0,5],vec![2,1,5,2,0],vec![5,3,1],vec![3,5,4,2],vec![2,4,5,5,3],vec![0,0,4]];
 let train:[[i64;3];24]=[[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]];
 let cols:[[i64;2];16]=[[-3,-2],[-1,-3],[1,-4],[2,4],[4,3],[-3,2],[-1,1],[1,0],[3,-1],[-4,-2],[-2,-3],[0,-4],[1,4],[3,3],[-4,2],[-2,1]];
 let table:[i64;56]=[0,1,2,3,4,5,6,6,0,2,2,3,4,5,6,6,1,1,2,3,4,5,6,6,2,2,2,4,4,5,6,6,3,3,3,3,4,5,6,6,0,1,2,3,4,5,6,6,0,1,2,3,4,5,6,6];
 let mut candidates=Vec::new();for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let p:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if p.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){candidates.push(p)}}}assert_eq!(candidates.len(),3739);
 let mut stats=[[0_u64;13];3];
 for(i,p)in recipes.iter().enumerate(){for (arm,s) in stats.iter_mut().enumerate(){let mode=3;
 let mut w=World::with_strict_capacity(448,1024,1536);w.load(Process::new(1,actor(),CREDIT)).unwrap();set(&mut w,53,mode);set(&mut w,316,1);set(&mut w,317,0);set(&mut w,318,[0,2000,2008][arm]);
 for(j,v)in table.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
 for(j,v)in train.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
 for(j,[x,y])in cols.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!train.contains(&[k-4,x,y])))}}
 let(mut steps,mut peak,mut emitted)=(0_u64,w.occupied_units(),0_usize);let(mut evals,mut builds,mut compiled,mut patches)=(0_u64,0_u64,0_u64,0_u64);let mut probes=Vec::new();let mut status=0_i64;
 while steps<CREDIT{let pr=w.process(1).unwrap();let pc=pr.pc;if pc==577{evals+=1;}
 if pc==890{builds+=1;}
 if matches!(pr.code.nodes[pc],Op::PatchNext{..}){patches+=1;}
 if pc==932{compiled+=1;let mut edge=match pr.code.nodes[pc]{Op::Const{next,..}=>next,_=>panic!("entry")};let len=w.cell(399).unwrap()as usize;for j in 0..len{assert_eq!(edge,935+6*j+w.cell(400+j as i64).unwrap()as usize);edge=match pr.code.nodes[edge]{Op::Add{next,..}|Op::Sub{next,..}|Op::LessThan{next,..}=>next,_=>panic!("slot")};}assert_eq!(edge,933);}
 if pc==602{let b=w.cell(306).unwrap();let len=w.cell(b-1).unwrap()as usize;let p:Vec<_>=(0..len).map(|j|w.cell(b+j as i64).unwrap()).collect();assert_eq!(w.cell(23).unwrap(),eval(&p,[w.cell(10).unwrap(),w.cell(50).unwrap(),w.cell(51).unwrap()]));}assert!(w.step());steps+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-steps));let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
 let event=match &ev.kind{EventKind::CellWritten{key,value}=>Some((*key,*value)),_=>None};
 if let Some((key,value))=event{if key==360{if value==1{let len=w.cell(310).unwrap()as usize;let actual:Vec<_>=(0..len).map(|j|w.cell(400+j as i64).unwrap()).collect();assert_eq!(actual,candidates[emitted]);emitted+=1;}else{assert_eq!(value,-1);assert_eq!(emitted,candidates.len());}}
 if key==64{assert!(probes.len()<8);assert_eq!(value,2099+4*probes.len()as i64);let input=[w.cell(value-3).unwrap(),w.cell(value-2).unwrap(),w.cell(value-1).unwrap()];assert!(!train.contains(&input)&&!probes.contains(&input));assert!(cols.contains(&[input[1],input[2]])&&(-4..=4).contains(&input[0]));assert!(w.cell(value).is_none());set(&mut w,value,target(p,input));probes.push(input);}
 if key==65{status=value;peak=peak.max(w.occupied_units());break}}
 peak=peak.max(w.occupied_units());}
 let mut errors=None;let mut selected=Vec::new();if status==1{assert_eq!(probes.len(),8);let len=w.cell(99).unwrap()as usize;selected=(0..len).map(|j|w.cell(100+j as i64).unwrap()).collect();assert!(train.iter().chain(probes.iter()).all(|v|eval(&selected,*v)==target(p,*v)));let mut n=0_u64;for a in -9..=9{for x in -9..=9{for y in -9..=9{let v=[a,x,y];if train.contains(&v)||((-4..=4).contains(&a)&&cols.contains(&[x,y])){continue}n+=u64::from(eval(&selected,v)!=target(p,v));}}}errors=Some(n);}
 if status==-1{assert_eq!(emitted,3739);}
 assert_eq!(emitted,w.cell(315).unwrap()as usize);assert_eq!(w.process(1).unwrap().credits,CREDIT-steps);
 s[0]+=steps;s[1]=s[1].max(peak as u64);s[2]+=u64::from(status==1);s[3]+=u64::from(status==-1);s[4]+=u64::from(status==0);s[5]+=emitted as u64;s[6]+=probes.len()as u64;s[7]+=u64::from(errors==Some(0));s[8]+=u64::from(errors.is_some_and(|n|n>0));
 assert_eq!(w.process(1).unwrap().code.nodes.len(),965);s[9]+=evals;s[10]+=builds;s[11]+=compiled;s[12]+=patches;
 println!("R20C i={i} arm={arm} status={status} steps={steps} peak={peak} scans={emitted} probes={probes:?} selected={selected:?} errors={errors:?}");
 }}
 println!("R20C AGG [steps,peak,accept,reject,budget,scans,probes,correct,wrong,evals,builds,compiled,patches] {stats:?}");
 assert_eq!(stats,[[24993501,1396,22,2,0,41642,176,22,0,97901,0,0,0],[17805050,1398,22,2,0,41642,176,22,0,97901,41642,97648,229514],[24774410,1398,22,2,0,41642,176,22,0,97901,7810,14364,42708]]);
}
