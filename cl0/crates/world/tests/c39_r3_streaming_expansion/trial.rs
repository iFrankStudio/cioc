fn recipe(n:usize,k:usize)->Vec<usize>{(0..n).map(|i|k/6_usize.pow((n-i-1)as u32)%6).collect()}
fn evaluate(r:&[usize],v:[i64;3])->i64{let [mut a,x,y]=v;for &d in r{a=match d{0=>a+x,1=>a-x,2=>a+y,3=>a-y,4=>i64::from(a<x),5=>i64::from(x<a),_=>unreachable!()};}a}
fn target(n:usize,k:usize,v:[i64;3])->i64{if n>0{return evaluate(&recipe(n,k),v)}let [a,x,y]=v;match k{0=>a+x*y,1=>(a+x+y).abs()%2,2=>a*a+x-y,3=>if a>5{x-y}else{a+3*x},_=>unreachable!()}}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Historical Debug evidence field.
    steps:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    training:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    production:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    peak:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    clones:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    patches:usize,
    correct:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    outputs:usize,
    selected:Vec<usize>,
    #[allow(dead_code)] // Historical Debug evidence field.
    expansions:usize,
    status:&'static str,
    candidates:usize,
}
fn trial(mode:&str,n:usize,k:usize)->Row{
 let original=actor(mode);let initial=original.len();let mut w=World::with_strict_capacity(128,512,640).with_native_executable_edit_trace();
 w.load(Process::new(1,original.clone(),CREDIT)).unwrap();
 for(i,v)in TRAIN.iter().enumerate(){for(j,x)in [v[0],v[1],v[2],target(n,k,*v)].into_iter().enumerate(){set(&mut w,1000+4*i as i64+j as i64,x);}}
 let(mut steps,mut training,mut peak,mut clones,mut patches,mut correct,mut outputs,mut expansions,mut candidates)=(0_u64,0_u64,w.occupied_units(),0_usize,0_usize,0_usize,0_usize,0_usize,0_usize);
 let mut selected=Vec::new();let mut status="budget";
 while steps<CREDIT&&(status=="budget"||status=="accepted"&&outputs<TEST.len()){
 let p=w.process(1).unwrap();let pc=p.pc;let op=p.code.nodes[pc].clone();let before=p.code.nodes.len();if pc==3{candidates+=1;}
 assert!(w.step());steps+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-steps));assert_eq!(w.available_compute_pool(),0);
 let p=w.process(1).unwrap();assert!(!p.stopped);let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
 if matches!(op,Op::CloneNode{..}){clones+=1;assert_eq!(p.code.nodes.len(),before+1);}
 if matches!(op,Op::PatchNext{..}){patches+=1;}
 if matches!(&e.kind,EventKind::CellWritten{key:29,value} if *value>3){expansions+=1;assert_eq!(candidates,if expansions==1{216}else{1512});}
 peak=peak.max(w.occupied_units());assert!(peak<=640);
 if let EventKind::CellWritten{key:60,value}=&e.kind{assert_eq!(training,0);training=steps;assert!([1,-1].contains(value));status=if *value==1{"accepted"}else{"rejected"};if status=="accepted"{let len=w.cell(29).unwrap() as usize;assert!((3..=5).contains(&len));selected=(0..len).map(|i|w.cell(21+i as i64).unwrap_or(0)as usize).collect();assert!(TRAIN.iter().all(|v|evaluate(&selected,*v)==target(n,k,*v)));if mode=="construct"{assert_eq!(p.code.nodes.len(),initial+len);assert_eq!(clones,len);match p.code.nodes[16]{Op::Const{next,..}=>assert_eq!(next,initial),_=>panic!("entry")};for i in 0..len{let edge=if i+1==len{179}else{initial+i+1};let mut expected=original[359+selected[i]].clone();match &mut expected{Op::Add{next,..}|Op::Sub{next,..}|Op::LessThan{next,..}=>*next=edge,_=>panic!("template")};assert_eq!(p.code.nodes[initial+i],expected);}}else{assert_eq!(p.code.nodes.len(),initial);assert_eq!(clones,0);}for(j,key)in [50,51,52].into_iter().enumerate(){set(&mut w,key,TEST[0][j]);}set(&mut w,54,0);}else{assert_eq!(candidates,if mode=="fixed"{216}else{9288});}}
 else if matches!(&e.kind,EventKind::CellWritten{key:54,value:1}){assert_eq!(status,"accepted");let v=w.cell(53).unwrap();assert_eq!(v,evaluate(&selected,TEST[outputs]));correct+=usize::from(v==target(n,k,TEST[outputs]));outputs+=1;if outputs<TEST.len(){for(j,key)in [50,51,52].into_iter().enumerate(){set(&mut w,key,TEST[outputs][j]);}set(&mut w,54,0);}}
 }
 if status=="budget"{training=steps;assert_eq!(steps,CREDIT);assert_eq!(clones,0);}else{assert_eq!(patches,2*expansions+if status=="accepted"{if mode=="construct"{selected.len()+2}else{1}}else{0});}
 if status=="accepted"{assert_eq!(outputs,TEST.len());}
 assert_eq!(w.process(1).unwrap().credits,CREDIT-steps);assert_eq!(w.graph_count(),0);
 Row{steps,training,production:steps-training,peak,clones,patches,correct,outputs,selected,expansions,status,candidates}
}
