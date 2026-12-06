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


#[derive(Clone,Default,Debug)]
struct Counters{steps:u64,own:u64,probes:u64,sales:u64,rejected:u64,correct:usize}
fn credit(w:&World)->i64{w.process(1).unwrap().credits as i64}
fn step(w:&mut World,c:&mut Counters,xs:&[i64],a:i64,b:i64,reg:&str,price:i64){
    let p=w.process(1).unwrap();let q=w.process(2).unwrap();
    let (pc,bc,p0,q0)=(p.credits,q.credits,p.pc,q.pc);
    let probe=matches!(p.code.nodes[p0],Op::TransferCompute{..});
    let sale=matches!(q.code.nodes[q0],Op::TransferCompute{..});
    assert!(w.step());c.steps+=1;assert!(c.steps<600000);
    let p=w.process(1).unwrap();let q=w.process(2).unwrap();
    assert!(!p.stopped&&!q.stopped);
    assert_eq!(w.total_compute_inventory(),Some(INITIAL+B-c.steps));
    assert_eq!(w.available_compute_pool(),0);assert!(w.occupied_units()<=640);
    let ev=w.events().last().unwrap();
    assert_eq!(ev.process,if c.steps%2==1{1}else{2});
    assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
        c.own+=1;
        if probe{c.probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);if p0==441{assert_eq!(w.cell(16),Some(0));}}
        if matches!(&ev.kind,EventKind::CellWritten{key:13,..}){assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[c.correct],a,b,reg,c.correct)));}
        if matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){
            c.correct+=1;
            if c.correct<xs.len(){set(w,51,xs[c.correct]);set(w,14,0);let(e,d,s,k)=state(reg,c.correct,a);set(w,50,e);set(w,52,d);set(w,53,s);set(w,54,k);set(w,55,i64::from(reg=="alias"&&c.correct>=42));}
        }
    }else{
        if sale{c.sales+=1;assert_eq!(bc-q.credits,481);assert_eq!(p.credits-pc,480);}
        if matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){c.rejected+=1;}
    }
}
fn branch(w:&mut Value)->&mut Value{&mut w["processes"]["1"]["code"]["nodes"][466]["Branch"]}
#[allow(clippy::too_many_arguments)] // Preserve the frozen positional experiment matrix.
fn fork(w:&World,c:&Counters,xs:&[i64],a:i64,b:i64,reg:&str,price:i64,ordinal:u64,schedule:&str,width:i64,totals:&mut [Sum;4]){
    assert_eq!(w.process(1).unwrap().pc,466);
    assert_eq!(c.steps%2,0);
    // Keep the scheduler cursor, tick, cells, registers, credits, and all substrate laws.
    // Historical event vector is observer-only; remove it equally in both branches to bound lab memory.
    let mut snap=serde_json::to_value(w).unwrap();
    assert_eq!(snap["cursor"],json!(2));
    snap["events"]=json!([]);
    let mut fit:World=serde_json::from_value(snap.clone()).unwrap();
    assert_eq!(serde_json::to_value(&fit).unwrap(),snap);
    assert_eq!(branch(&mut snap).clone(),json!({"test":3,"nonzero":467,"zero":467}));
    let prior_loss=w.process(1).unwrap().registers[1]<w.cell(221).unwrap_or(0);
    let local_loss=w.process(1).unwrap().registers[1]<w.cell(220).unwrap_or(0);
    let mut altered=snap.clone();*branch(&mut altered)=json!({"test":3,"nonzero":469,"zero":469});
    let mut skip:World=serde_json::from_value(altered).unwrap();
    let mut fc=c.clone();let mut sc=c.clone();
    step(&mut fit,&mut fc,xs,a,b,reg,price);
    step(&mut skip,&mut sc,xs,a,b,reg,price);
    assert_eq!(fit.process(1).unwrap().pc,467);assert_eq!(skip.process(1).unwrap().pc,469);
    assert_eq!(credit(&fit),credit(&skip));assert_eq!(credit(&fit),credit(w)-1);
    // Restore the exact original branch immediately after the one paid branch.
    let mut post=serde_json::to_value(&skip).unwrap();
    *branch(&mut post)=branch(&mut snap).clone();
    skip=serde_json::from_value(post).unwrap();
    assert_eq!(fit.process(1).unwrap().code,skip.process(1).unwrap().code);
    assert_eq!(fit.process(1).unwrap().code,w.process(1).unwrap().code);
    assert_eq!(fit.process(2),skip.process(2));
    assert_eq!(fit.tick(),skip.tick());
    for (idx,h) in [1usize,4,8,16].iter().copied().enumerate(){
        while fc.correct<c.correct+h{step(&mut fit,&mut fc,xs,a,b,reg,price);}
        while sc.correct<c.correct+h{step(&mut skip,&mut sc,xs,a,b,reg,price);}
        assert_eq!(fc.correct,sc.correct);
        assert_eq!(fc.sales,sc.sales);
        let net=credit(&fit)-credit(&skip);
        let own=fc.own as i64-sc.own as i64;let probes=fc.probes as i64-sc.probes as i64;
        let reject=fc.rejected as i64-sc.rejected as i64;
        assert_eq!(net,-price*probes-own);
        assert_eq!(fit.process(1).unwrap().code,w.process(1).unwrap().code);
        assert_eq!(skip.process(1).unwrap().code,w.process(1).unwrap().code);
        totals[idx].add(net,own,probes,reject);
        println!("FORK a={a} reg={reg} width={width} price={price} schedule={schedule} ordinal={ordinal} receipt={} h={h} prior_loss={prior_loss} local_loss={local_loss} net={net} own={own} probes={probes} reject={reject}",c.correct);
    }
}
#[derive(Default,Debug)]
struct Sum{n:u64,net:i64,own:i64,probes:i64,reject:i64,win:u64,tie:u64,loss:u64}
impl Sum{fn add(&mut self,net:i64,own:i64,probes:i64,reject:i64){self.n+=1;self.net+=net;self.own+=own;self.probes+=probes;self.reject+=reject;if net>0{self.win+=1;}else if net==0{self.tie+=1;}else{self.loss+=1;}}}
fn trial(a:i64,b:i64,reg:&str,price:i64,width:i64,schedule:&str,totals:&mut [Sum;4])->i64{
    let horizon=84usize;
    let xs:Vec<i64>=(0..horizon).map(|i|{let i=i as i64;let n=(width-1)/2+1;match schedule{
        "spread"=>4+i%width,"grouped"=>4+i/(horizon as i64/width),"burst"=>4+((i/4*5+i%2)%width),"stride2"=>4+2*(i%n),"stride3"=>4+3*(i%((width-1)/3+1)),
        "reverse"=>3+width-i%width,"reverse2"=>4+2*(n-1-i%n),
        "alternating"=>4+if (i/width)%2==0{i%width}else{width-1-i%width},
        "sparse_burst"=>4+2*((i/3)%n),
        "shift_asc_sparse"=>if i<42{4+i%width}else{4+2*((i-42)%n)},
        "shift_sparse_repeat"=>if i<42{4+2*(i%n)}else{4+2*(((i-42)/3)%n)},
        "shift_reverse_repeat"=>if i<28{3+width-i%width}else if i<56{4+((i-28)/4)%width}else{4+2*((i-56)%n)},_=>unreachable!()
    }}).collect();

    let mut w=World::with_strict_capacity(128,512,640);
    let p0=producer(price,width);w.load(Process::new(1,p0.clone(),INITIAL)).unwrap();w.load(Process::new(2,buyer(b,480),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0);}
    let(e,d,s,k)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,k);set(&mut w,51,xs[0]);
    let mut c=Counters::default();let mut ordinal=0;
    while c.correct<horizon{
        if c.steps%2==0&&w.process(1).unwrap().pc==466{
            ordinal+=1;
            if ordinal<=2&&c.correct<=68{fork(&w,&c,&xs,a,b,reg,price,ordinal,schedule,width,totals);}
        }
        step(&mut w,&mut c,&xs,a,b,reg,price);
    }
    assert_eq!(w.process(1).unwrap().code.nodes,p0);assert_eq!(c.sales,84);
    let net=credit(&w)-INITIAL as i64;assert_eq!(net,480*c.sales as i64-price*c.probes as i64-c.own as i64);net
}
