fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64,i64){
    let phase=match reg{"slow"|"alias"=>(i/42)%3,"fast"=>(i/8)%3,"irregular"=>[5,17,23,47,56,73].iter().filter(|&&k|i>=k).count()%3,_=>0};
    match reg{
        "affine"=>(-1,0,a,0),"quadratic"=>(-1,0,a,2),
        "slow"|"fast"|"irregular"|"alias"=>(-1,[0,5,-3][phase],[a,-a,a+1][phase],[0,2,-2][phase]),
        "local"=>(if i>=42{7}else{-1},0,a,0),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2+(if x==e{7}else{0})+(if reg=="alias"&&i>=42&&x>=9{11}else{0})}

#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Historical Debug evidence field.
    steps:u64,
    probes:u64,
    sales:u64,
    rejected:u64,
    correct:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    peak:usize,
    producer:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    buyer:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    trap:bool,
    #[allow(dead_code)] // Historical Debug evidence field.
    data_peak:usize,
    diagnostics:u64,
    rebuilds:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    bad:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    distinct:usize,
    query_service:u64,
    verify_service:u64,
    own_steps:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    skips:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    permits:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    blocks:u64,
    reused:u64,
    failed:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    domain_bad:u64,
    arithmetic:u64,
    arithmetic_reject:u64,
    recovery_opportunities:u64,
    recovery_blocks:u64,
    density_opportunities:u64,
    density_blocks:u64,
    span_opportunities:u64,
    span_blocks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    span_disagree:u64,
    budget_opportunities:u64,
    budget_blocks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    budget_deficit:u64,
    cache_hits:u64,
    cache_misses:u64,
    cache_deletes:u64,
    broad_writes:u64,
    retained_hits:u64,
    retained_correct:u64,
    stale_hits:u64,
    scope_patches:u64,
    scope_writes:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    scope_narrow:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    rollback_events:u64,
    recovered_refresh:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    rollback_world:u64,
    reopen_events:u64,
    retrials:u64,
    rerollback:u64,
    memory_events:u64,
    memory_expands:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    memory_constrained:u64,
    attributions:u64,
    attribution_match:u64,
    attribution_mismatch:u64,
    attribution_blocked:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    attribution_steps:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    poll_steps:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    stage_steps:u64,
    stage_writes:u64,
    overlap_steps:u64,
    stage_count:u64,
    bank_commits:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    interrupt_checks:u64,
    interrupt_aborts:u64,
    aborted_entries:u64,
    checkpoints:u64,
    measured:u64,
    full_policy:u64,
    policy_patches:u64,
}
#[allow(clippy::too_many_arguments)] // Preserve the frozen positional experiment matrix.
fn trial(mode:&str,a:i64,b:i64,reg:&str,price:i64,reward:i64,initial:u64,width:i64,horizon:usize,schedule:&str,latency:i64)->Row{
    let mut w=World::with_strict_capacity(128,576,768);
    let p0=producer(mode,price,width);
    w.load(Process::new(1,p0.clone(),initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward,latency),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..horizon).map(|i|{let i=i as i64;let n=(width-1)/2+1;match schedule{
        "spread"=>4+i%width,"grouped"=>4+i/(horizon as i64/width),"burst"=>4+((i/4*5+i%2)%width),"stride2"=>4+2*(i%n),"stride3"=>4+3*(i%((width-1)/3+1)),
        "reverse"=>3+width-i%width,"reverse2"=>4+2*(n-1-i%n),
        "alternating"=>4+if (i/width)%2==0{i%width}else{width-1-i%width},
        "sparse_burst"=>4+2*((i/3)%n),
        "shift_asc_sparse"=>if i<42{4+i%width}else{4+2*((i-42)%n)},
        "shift_sparse_repeat"=>if i<42{4+2*(i%n)}else{4+2*(((i-42)/3)%n)},
        "shift_reverse_repeat"=>if i<28{3+width-i%width}else if i<56{4+((i-28)/4)%width}else{4+2*((i-56)%n)},_=>unreachable!()
    }}).collect();
    assert!(xs.iter().all(|x|*x>=4&&*x<=31));
    let mut distinct=0;let mut seen=std::collections::BTreeSet::new();for (i,x) in xs.iter().enumerate(){if i>0&&state(reg,i,a)!=state(reg,i-1,a){distinct+=seen.len();seen.clear();}seen.insert(*x);}distinct+=seen.len();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,51,xs[0]);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    let(mut diagnostics,mut rebuilds,mut bad)=(0_u64,0_u64,0_u64);let mut trap=false;
    let(mut service,mut query_service,mut verify_service,mut own_steps)=(0_u64,0_u64,0_u64,0_u64);
    let mut request=0_i64;let(skips,mut permits,blocks)=(0_u64,0_u64,0_u64);
    let(mut reused,mut failed,mut domain_bad)=(0_u64,0_u64,0_u64);
    let(mut arithmetic,mut arithmetic_reject)=(0_u64,0_u64);
    let(mut recovery_opportunities,mut recovery_blocks)=(0_u64,0_u64);
    let(mut density_opportunities,mut density_blocks)=(0_u64,0_u64);let(mut older,mut newer)=(-1_i64,-1_i64);
    let(mut span_opportunities,mut span_blocks,mut span_disagree)=(0_u64,0_u64,0_u64);let(mut prior_balance,mut latest_balance)=(0_i64,0_i64);
    let(mut budget_opportunities,mut budget_blocks,mut budget_deficit)=(0_u64,0_u64,0_u64);let mut budget_state=0_i64;let mut last_budget_block=false;
    let(mut cache_hits,mut cache_misses,mut cache_deletes)=(0_u64,0_u64,0_u64);
    let(mut broad_writes,mut retained_hits,mut retained_correct,mut stale_hits,mut generation)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut write_generation=std::collections::BTreeMap::<i64,u64>::new();
    let(mut scope_patches,mut scope_writes,mut scope_narrow)=(0_u64,0_u64,0_u64);
    let(mut rollback_events,mut recovered_refresh)=(0_u64,0_u64);let mut floor=0_i64;let(mut memory_events,mut memory_expands,mut memory_constrained)=(0_u64,0_u64,0_u64);let mut rolled=false;let mut ever_rolled=false;let mut full=false;let mut after_reopen=false;let(mut reopen_events,mut retrials,mut rerollback)=(0_u64,0_u64,0_u64);
    let(mut attributions,mut attribution_match,mut attribution_mismatch,mut attribution_blocked,mut attribution_steps)=(0_u64,0_u64,0_u64,0_u64,0_u64);
    let(mut poll_steps,mut stage_steps,mut stage_writes,mut overlap_steps,mut stage_count,mut bank_commits)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);let(mut interrupt_checks,mut interrupt_aborts,mut aborted_entries,mut stage_entries)=(0_u64,0_u64,0_u64,0_u64);let mut checkpoints=0_u64;let(mut measured,mut full_policy,mut policy_patches)=(0_u64,0_u64,0_u64);let mut active_bank=100_i64;let mut anchor_accepted=false;
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();let(pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<600000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));assert_eq!(w.available_compute_pool(),0);
        peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=768);
        let ev=w.events().last().unwrap();
        if ev.process==1{own_steps+=1;if [9,10,24,25,62,63,156,157,443,444].contains(&pc0){poll_steps+=1;}
        if mode.contains("_stage"){if pc0==450{anchor_accepted=p.registers[3]==0;}
        if (464..494).contains(&pc0)||mode.contains("_block")&&(502..540).contains(&pc0){stage_steps+=1;if w.cell(10)==Some(1){overlap_steps+=1;}
        if pc0==464{stage_count+=1;stage_entries=0;anchor_accepted=false;}}
        if pc0==483{if let EventKind::CellWritten{key,value}= &ev.kind {let bank=w.cell(224).unwrap();assert_ne!(bank,active_bank);assert!((bank..=bank+3+width).contains(key));let x=*key-bank;assert_eq!(*value,w.cell(32).unwrap()+w.cell(33).unwrap()*x+w.cell(34).unwrap()*x*(x-1)/2);stage_writes+=1;stage_entries+=1;}else{panic!("missing staged write");}}
        if mode.contains("_adapt")&&pc0==542{assert!(p.registers[3]>=0);measured=p.registers[3] as u64;}
        if mode.contains("_adapt")&&pc0==545{assert_eq!(p.registers[3]!=0,measured<128);full_policy=u64::from(mode.ends_with("_adapt")&&measured>=128);}
        if mode.contains("_adapt")&&(pc0==551||pc0==553){let idx=if pc0==551{473}else{503};let value=if idx==473{if full_policy==1{3+width}else{(3+width)/2}}else if full_policy==1{493}else{506};match p.code.nodes[idx]{Op::Const{value:v,..}=>assert_eq!(v,value),_=>panic!("invalid policy patch")};policy_patches+=1;}
        if mode.contains("_block")&&pc0==517{assert_eq!(full_policy,0);checkpoints+=1;assert_eq!(stage_entries,((3+width)/2+1) as u64);}
        if mode.contains("_block")&&pc0==523{assert_eq!(w.cell(10),Some(0));assert_eq!(p.registers[3],w.cell(11).unwrap()-w.cell(32).unwrap());interrupt_checks+=1;if p.pc==539{interrupt_aborts+=1;aborted_entries+=stage_entries;}}
        if let EventKind::CellWritten{key:223,value}= &ev.kind {assert!(anchor_accepted);assert_eq!(stage_entries,(width+4) as u64);assert_ne!(*value,active_bank);assert_eq!(Some(*value),w.cell(224));active_bank= *value;bank_commits+=1;}}
        if mode.contains("_attribution")&&pc0>=507{attribution_steps+=1;}
        if mode.contains("_attribution")&&pc0==523{let x=xs[correct];let prediction=w.cell(36).unwrap_or(0)+w.cell(37).unwrap_or(0)*x+w.cell(38).unwrap_or(0)*x*(x-1)/2;assert_eq!(w.cell(12),Some(target(x,a,b,reg,correct)));assert_eq!(p.registers[3],prediction-w.cell(12).unwrap());attributions+=1;if p.registers[3]==0{attribution_match+=1;}else{attribution_mismatch+=1;if p.pc==169{attribution_blocked+=1;}}}
        if mode.starts_with("experience_arbitrary_scope")&&pc0==481{full=rolled&&!mode.contains("_memory");}
        if mode.contains("_memory")&&pc0==if mode.contains("_attribution"){529}else{505}{assert!(w.cell(221).unwrap_or(0)>0&&100+xs[correct]>w.cell(221).unwrap());let v=100+xs[correct];assert_eq!(w.cell(222),Some(v));assert!(v>=floor);if v>floor{memory_expands+=1;}floor=v;memory_events+=1;}
        if mode.starts_with("experience_arbitrary_scope")&&pc0==497{assert!(w.cell(221).unwrap_or(0)>0&&100+xs[correct]>w.cell(221).unwrap());let v=1;assert_eq!(p.code.nodes[481],Op::Const{dst:3,value:v,next:482});rollback_events+=1;if after_reopen&&!rolled{rerollback+=1;after_reopen=false;}rolled=true;ever_rolled=true;}
        if mode.contains("_reopen")&&pc0==500{assert!(full&&rolled);let v=if mode.ends_with("_reopen"){0}else{1};assert_eq!(p.code.nodes[481],Op::Const{dst:3,value:v,next:482});reopen_events+=1;rolled=v==1;if !rolled{after_reopen=true;}}
        if mode.starts_with("experience_arbitrary_scope")&&(pc0==477||pc0==479){let idx=if pc0==477{118}else{132};let proposed=100+(w.cell(205).unwrap()+w.cell(208).unwrap()).min(3+width);let bound=if full{103+width}else{proposed.max(floor)};assert_eq!(w.cell(221),Some(bound));assert!((104..=103+width).contains(&bound));assert_eq!(p.code.nodes[idx],Op::Const{dst:3,value:bound,next:idx+1});scope_patches+=1;if idx==132{if floor>proposed{memory_constrained+=1;}
        if full{recovered_refresh+=1;}
        if after_reopen&&!full&&bound<103+width{retrials+=1;}scope_writes+=(bound-103) as u64;if bound<103+width{scope_narrow+=1;}}}let sparse=mode=="experience_arbitrary_lazy"||mode=="experience_arbitrary_retain";if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){generation+=1;}
        if let EventKind::CellWritten{key,..}= &ev.kind {if *key>=104&&*key<=103+width{write_generation.insert(*key,generation);if !sparse&&(pc0==117||pc0==131){broad_writes+=1;}}}
        if matches!(p0[pc0],Op::Delete{..}){write_generation.remove(&p.registers[0]);}
        if ((!sparse&&pc0==48)||(sparse&&pc0==420&&p.registers[1]!=0))&&generation>0&&write_generation.get(&p.registers[0]).copied().unwrap_or(0)<generation{retained_hits+=1;let v=p.registers[1]-if sparse{1000000}else{0};if v==target(xs[correct],a,b,reg,correct){retained_correct+=1;}else{stale_hits+=1;}}
        if mode=="experience_arbitrary_lazy"||mode=="experience_arbitrary_retain"{let lookup=if mode.ends_with("_lazy"){420}else{420};if pc0==lookup{if p.registers[1]!=0{cache_hits+=1;}else{cache_misses+=1;}}
        if matches!(p0[pc0],Op::Delete{..}){cache_deletes+=1;}
        if let EventKind::CellWritten{key,value}= &ev.kind {if *key>=104&&*key<=103+width{assert!(*value>0&&*value<2000000);}}}
        if mode.starts_with("experience_arbitrary_budget"){if let EventKind::CellWritten{key:221,value}= &ev.kind {match pc0{460=>budget_state-=1,465=>budget_state+=1,473=>budget_state=2,476=>budget_state=0,_=>panic!("unexpected budget write")};assert_eq!(*value,budget_state);}
        if pc0==470{budget_opportunities+=1;assert_eq!(p.registers[3]!=0,budget_state>0);if budget_state>0{budget_deficit+=1;}let block=p.pc==474;assert!(!(last_budget_block&&block));if block{budget_blocks+=1;}last_budget_block=block;}}
        if mode.starts_with("experience_arbitrary_span"){if pc0==458{prior_balance=latest_balance;latest_balance=w.cell(220).unwrap();assert_eq!(w.cell(221),Some(prior_balance));}
        if pc0==470{span_opportunities+=1;assert_eq!(p.registers[2]!=0,p.registers[1]<prior_balance);assert_eq!(p.registers[3]!=0,p.registers[1]<latest_balance);if p.registers[2]!=p.registers[3]{span_disagree+=1;}
        if p.pc==456{span_blocks+=1;}}}
        if mode.starts_with("experience_arbitrary_density"){if pc0==203{older=newer;newer=correct as i64;}
        if pc0==471{density_opportunities+=1;assert_eq!(w.cell(222),Some(correct as i64));assert_eq!(w.cell(221),Some(older));assert_eq!(w.cell(220),Some(newer));assert_eq!(p.registers[3]!=0,correct as i64-older<=4);if p.pc==456{density_blocks+=1;}}}
        if mode.starts_with("experience_arbitrary_recovery")&&pc0==466{recovery_opportunities+=1;if p.pc==469{recovery_blocks+=1;}}}
        if ev.process==2{
            if bc0==3{service=0;request=w.cell(10).unwrap();}
            if bc0>=3{service+=1;}
            if bc0==41{
                if request==1{if query_service!=0&&latency!=0&&reg!="local"&&reg!="alias"{assert_eq!(service,query_service);}query_service=service;}
                else if w.cell(11)==Some(1){if verify_service!=0&&latency!=0&&reg!="local"&&reg!="alias"{assert_eq!(service,verify_service);}verify_service=service;}
            }
        }
        if ev.process==1&&mode.starts_with("experience"){
            if matches!(&ev.kind,EventKind::CellWritten{key:77,value:1}){arithmetic+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:78,value:1}){arithmetic_reject+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:75,value:1}){permits+=1;diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:74,value:1}){failed+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:76,value:2}){reused+=2;}
        }
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){if pc0==441{assert_eq!(w.cell(16),Some(0),"holdout must query f(0)");}probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);}
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);}
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if (mode=="cheap_cool"||mode.starts_with("experience"))&&ev.process==1{
            if mode=="cheap_cool"&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{bad+=1;}let(b0,d0,c0)=(w.cell(32).unwrap(),w.cell(33).unwrap(),w.cell(34).unwrap_or(0));if (4..=3+width).any(|x|b0+d0*x+c0*x*(x-1)/2!=target(x,a,b,reg,correct)){domain_bad+=1;}}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){correct+=1;if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,i64::from(reg=="alias"&&correct>=42));}}
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);let mut actual=w.process(1).unwrap().code.nodes.clone();if mode.starts_with("experience_arbitrary_scope"){for idx in [118,132]{match actual[idx]{Op::Const{dst:3,value,next}=>{assert!((104..=103+width).contains(&value));assert_eq!(next,idx+1);},_=>panic!("unexpected patch")};actual[idx]=p0[idx].clone();}}
    if mode=="experience_arbitrary_scope_rollback"{assert_eq!(actual[481],Op::Const{dst:3,value:i64::from(rolled),next:482});actual[481]=p0[481].clone();}
    if mode.contains("_stage"){for idx in [46,145,484]{match actual[idx]{Op::Const{value,..}=>{if idx!=484{assert_eq!(value,active_bank);}else{assert!(value==0||value==103+width||value==303+width||mode.contains("_block")&&(value==100+(3+width)/2||value==300+(3+width)/2));}},_=>panic!("invalid patch")};actual[idx]=p0[idx].clone();}}
    if mode.contains("_block"){match actual[505]{Op::Const{dst:3,value:0,next}=>assert!(next==493||next==506),_=>panic!("invalid trampoline")};actual[505]=p0[505].clone();}
    if mode.contains("_adapt"){for idx in [473,503]{let value=if idx==473{if full_policy==1{3+width}else{(3+width)/2}}else if full_policy==1{493}else{506};match actual[idx]{Op::Const{value:v,..}=>assert_eq!(v,value),_=>panic!("invalid policy")};actual[idx]=p0[idx].clone();}}assert_eq!(actual,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,trap,data_peak,diagnostics,rebuilds,bad,distinct,query_service,verify_service,own_steps,skips,permits,blocks,reused,failed,domain_bad,arithmetic,arithmetic_reject,recovery_opportunities,recovery_blocks,density_opportunities,density_blocks,span_opportunities,span_blocks,span_disagree,budget_opportunities,budget_blocks,budget_deficit,cache_hits,cache_misses,cache_deletes,broad_writes,retained_hits,retained_correct,stale_hits,scope_patches,scope_writes,scope_narrow,rollback_events,recovered_refresh,rollback_world:u64::from(ever_rolled),reopen_events,retrials,rerollback,memory_events,memory_expands,memory_constrained,attributions,attribution_match,attribution_mismatch,attribution_blocked,attribution_steps,poll_steps,stage_steps,stage_writes,overlap_steps,stage_count,bank_commits,interrupt_checks,interrupt_aborts,aborted_entries,checkpoints,measured,full_policy,policy_patches}
}




