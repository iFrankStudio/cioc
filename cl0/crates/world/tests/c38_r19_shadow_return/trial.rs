fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64,i64){
    let phase=i/16;
    let shift=[0,5,-3][phase];let slope=[a,-a,a+1][phase];
    match reg{
        "clean"=>(-1,0,a,0),"fixed"=>(7,0,a,0),"affine_shift"=>(-1,shift,slope,0),
        "quad_static"=>(-1,0,a,2),"quad_grow"=>(-1,0,a,[0,2,-2][phase]),
        "simplify"=>(-1,shift,slope,[2,0,0][phase]),
        "mixed"=>(-1,shift,slope,[0,-2,2][phase]),
        "quad_local"=>(7,shift,slope,[0,2,-2][phase]),
        "holdout_trap"=>(if phase==0{-1}else{3},shift,slope,[0,2,-2][phase]),
        "train_trap"=>(if phase==0{-1}else{1},shift,slope,[0,2,-2][phase]),
        "shared_trap"=>(if phase==0{-1}else{8},shift,slope,[0,2,-2][phase]),
        "alias"=>(-1,shift,slope,[0,2,-2][phase]),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2+(if x==e{7}else{0})+(if reg=="alias"&&i>=16&&x>=9{11}else{0})}
#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Historical Debug evidence field.
    steps:u64,
    probes:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    sales:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    rejected:u64,
    correct:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    peak:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    producer:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    buyer:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    liquidity_stop:bool,
    #[allow(dead_code)] // Historical Debug evidence field.
    trap:bool,
    #[allow(dead_code)] // Historical Debug evidence field.
    repairs:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    data_peak:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    diagnostics:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    rebuilds:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    false_rebuilds:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    upgraded:bool,
    #[allow(dead_code)] // Historical Debug evidence field.
    upgrade_at:usize,
    #[allow(dead_code)] // Historical Debug evidence field.
    upgrade_credit:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    senses:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    low_checks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    linear:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    quadratic:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    down:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    failed:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    alternate:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    alias_bad:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    evidence_checks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    provisional:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    trials:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    confirmations:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    blocks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    learn_blocks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    switches:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    measured:u64,
    diag_cost:i64,
    #[allow(dead_code)] // Historical Debug evidence field.
    local_score:i64,
    #[allow(dead_code)] // Historical Debug evidence field.
    learn_score:i64,
    saved:u64,
    extra:u64,
    skips:u64,
    shadow_checks:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    debt:i64,
}
#[allow(clippy::too_many_arguments)] // Preserve the frozen positional experiment matrix.
fn trial(mode:&str,a:i64,b:i64,reg:&str,schedule:&str,price:i64,reward:i64,initial:u64)->Row{
    let mut w=World::with_strict_capacity(64,512,640);
    let code=producer(mode,price);
    let p0=code.clone();
    w.load(Process::new(1,code,initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..48).map(|i|if schedule=="cycle"{4+(i*5)%7}else{4+((i/3)*5)%7}).collect();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,0);
    set(&mut w,51,xs[0]);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    let(mut trap,mut repairs)=(false,0_u64);
    let(mut diagnostics,mut rebuilds,mut false_rebuilds)=(0_u64,0_u64,0_u64);
    let(mut upgraded,mut upgrade_at,mut upgrade_credit,mut senses,mut low_checks)=(false,0_usize,0_u64,0_u64,0_u64);
    let(mut linear,mut quadratic,mut down)=(0_u64,0_u64,0_u64);
    let(mut failed,mut alternate,mut alias_bad)=(0_u64,0_u64,0_u64);
    let mut evidence_checks=0_u64;
    let(mut provisional,mut trials,mut confirmations)=(0_u64,0_u64,0_u64);
    let(mut blocks,mut learn_blocks,mut switches,mut measured)=(0_u64,0_u64,0_u64,0_u64);let mut diag_cost=0_i64;let mut last_policy=None;
    let(mut saved,mut extra,mut skips,mut shadow_checks)=(0_u64,0_u64,0_u64,0_u64);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();
        let (pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<90000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();
        assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=640);
        assert_eq!(w.available_compute_pool(),0);
        let ev=w.events().last().unwrap();
        if ev.process==1&&matches!(p0[pc0],Op::SenseOwnCredits{..}){senses+=1;}
        if mode.starts_with("boot")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:15,..})&&!upgraded{upgraded=true;upgrade_at=correct;upgrade_credit=pc;}
        if ev.process==1&&matches!(p0[pc0],Op::LessThan{..})&&p.registers[3]==1{low_checks+=1;}
        if (mode.starts_with("diagnose")||(mode.starts_with("layer")||mode.starts_with("boot")))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("diagnose")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:100,..})&&probes>2{
            rebuilds+=1;
            // Observer audit broad candidate from measured anchor and retained slope; not policy input.
            if (0..=10).any(|x| w.cell(23).unwrap_or(0)+w.cell(17).unwrap_or(0)*x!=target(x,a,b,reg,correct)){false_rebuilds+=1;}
        }
        if (mode.starts_with("layer")||mode.starts_with("boot"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:24,..}){
            rebuilds+=1;
            // Audit proposed global correction against broad environment shift, excluding local exception.
            let (_,d,_,_)=state(reg,correct,a);let actual=w.cell(24).unwrap_or(0);
            let proposed=if mode=="layer_off"{actual+w.cell(22).unwrap_or(0)}else{actual};
            if proposed!=d{false_rebuilds+=1;}
        }
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){
            rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);
            if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||c!=0{false_rebuilds+=1;}
        }
        if (mode.starts_with("degree")||mode.starts_with("robust")||mode=="cheap_cool"||mode.starts_with("compact")||mode.starts_with("prov")||mode.starts_with("econ")||mode.starts_with("shadow"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if (mode.starts_with("degree")||mode.starts_with("robust")||mode=="cheap_cool"||mode.starts_with("compact")||mode.starts_with("prov")||mode.starts_with("econ")||mode.starts_with("shadow"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){
            rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);
            if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{false_rebuilds+=1;}
            if w.cell(34).unwrap_or(0)==0{linear+=1;if w.cell(38).unwrap_or(0)!=0{down+=1;}}else{quadratic+=1;}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:41,value:1}){failed+=1;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:39,value:1}){alternate+=1;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1})&&reg=="alias"&&correct>=16{
            // Observer audits nonlinear alias outside both validation windows, never policy input.
            let (b0,d0,c0)=(w.cell(32).unwrap(),w.cell(33).unwrap(),w.cell(34).unwrap_or(0));
            if (0..=10).any(|x|b0+d0*x+c0*x*(x-1)/2!=target(x,a,b,reg,correct)){alias_bad+=1;}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:47,value:1}){evidence_checks+=1;}
        if mode.starts_with("prov")&&ev.process==1{
            if matches!(&ev.kind,EventKind::CellWritten{key:44,value:1}){provisional+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:46,value:1}){trials+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:47,value} if *value>0){confirmations+=1;}
        }
        if mode.starts_with("econ")&&ev.process==1{
            if let EventKind::CellWritten{key:75,value}=&ev.kind{blocks+=1;assert!(*value==0||*value==1);if *value==1{learn_blocks+=1;}
            if last_policy.is_some()&&last_policy!=Some(*value){switches+=1;}last_policy=Some(*value);}
            if matches!(&ev.kind,EventKind::CellWritten{key:72|73,..}){measured+=1;}
            if let EventKind::CellWritten{key:80,value}=&ev.kind{assert!(*value>0);diag_cost+=*value;}
        }
        if mode.starts_with("shadow")&&ev.process==1{
            if let EventKind::CellWritten{key:80,value}=&ev.kind{assert!(*value>0);diag_cost+=*value;}
            if matches!(&ev.kind,EventKind::CellWritten{key:77,value:1}){skips+=1;}
            if let EventKind::CellWritten{key:78,value}=&ev.kind{if *value==1{saved+=1;}else{assert_eq!(*value,-1);extra+=1;}}
            if matches!(&ev.kind,EventKind::CellWritten{key,..} if (204..=210).contains(key))&&w.cell(75)==Some(1)&&pc0==345{shadow_checks+=1;}
        }
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key,..} if (103..=110).contains(key))&&probes>2{repairs+=1;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){
            probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);
        }
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){
            sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);
        }
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){
            assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){
            correct+=1;
            if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,i64::from(reg=="alias"&&correct>=16));}
        }
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,liquidity_stop:correct<48,trap,repairs,data_peak,diagnostics,rebuilds,false_rebuilds,upgraded,upgrade_at,upgrade_credit,senses,low_checks,linear,quadratic,down,failed,alternate,alias_bad,evidence_checks,provisional,trials,confirmations,blocks,learn_blocks,switches,measured,diag_cost,local_score:w.cell(72).unwrap_or(0),learn_score:w.cell(73).unwrap_or(0),saved,extra,skips,shadow_checks,debt:if mode.starts_with("shadow"){w.cell(73).unwrap_or(0)}else{0}}
}











