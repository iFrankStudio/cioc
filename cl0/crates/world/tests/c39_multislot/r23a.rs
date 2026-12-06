// C39-R23a: close a finite native compute exchange loop after recognition.
// R22l native run 47484352523: fixed1 32/42 correct, fixed3 30/42,
// conditioned 30/42, unconditional 30/42; no conditioned releases in
// 6 lives, unconditional releases in 4/6 without extra correct outcomes.
// Stop reserve tuning. Reconnect C39 learned recipe production with the
// earlier C36 paid exchange mechanism. Buyer checks 3 separate labels via
// its own CIL interpreter; no host award, no credit refill, finite buyer
// inventory. Challenge labels are external inputs; buyer is not learning
// and has no privileged full-domain verdict. Polling costs are charged.
// This is a known-task engineering gate, not independent generalization.
fn r23a_buyer(reward:i64)->Vec<Op>{vec![
Op::Const{dst:3,value:65,next:1},
Op::Read{dst:0,address:3,next:2},
Op::Branch{test:0,nonzero:3,zero:0},
Op::Const{dst:1,value:1,next:4},
Op::Sub{dst:0,lhs:0,rhs:1,next:5},
Op::Branch{test:0,nonzero:173,zero:6},
Op::Const{dst:3,value:99,next:7},
Op::Read{dst:2,address:3,next:8},
Op::Const{dst:3,value:100,next:9},
Op::Add{dst:2,lhs:2,rhs:3,next:10},
Op::Const{dst:3,value:352,next:11},
Op::Write{address:3,value:2,next:12},
Op::Const{dst:3,value:2400,next:13},
Op::Read{dst:0,address:3,next:14},
Op::Const{dst:1,value:100,next:15},
Op::Const{dst:3,value:352,next:16},
Op::Read{dst:3,address:3,next:17},
Op::Sub{dst:3,lhs:1,rhs:3,next:18},
Op::Branch{test:3,nonzero:19,zero:56},
Op::Read{dst:2,address:1,next:20},
Op::Branch{test:2,nonzero:21,zero:36},
Op::Const{dst:3,value:1,next:22},
Op::Sub{dst:2,lhs:2,rhs:3,next:23},
Op::Branch{test:2,nonzero:24,zero:39},
Op::Const{dst:3,value:1,next:25},
Op::Sub{dst:2,lhs:2,rhs:3,next:26},
Op::Branch{test:2,nonzero:27,zero:42},
Op::Const{dst:3,value:1,next:28},
Op::Sub{dst:2,lhs:2,rhs:3,next:29},
Op::Branch{test:2,nonzero:30,zero:45},
Op::Const{dst:3,value:1,next:31},
Op::Sub{dst:2,lhs:2,rhs:3,next:32},
Op::Branch{test:2,nonzero:33,zero:48},
Op::Const{dst:3,value:1,next:34},
Op::Sub{dst:2,lhs:2,rhs:3,next:35},
Op::Branch{test:2,nonzero:172,zero:51},
Op::Const{dst:3,value:2401,next:37},
Op::Read{dst:2,address:3,next:38},
Op::Add{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2401,next:40},
Op::Read{dst:2,address:3,next:41},
Op::Sub{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2402,next:43},
Op::Read{dst:2,address:3,next:44},
Op::Add{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2402,next:46},
Op::Read{dst:2,address:3,next:47},
Op::Sub{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2401,next:49},
Op::Read{dst:2,address:3,next:50},
Op::LessThan{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2401,next:52},
Op::Read{dst:2,address:3,next:53},
Op::LessThan{dst:0,lhs:2,rhs:0,next:54},
Op::Const{dst:2,value:1,next:55},
Op::Add{dst:1,lhs:1,rhs:2,next:15},
Op::Const{dst:3,value:2403,next:57},
Op::Read{dst:2,address:3,next:58},
Op::Sub{dst:0,lhs:0,rhs:2,next:59},
Op::Branch{test:0,nonzero:172,zero:60},
Op::Const{dst:3,value:99,next:61},
Op::Read{dst:2,address:3,next:62},
Op::Const{dst:3,value:100,next:63},
Op::Add{dst:2,lhs:2,rhs:3,next:64},
Op::Const{dst:3,value:352,next:65},
Op::Write{address:3,value:2,next:66},
Op::Const{dst:3,value:2404,next:67},
Op::Read{dst:0,address:3,next:68},
Op::Const{dst:1,value:100,next:69},
Op::Const{dst:3,value:352,next:70},
Op::Read{dst:3,address:3,next:71},
Op::Sub{dst:3,lhs:1,rhs:3,next:72},
Op::Branch{test:3,nonzero:73,zero:110},
Op::Read{dst:2,address:1,next:74},
Op::Branch{test:2,nonzero:75,zero:90},
Op::Const{dst:3,value:1,next:76},
Op::Sub{dst:2,lhs:2,rhs:3,next:77},
Op::Branch{test:2,nonzero:78,zero:93},
Op::Const{dst:3,value:1,next:79},
Op::Sub{dst:2,lhs:2,rhs:3,next:80},
Op::Branch{test:2,nonzero:81,zero:96},
Op::Const{dst:3,value:1,next:82},
Op::Sub{dst:2,lhs:2,rhs:3,next:83},
Op::Branch{test:2,nonzero:84,zero:99},
Op::Const{dst:3,value:1,next:85},
Op::Sub{dst:2,lhs:2,rhs:3,next:86},
Op::Branch{test:2,nonzero:87,zero:102},
Op::Const{dst:3,value:1,next:88},
Op::Sub{dst:2,lhs:2,rhs:3,next:89},
Op::Branch{test:2,nonzero:172,zero:105},
Op::Const{dst:3,value:2405,next:91},
Op::Read{dst:2,address:3,next:92},
Op::Add{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2405,next:94},
Op::Read{dst:2,address:3,next:95},
Op::Sub{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2406,next:97},
Op::Read{dst:2,address:3,next:98},
Op::Add{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2406,next:100},
Op::Read{dst:2,address:3,next:101},
Op::Sub{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2405,next:103},
Op::Read{dst:2,address:3,next:104},
Op::LessThan{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2405,next:106},
Op::Read{dst:2,address:3,next:107},
Op::LessThan{dst:0,lhs:2,rhs:0,next:108},
Op::Const{dst:2,value:1,next:109},
Op::Add{dst:1,lhs:1,rhs:2,next:69},
Op::Const{dst:3,value:2407,next:111},
Op::Read{dst:2,address:3,next:112},
Op::Sub{dst:0,lhs:0,rhs:2,next:113},
Op::Branch{test:0,nonzero:172,zero:114},
Op::Const{dst:3,value:99,next:115},
Op::Read{dst:2,address:3,next:116},
Op::Const{dst:3,value:100,next:117},
Op::Add{dst:2,lhs:2,rhs:3,next:118},
Op::Const{dst:3,value:352,next:119},
Op::Write{address:3,value:2,next:120},
Op::Const{dst:3,value:2408,next:121},
Op::Read{dst:0,address:3,next:122},
Op::Const{dst:1,value:100,next:123},
Op::Const{dst:3,value:352,next:124},
Op::Read{dst:3,address:3,next:125},
Op::Sub{dst:3,lhs:1,rhs:3,next:126},
Op::Branch{test:3,nonzero:127,zero:164},
Op::Read{dst:2,address:1,next:128},
Op::Branch{test:2,nonzero:129,zero:144},
Op::Const{dst:3,value:1,next:130},
Op::Sub{dst:2,lhs:2,rhs:3,next:131},
Op::Branch{test:2,nonzero:132,zero:147},
Op::Const{dst:3,value:1,next:133},
Op::Sub{dst:2,lhs:2,rhs:3,next:134},
Op::Branch{test:2,nonzero:135,zero:150},
Op::Const{dst:3,value:1,next:136},
Op::Sub{dst:2,lhs:2,rhs:3,next:137},
Op::Branch{test:2,nonzero:138,zero:153},
Op::Const{dst:3,value:1,next:139},
Op::Sub{dst:2,lhs:2,rhs:3,next:140},
Op::Branch{test:2,nonzero:141,zero:156},
Op::Const{dst:3,value:1,next:142},
Op::Sub{dst:2,lhs:2,rhs:3,next:143},
Op::Branch{test:2,nonzero:172,zero:159},
Op::Const{dst:3,value:2409,next:145},
Op::Read{dst:2,address:3,next:146},
Op::Add{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2409,next:148},
Op::Read{dst:2,address:3,next:149},
Op::Sub{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2410,next:151},
Op::Read{dst:2,address:3,next:152},
Op::Add{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2410,next:154},
Op::Read{dst:2,address:3,next:155},
Op::Sub{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2409,next:157},
Op::Read{dst:2,address:3,next:158},
Op::LessThan{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2409,next:160},
Op::Read{dst:2,address:3,next:161},
Op::LessThan{dst:0,lhs:2,rhs:0,next:162},
Op::Const{dst:2,value:1,next:163},
Op::Add{dst:1,lhs:1,rhs:2,next:123},
Op::Const{dst:3,value:2411,next:165},
Op::Read{dst:2,address:3,next:166},
Op::Sub{dst:0,lhs:0,rhs:2,next:167},
Op::Branch{test:0,nonzero:172,zero:168},
Op::Const{dst:2,value:1,next:169},
Op::Const{dst:3,value:reward,next:170},
Op::TransferCompute{recipient:2,amount:3,next:171},
Op::Const{dst:0,value:1,next:174},
Op::Const{dst:0,value:-1,next:174},
Op::Const{dst:0,value:0,next:174},
Op::Const{dst:3,value:353,next:175},
Op::Write{address:3,value:0,next:176},
Op::Const{dst:3,value:65,next:177},
Op::Const{dst:0,value:0,next:178},
Op::Write{address:3,value:0,next:0},
]}
#[test]
fn c39_r23a_paid_recipe_exchange(){
 let tasks=vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![12],vec![1,4,2,5,1],vec![5,0,0,4,4]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 for reward in [0_i64,2_000_000]{
  let mut code=actor();
  // Status is held until the paid buyer acknowledges by clearing cell65.
  // Use same-PID reset after all terminal status values, including 2.
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let producer_initial=12_000_000_u64;let buyer_initial=64_000_000_u64;let initial=producer_initial+buyer_initial;
  w.load(Process::new(1,code,producer_initial)).unwrap();
  let buyer=r23a_buyer(reward);assert_eq!(buyer.len(),179);
  w.load(Process::new(2,buyer,buyer_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut producer_steps,mut buyer_steps,mut sales,mut transferred)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut completed,mut correct,mut wrong,mut rejected)=(0_u64,0_u64,0_u64,0_u64);let mut exhausted=false;
  'life: for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let start=total;let mut hits=0_u64;
   loop{
    if w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0||total-start>=40_000_000{exhausted=w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0;println!("R23A CENSORED reward={reward} epoch={epoch} status={status:?} steps={} producer={} buyer={}",total-start,w.process(1).unwrap().credits,w.process(2).unwrap().credits);break 'life;}
    let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{producer_steps+=1;if ev.pc==1803{hits+=1;}}else{assert_eq!(ev.process,2);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transferred+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if ev.process==1&&k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&k==65{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if ev.process==2&&k==353{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if ev.process==2&&k==65&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1){if errors==0{correct+=1;}else{wrong+=1;}}
     if decision==Some(-1){rejected+=1;}
      println!("R23A EPOCH reward={reward} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} producer={} buyer={} spent={} selected={selected:?}",w.process(1).unwrap().credits,w.process(2).unwrap().credits,total-start);break;}
    }
   }
  }
  assert_eq!(producer_steps+buyer_steps,total);
  assert_eq!(w.process(1).unwrap().credits,producer_initial+transferred-producer_steps);
  assert_eq!(w.process(2).unwrap().credits,buyer_initial-transferred-buyer_steps);
  println!("R23A LIFE reward={reward} completed={completed} correct={correct} wrong={wrong} rejected={rejected} exhausted={exhausted} producer_steps={producer_steps} buyer_steps={buyer_steps} paid_sales={sales} transferred={transferred} producer={} buyer={}",w.process(1).unwrap().credits,w.process(2).unwrap().credits);
 }
}

