fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn target(x:i64,a:i64,b:i64,e:i64)->i64{a*x+b+if x==e{7}else{0}}
#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Historical Debug report field.
    steps:u64,
    probes:u64,
    #[allow(dead_code)] // Historical Debug report field.
    sales:u64,
    rejected:u64,
    correct:usize,
    #[allow(dead_code)] // Historical Debug report field.
    peak:usize,
    #[allow(dead_code)] // Historical Debug report field.
    producer:u64,
    #[allow(dead_code)] // Historical Debug report field.
    buyer:u64,
    #[allow(dead_code)] // Historical Debug report field.
    liquidity_stop:bool,
    #[allow(dead_code)] // Historical Debug report field.
    trap:bool,
    #[allow(dead_code)] // Historical Debug report field.
    repairs:u64,
}
fn trial(mode:&str,a:i64,b:i64,e:i64,price:i64,reward:i64,initial:u64)->Row{
    let mut w=World::with_strict_capacity(32,512,400);
    let code=producer(mode,price);
    let p0=code.clone();
    w.load(Process::new(1,code,initial)).unwrap();
    w.load(Process::new(2,buyer(a,b,e,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,51]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..24).map(|i|3+(i*5)%8).collect();
    set(&mut w,51,xs[0]);
    let mut peak=w.occupied_units();
    let(mut trap,mut repairs)=(false,0_u64);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();
        let (pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<40000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();
        assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));peak=peak.max(w.occupied_units());assert!(peak<=400);
        assert_eq!(w.available_compute_pool(),0);
        let ev=w.events().last().unwrap();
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
            assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,e)));
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){
            correct+=1;
            if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);}
        }
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,liquidity_stop:correct<24,trap,repairs}
}

