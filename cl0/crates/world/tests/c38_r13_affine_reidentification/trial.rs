fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64){
    let phase=i/8;
    let shift=[0,5,-3][phase];
    let slope=[a,-a,a+1][phase];
    match reg{
        "clean"=>(-1,0,a),"fixed"=>(4,0,a),"offset"=>(-1,shift,a),
        "slope"=>(-1,0,slope),"mixed"=>(-1,shift,slope),
        "slope_local"=>(4,shift,slope),"slope_anchor"=>(if phase==0{-1}else{0},shift,slope),
        "slope_moving"=>(if phase==0{-1}else if phase==1{2}else{5},shift,slope),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s)=state(reg,i,a);s*x+b+d+if x==e{7}else{0}}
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
    rebuilds:u64,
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
}
#[allow(clippy::too_many_arguments)] // Preserve the frozen positional experiment matrix.
fn trial(mode:&str,a:i64,b:i64,reg:&str,schedule:&str,price:i64,reward:i64,initial:u64)->Row{
    let mut w=World::with_strict_capacity(48,512,500);
    let code=producer(mode,price);
    let p0=code.clone();
    w.load(Process::new(1,code,initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..24).map(|i|if schedule=="cycle"{3+(i*5)%8}else{3+((i/3)*5)%8}).collect();
    let(e,d,s)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);
    set(&mut w,51,xs[0]);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    let(mut trap,mut repairs)=(false,0_u64);
    let(mut diagnostics,mut rebuilds,mut false_rebuilds)=(0_u64,0_u64,0_u64);
    let(mut upgraded,mut upgrade_at,mut upgrade_credit,mut senses,mut low_checks)=(false,0_usize,0_u64,0_u64,0_u64);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();
        let (pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<40000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();
        assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=500);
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
            let (_,d,_)=state(reg,correct,a);let actual=w.cell(24).unwrap_or(0);
            let proposed=if mode=="layer_off"{actual+w.cell(22).unwrap_or(0)}else{actual};
            if proposed!=d{false_rebuilds+=1;}
        }
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){
            rebuilds+=1;let(_,d,s)=state(reg,correct,a);
            if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s){false_rebuilds+=1;}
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
            if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);}
        }
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,liquidity_stop:correct<24,trap,repairs,data_peak,diagnostics,rebuilds,false_rebuilds,upgraded,upgrade_at,upgrade_credit,senses,low_checks}
}






