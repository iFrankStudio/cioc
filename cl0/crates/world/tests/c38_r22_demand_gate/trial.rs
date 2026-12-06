fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64,i64){
    let phase=match reg{"slow"=>(i/56)%3,"fast"=>(i/8)%3,_=>0};
    match reg{
        "affine"=>(-1,0,a,0),"quadratic"=>(-1,0,a,2),
        "slow"|"fast"=>(-1,[0,5,-3][phase],[a,-a,a+1][phase],[0,2,-2][phase]),
        "local"=>(if i>=56{7}else{-1},0,a,0),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2+if x==e{7}else{0}}

#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Historical Debug evidence field.
    steps:u64,
    probes:u64,
    sales:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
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
    bad:u64,
    #[allow(dead_code)] // Historical Debug evidence field.
    distinct:usize,
    query_service:u64,
    verify_service:u64,
    own_steps:u64,
    skips:u64,
    permits:u64,
    blocks:u64,
}
#[allow(clippy::too_many_arguments)] // Preserve the frozen positional experiment matrix.
fn trial(mode:&str,a:i64,b:i64,reg:&str,price:i64,reward:i64,initial:u64,width:i64,horizon:usize,schedule:&str)->Row{
    let mut w=World::with_strict_capacity(128,512,640);
    let p0=producer(mode,price,width);
    w.load(Process::new(1,p0.clone(),initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..horizon).map(|i|4+match schedule{"spread"=>i as i64%width,"grouped"=>(i/(horizon/width as usize)) as i64,"burst"=>((i/4*5+i%2) as i64)%width,"mixed"=>if (i/16)%2==0{(i/16) as i64%width}else{i as i64%width},_=>unreachable!()}).collect();
    assert!(xs.iter().all(|x|*x>=4&&*x<=31));
    let phase_len=match reg{"slow"|"local"=>56,"fast"=>8,_=>horizon};
    let distinct:usize=xs.chunks(phase_len).map(|c|c.iter().copied().collect::<std::collections::BTreeSet<_>>().len()).sum();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,51,xs[0]);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    let(mut diagnostics,mut rebuilds,mut bad)=(0_u64,0_u64,0_u64);let mut trap=false;
    let(mut service,mut query_service,mut verify_service,mut own_steps)=(0_u64,0_u64,0_u64,0_u64);
    let mut request=0_i64;let(mut skips,mut permits,mut blocks)=(0_u64,0_u64,0_u64);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();let(pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<600000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));assert_eq!(w.available_compute_pool(),0);
        peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=640);
        let ev=w.events().last().unwrap();
        if ev.process==1{own_steps+=1;}
        if ev.process==2{
            if bc0==3{service=0;request=w.cell(10).unwrap();}
            if bc0>=3{service+=1;}
            if bc0==41{
                if request==1{if query_service!=0&&reg!="local"{assert_eq!(service,query_service);}query_service=service;}
                else if w.cell(11)==Some(1){if verify_service!=0&&reg!="local"{assert_eq!(service,verify_service);}verify_service=service;}
            }
        }
        if ev.process==1&&mode.starts_with("demand"){
            if matches!(&ev.kind,EventKind::CellWritten{key:74,value:1}){skips+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:75,value:1}){permits+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:73,..}){blocks+=1;}
        }
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);}
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);}
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if (mode=="cheap_cool"||mode.starts_with("demand"))&&ev.process==1{
            if matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{bad+=1;}}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){correct+=1;if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);}}
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,trap,data_peak,diagnostics,rebuilds,bad,distinct,query_service,verify_service,own_steps,skips,permits,blocks}
}


