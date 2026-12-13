//! U32a: one native seller, two different discoveries, reused buyers.
use super::*;
const EPOCH:i64=116;const MODEL_ONE:i64=117;const MODEL_TWO:i64=118;
const CAPITAL_BEFORE:i64=119;const NET_CHANGE:i64=120;const POSITIVE_RETURN:i64=121;
const SECOND_BUDGET:i64=50000;const START_CAPITAL:u64=25000;
fn seller(budget:i64,feedback:bool)->(Vec<Op>,usize,usize){
    let (mut c,entry,admit)=first_fit_graph(false);
    let halt=emit(&mut c,Op::Halt);
    let dispatch_all=|c:&mut Vec<Op>,mut next:usize|{
        for i in (0..BUYERS).rev(){
            let wake=emit(c,Op::TransferCompute{recipient:2,amount:3,next});
            let one=emit(c,Op::Const{dst:3,value:1,next:wake});
            next=emit(c,Op::Const{dst:2,value:(i+2) as i64,next:one});
        }next
    };
    let close_wake=dispatch_all(&mut c,halt);
    let close=constant(&mut c,EPOCH,-1,close_wake);
    let mut reset=entry;
    for i in 0..BUYERS{reset=constant(&mut c,buyer_key(i,RECEIPT),0,reset);}
    let second=constant(&mut c,EPOCH,2,reset);
    let admitted=if feedback{write(&mut c,CAPITAL_BEFORE,0,second)}else{second};
    let b=emit(&mut c,Op::Branch{test:2,nonzero:close,zero:admitted});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let limit=emit(&mut c,Op::Const{dst:1,value:budget,next:cmp});
    let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:limit});
    let finish=if feedback{
        let flag=write(&mut c,POSITIVE_RETURN,2,halt);
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:1,rhs:0,next:flag});
        let zero=emit(&mut c,Op::Const{dst:1,value:0,next:cmp});
        let net=write(&mut c,NET_CHANGE,0,zero);
        let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:net});
        let baseline=read(&mut c,CAPITAL_BEFORE,1,sub);
        emit(&mut c,Op::SenseOwnCredits{dst:0,next:baseline})
    }else{halt};
    let check=dispatch(&mut c,1,sense,finish);
    let mut drained=read(&mut c,EPOCH,0,check);
    for _ in 0..16{drained=emit(&mut c,Op::Const{dst:3,value:0,next:drained});}
    let mut poll=drained;
    for i in (0..BUYERS).rev(){
        let retry=emit(&mut c,Op::Halt);
        let b=emit(&mut c,Op::Branch{test:0,nonzero:poll,zero:retry});
        let receipt=read(&mut c,buyer_key(i,RECEIPT),0,b);
        c[retry]=Op::Const{dst:3,value:0,next:receipt};poll=retry;
    }
    let broadcast=dispatch_all(&mut c,poll);
    let save1=write(&mut c,MODEL_ONE,0,broadcast);
    let save2=write(&mut c,MODEL_TWO,0,broadcast);
    let m1=read(&mut c,LAST,0,save1);
    let m2=read(&mut c,LAST,0,save2);
    let check=dispatch(&mut c,1,m1,m2);
    let epoch=read(&mut c,EPOCH,0,check);
    c[0]=Op::Const{dst:3,value:0,next:epoch};
    let first=constant(&mut c,EPOCH,1,reset);
    (c,first,admit)
}
fn customer(i:usize,fee:i64)->(Vec<Op>,usize,usize){
    let (mut c,e)=batch_buyer(i);
    let draw=c.iter().enumerate().filter_map(|(pc,o)|matches!(o,Op::DrawCompute{..}).then_some(pc)).collect::<Vec<_>>();
    assert_eq!(draw.len(),1);let draw=draw[0];
    let gate=match c[draw]{Op::DrawCompute{next,..}=>next,_=>unreachable!()};
    let halt=emit(&mut c,Op::Halt);
    let b=dispatch(&mut c,-1,halt,gate);
    let epoch=read(&mut c,EPOCH,0,b);
    c[draw]=Op::DrawCompute{amount:0,next:epoch};
    let repeat=dispatch(&mut c,1,e,halt);
    let repeat=read(&mut c,EPOCH,0,repeat);
    let receipt=buyer_key(i,RECEIPT);
    let writes=c.iter().filter_map(|op|if let Op::Const{dst:3,value,next}=op{
        if *value==receipt&&matches!(c[*next],Op::Write{address:3,value:0,..}){return Some(*next);}None
    }else{None}).collect::<Vec<_>>();
    assert_eq!(writes.len(),2);
    for w in writes{c[w]=Op::Write{address:3,value:0,next:repeat};}
    if fee!=KNOWLEDGE_PRICE{
        let mut n=0;
        for op in &mut c{if let Op::Const{dst:3,value,..}=op{if *value==KNOWLEDGE_PRICE{*value=fee;n+=1;}}}
        assert_eq!(n,1);
    }
    (c,e,draw)
}
#[derive(Default)]
struct Episode{
    seen:Vec<i64>,offer:Option<i64>,model:Option<i64>,
    paid:[u64;BUYERS],wakes:[u64;BUYERS],rows:[usize;BUYERS],receipt:[Option<i64>;BUYERS],
}
fn renewal_cases(cases:&[(i64,i64,bool)],feedback:bool){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let histories:[Vec<[i64;4]>;2]=std::array::from_fn(|i|inputs.iter().map(|&v|{
        let [a,x,y]=v;[a,x,y,if i==0{if a==y{x}else{a}}else{oracle(2,3,6,v)}]
    }).collect());
    let direct:[u64;2]=std::array::from_fn(|i|self_search(&histories[i]).0);
    for &(fee,budget,renew) in cases{
        let (sc,se,admit)=seller(budget,feedback);
        let mut w=World::with_strict_capacity(1024,4096,5120);
        let mut p=Process::new(1,sc.clone(),START_CAPITAL);p.pc=se;w.load(p).unwrap();
        let mut codes=vec![];let mut draws=vec![];
        for i in 0..BUYERS{
            let (bc,be,draw)=customer(i,fee);let mut p=Process::new(2+i as u64,bc.clone(),CAPITAL);p.pc=be;
            w.load(p).unwrap();codes.push(bc);draws.push(draw);
        }
        let mut episodes:[Episode;2]=std::array::from_fn(|_|Episode::default());
        let mut epoch=0_i64;let mut active=0_usize;
        let mut seller_steps=0_u64;let mut buyer_steps=[0_u64;BUYERS];
        let mut close_wakes=[0_u64;BUYERS];let mut cells=0;let mut units=0;let mut second_balance=None;let mut gate_balance=None;let mut second_min=None::<u64>;let mut first_second_receipt=None::<u64>;let mut final_sample=None::<u64>;let mut net_change=None::<i64>;let mut profit_flag=None::<i64>;
        loop{
            let before=w.process(1).unwrap().credits;
            let pool=w.available_compute_pool();
            let cb:[u64;BUYERS]=std::array::from_fn(|i|w.process(2+i as u64).unwrap().credits);
            if !w.step(){break;}
            let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
            cells=cells.max(w.used_cells());units=units.max(w.occupied_units());
            if ev.process==1{
                seller_steps+=1;assert_eq!(pool,w.available_compute_pool());
                let mut transferred=0;
                for i in 0..BUYERS{
                    let now=w.process(2+i as u64).unwrap().credits;
                    if now>cb[i]{
                        assert_eq!((cb[i],now),(0,1));assert_eq!(w.process(2+i as u64).unwrap().pc,draws[i]);
                        transferred+=1;
                        if epoch==-1{close_wakes[i]+=1;}else{
                            let ep=&mut episodes[active];assert!(ep.model.is_some());ep.wakes[i]+=1;assert_eq!(ep.wakes[i],1);
                        }
                    }
                }
                assert_eq!(w.process(1).unwrap().credits,before-1-transferred);
                if epoch==1 {
                    if let Op::SenseOwnCredits{next,..}=sc[ev.pc] {
                        if matches!(sc[next],Op::Const{value,..} if value==budget) {
                            assert!(gate_balance.replace(before).is_none());
                            assert_eq!(before>=budget as u64,renew);
                        }
                    }
                }
                if feedback&&epoch==2&&matches!(sc[ev.pc],Op::SenseOwnCredits{..}){
                    assert!(episodes[1].receipt.iter().all(|x|*x==Some(1)));
                    assert!(final_sample.replace(before).is_none());
                }
                if ev.pc==admit{assert!(epoch>0);episodes[active].seen.push(w.cell(ID).unwrap());}
                if let EventKind::CellWritten{key,value}=&ev.kind{
                    match *key{
                        EPOCH=>{
                            assert!(matches!((epoch,*value),(0,1)|(1,2)|(1,-1)));
                            if epoch==1{
                                assert!(episodes[0].receipt.iter().all(|x|*x==Some(1)));
                                for i in 0..BUYERS{
                                    let p=w.process(2+i as u64).unwrap();assert_eq!(p.credits,0);
                                    assert!(!p.stopped);assert_eq!(p.pc,draws[i]);
                                    check_rows(&w,buyer_key(i,V_BEGIN),&histories[0]);
                                }
                                check_rows(&w,BEGIN,&histories[0]);
                                if *value==2{assert!(renew);assert!(before>=budget as u64-10);second_balance=Some(before-1);}
                                else{assert!(!renew);assert!(before<budget as u64);}
                            }
                            epoch=*value;
                            if epoch>0{
                                active=(epoch-1) as usize;
                                install_rows(&mut w,BEGIN,&histories[active]);
                                for i in 0..BUYERS{install_rows(&mut w,buyer_key(i,V_BEGIN),&histories[active]);}
                            }
                        },
                        OFFER if *value!=0=>{
                            assert_eq!(*value,1);let ep=&mut episodes[active];assert!(ep.offer.replace(*value).is_none());
                            let (ids,fits)=expected(&histories[active]);let want=fits[0];
                            assert_eq!(w.cell(LAST),Some(want));let length=ids.iter().position(|&x|x==want).unwrap()+1;
                            assert_eq!(ep.seen,ids[..length]);
                        },
                        CAPITAL_BEFORE=>{
                            assert!(feedback&&epoch==1);let g=gate_balance.unwrap() as i64;assert!(*value==g||*value==g-1);
                        },
                        NET_CHANGE=>{
                            assert!(feedback&&epoch==2);assert_eq!(*value,final_sample.unwrap() as i64-gate_balance.unwrap() as i64);assert!(net_change.replace(*value).is_none());
                        },
                        POSITIVE_RETURN=>{
                            assert!(feedback&&epoch==2);assert_eq!(*value,i64::from(net_change.unwrap()>0));assert!(profit_flag.replace(*value).is_none());
                        },
                        MODEL_ONE|MODEL_TWO=>{
                            assert_eq!(*key,if active==0{MODEL_ONE}else{MODEL_TWO});
                            let ep=&mut episodes[active];assert!(ep.offer.is_some());
                            assert_eq!(Some(*value),w.cell(LAST));assert!(ep.model.replace(*value).is_none());
                        },
                        _=>{},
                    }
                }
            }else{
                let i=(ev.process-2) as usize;assert!(i<BUYERS);buyer_steps[i]+=1;
                let ep=&mut episodes[active];let gain=w.process(1).unwrap().credits-before;
                if gain>0{if epoch==2&&first_second_receipt.is_none(){first_second_receipt=Some(before);}assert!(fee>0&&epoch>0);assert_eq!(gain,fee as u64);assert_eq!(ep.rows[i],27);assert!(ep.receipt[i].is_none());ep.paid[i]+=gain;}
                if let EventKind::CellWritten{key,value}=&ev.kind{
                    if *key==buyer_key(i,S_VALID)&&*value==1{
                        assert!(epoch>0&&ep.wakes[i]==1);assert_eq!(ep.receipt[i],None);
                        let row=histories[active][ep.rows[i]];
                        assert_eq!(w.cell(buyer_key(i,V_PTR)),Some(buyer_key(i,V_BEGIN)+4*ep.rows[i] as i64));
                        assert_eq!(w.cell(buyer_key(i,S_NEW)),ep.model);
                        assert_eq!(w.cell(buyer_key(i,S_OUT)),Some(row[3]));ep.rows[i]+=1;
                    }
                    if *key==buyer_key(i,RECEIPT){
                        assert!(epoch>0);assert_eq!(*value,1);assert_eq!(ep.rows[i],27);
                        assert_eq!(ep.paid[i],fee as u64);
                        assert!(ep.receipt[i].replace(*value).is_none());
                    }
                }
            }
            if epoch==2{let now=w.process(1).unwrap().credits;second_min=Some(second_min.map_or(now,|old|old.min(now)));}
            assert_eq!(w.total_compute_inventory(),Some(START_CAPITAL+BUYERS as u64*CAPITAL-seller_steps-buyer_steps.iter().sum::<u64>()));
        }
        let rounds=if renew{2}else{1};assert_eq!(epoch,if renew{2}else{-1});assert!(gate_balance.is_some());
        let mut total_paid=0_u64;let mut total_wakes=0_u64;
        for ep in &episodes[..rounds]{
            assert_eq!(ep.rows,[27;BUYERS]);assert_eq!(ep.receipt,[Some(1);BUYERS]);assert_eq!(ep.wakes,[1;BUYERS]);
            total_paid+=ep.paid.iter().sum::<u64>();total_wakes+=ep.wakes.iter().sum::<u64>();
        }
        total_wakes+=close_wakes.iter().sum::<u64>();
        assert_eq!(close_wakes,if renew{[0;BUYERS]}else{[1;BUYERS]});
        assert_eq!(w.cell(MODEL_ONE),episodes[0].model);assert_eq!(w.cell(MODEL_TWO),episodes[1].model);
        if renew{assert_ne!(episodes[0].model,episodes[1].model);}
        if feedback&&renew{
            let net=net_change.unwrap();assert_eq!(w.cell(NET_CHANGE),Some(net));assert_eq!(profit_flag,Some(i64::from(fee==10000)));
            assert_eq!(w.cell(POSITIVE_RETURN),profit_flag);
            println!("U32D FEEDBACK fee={fee} baseline={:?} end_sample={final_sample:?} net={net} positive={profit_flag:?}",w.cell(CAPITAL_BEFORE));
        }else{assert!(net_change.is_none()&&profit_flag.is_none());}
        assert_eq!(w.available_compute_pool(),0);
        let seller_final=w.process(1).unwrap().credits;
        assert_eq!(seller_final,START_CAPITAL+total_paid-seller_steps-total_wakes);
        assert!(w.process(1).unwrap().stopped);assert_eq!(w.process(1).unwrap().code.nodes,sc);
        let mut buyer_costs=[0_u64;BUYERS];
        for i in 0..BUYERS{
            let p=w.process(2+i as u64).unwrap();assert!(p.stopped);assert_eq!(p.code.nodes,codes[i]);
            let paid=episodes.iter().map(|ep|ep.paid[i]).sum::<u64>();
            let wakes=episodes.iter().map(|ep|ep.wakes[i]).sum::<u64>()+close_wakes[i];
            assert_eq!(p.credits,CAPITAL+wakes-paid-buyer_steps[i]);buyer_costs[i]=CAPITAL-p.credits;
            assert!(buyer_costs[i]<direct[..rounds].iter().sum::<u64>());
            check_rows(&w,buyer_key(i,V_BEGIN),&histories[rounds-1]);
        }
        check_rows(&w,BEGIN,&histories[rounds-1]);
        let spent=seller_steps+buyer_steps.iter().sum::<u64>();let reference=BUYERS as u64*direct[..rounds].iter().sum::<u64>();
        assert!(spent<reference);
        println!("U32 RENEWAL CASE fee={fee} budget={budget} renew={renew} rounds={rounds} gate_balance={gate_balance:?} models={:?} second_balance={second_balance:?} second_min={second_min:?} first_second_receipt={first_second_receipt:?} gate_to_receipt_spend={:?} seller_steps={seller_steps} paid={total_paid} seller_final={seller_final} buyer_steps={buyer_steps:?} buyer_costs={buyer_costs:?} direct={direct:?} world_spent={spent} self_search_reference={reference} cells={cells} units={units}",episodes.iter().map(|ep|ep.model).collect::<Vec<_>>(),gate_balance.zip(first_second_receipt).map(|(g,r)|g-r));
        assert_eq!(total_paid,fee as u64*BUYERS as u64*rounds as u64);
        assert_eq!(second_balance.is_some(),renew);
        if fee==0{assert!(seller_final<START_CAPITAL);}
        if renew{assert!(seller_final>START_CAPITAL);assert!(second_min.unwrap()>0);assert!(first_second_receipt.is_some());}else{assert!(second_min.is_none());assert!(first_second_receipt.is_none());}
    }
    println!("U32 RENEWAL NATIVE cases={} repeated_seller=true repeated_buyers=true host_topup=false",cases.len());
}

#[test]
fn u32a_revenue_funded_knowledge_renewal(){
    renewal_cases(&[(KNOWLEDGE_PRICE,SECOND_BUDGET,true),(0,SECOND_BUDGET,false)],false);
}

#[test]
fn u32b_causal_revenue_threshold(){
    renewal_cases(&[(8000,SECOND_BUDGET,false),(9000,SECOND_BUDGET,false),(9500,SECOND_BUDGET,true)],false);
}

#[test]
fn u32c_working_capital_vs_fixed_gate(){
    renewal_cases(&[(9000,SECOND_BUDGET,false),(9000,49000,true),(8000,49000,false)],false);
}

#[test]
fn u32d_native_realized_capital_feedback(){
    renewal_cases(&[(9000,49000,true),(9500,49000,true),(10000,49000,true)],true);
}
