//! U32a: one native seller, two different discoveries, reused buyers.
use super::*;
const EPOCH:i64=116;const MODEL_ONE:i64=117;const MODEL_TWO:i64=118;
const CAPITAL_BEFORE:i64=119;const NET_CHANGE:i64=120;const POSITIVE_RETURN:i64=121;
const MODEL_THREE:i64=122;
const EXPLORATION_RESERVE:i64=17000;
const ADAPTIVE_RESERVE:i64=123;
const SECOND_BUDGET:i64=50000;const START_CAPITAL:u64=25000;
fn seller(budget:i64,feedback:bool,mode:u8)->(Vec<Op>,usize,usize,Option<usize>){
    let (mut c,entry,admit)=first_fit_graph(false);
    let original=c.clone();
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
    let (third_reset,trial_entry,trial_admit)=if mode>=5{
        let base=c.len();
        for op in original{
            c.push(match op{
                Op::Halt=>Op::Halt,
                Op::Const{dst,value,next}=>Op::Const{dst,value,next:base+next},
                Op::Read{dst,address,next}=>Op::Read{dst,address,next:base+next},
                Op::Write{address,value,next}=>Op::Write{address,value,next:base+next},
                Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:base+next},
                Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:base+next},
                Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:base+next},
                Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:base+nonzero,zero:base+zero},
                _=>panic!("unsupported exploratory search opcode"),
            });
        }
        let op=c[base+admit].clone();
        let actual=emit(&mut c,op);
        let branch=emit(&mut c,Op::Branch{test:2,nonzero:close,zero:actual});
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:branch});
        let limit=if mode>=7{read(&mut c,ADAPTIVE_RESERVE,1,cmp)}else{emit(&mut c,Op::Const{dst:1,value:EXPLORATION_RESERVE,next:cmp})};
        c[base+admit]=Op::SenseOwnCredits{dst:0,next:limit};
        let mut start=base+entry;
        for i in 0..BUYERS{start=constant(&mut c,buyer_key(i,RECEIPT),0,start);}
        if mode>=7{
            let save=write(&mut c,ADAPTIVE_RESERVE,0,start);
            let fixed=constant(&mut c,ADAPTIVE_RESERVE,EXPLORATION_RESERVE,start);
            let sub=emit(&mut c,Op::Sub{dst:0,lhs:1,rhs:0,next:save});
            let base_value=emit(&mut c,Op::Const{dst:1,value:EXPLORATION_RESERVE,next:sub});
            let four=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:0,next:base_value});
            let twice=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:0,next:four});
            let branch=emit(&mut c,Op::Branch{test:2,nonzero:twice,zero:fixed});
            let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:branch});
            let zero=emit(&mut c,Op::Const{dst:1,value:0,next:cmp});
            start=read(&mut c,NET_CHANGE,0,zero);
        }
        (start,Some(base),Some(actual))
    }else{(reset,None,None)};
    let second=constant(&mut c,EPOCH,2,reset);
    let admitted=if feedback{write(&mut c,CAPITAL_BEFORE,0,second)}else{second};
    let b=emit(&mut c,Op::Branch{test:2,nonzero:close,zero:admitted});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let limit=emit(&mut c,Op::Const{dst:1,value:budget,next:cmp});
    let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:limit});
    let finish=if feedback{
        let after=if mode!=0{
            let third=constant(&mut c,EPOCH,3,third_reset);
            let b=emit(&mut c,Op::Branch{test:2,nonzero:close,zero:third});
            let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
            let limit=emit(&mut c,Op::Const{dst:1,value:budget,next:cmp});
            let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:limit});
            let check=if mode==1||mode==3{emit(&mut c,Op::Branch{test:0,nonzero:sense,zero:close})}else{emit(&mut c,Op::Const{dst:3,value:0,next:sense})};
            read(&mut c,POSITIVE_RETURN,0,check)
        }else{halt};
        let flag=write(&mut c,POSITIVE_RETURN,2,after);
        let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:1,rhs:0,next:flag});
        let zero=emit(&mut c,Op::Const{dst:1,value:0,next:cmp});
        let net=write(&mut c,NET_CHANGE,0,zero);
        let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:net});
        let baseline=read(&mut c,CAPITAL_BEFORE,1,sub);
        emit(&mut c,Op::SenseOwnCredits{dst:0,next:baseline})
    }else{halt};
    let finish=if mode!=0{dispatch(&mut c,2,finish,halt)}else{finish};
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
    let m2=if mode!=0{let save3=write(&mut c,MODEL_THREE,0,broadcast);let m3=read(&mut c,LAST,0,save3);dispatch(&mut c,2,m2,m3)}else{m2};
    let check=dispatch(&mut c,1,m1,m2);
    let epoch=read(&mut c,EPOCH,0,check);
    c[0]=Op::Const{dst:3,value:0,next:epoch};
    let first=constant(&mut c,EPOCH,1,reset);
    if let Some(base)=trial_entry{c[base]=Op::Const{dst:3,value:0,next:epoch};}
    (c,first,admit,trial_admit)
}
fn customer(i:usize,fee:i64,mode:u8)->(Vec<Op>,usize,usize){
    let (mut c,e)=batch_buyer(i);
    let draw=c.iter().enumerate().filter_map(|(pc,o)|matches!(o,Op::DrawCompute{..}).then_some(pc)).collect::<Vec<_>>();
    assert_eq!(draw.len(),1);let draw=draw[0];
    let gate=match c[draw]{Op::DrawCompute{next,..}=>next,_=>unreachable!()};
    let halt=emit(&mut c,Op::Halt);
    let b=dispatch(&mut c,-1,halt,gate);
    let epoch=read(&mut c,EPOCH,0,b);
    c[draw]=Op::DrawCompute{amount:0,next:epoch};
    let more=if mode!=0{dispatch(&mut c,2,e,halt)}else{halt};
    let repeat=dispatch(&mut c,1,e,more);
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
fn renewal_cases(cases:&[(i64,i64,bool)],feedback:bool,mode:u8){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let histories:[Vec<[i64;4]>;3]=std::array::from_fn(|i|inputs.iter().map(|&v|{
        let [a,x,y]=v;[a,x,y,if i==0{if a==y{x}else{a}}else if i==1{oracle(2,3,6,v)}else if mode==3||mode==4||mode==5||mode==7{oracle(1,4,3,v)}else{oracle(2,3,5,v)}]
    }).collect());
    let direct:[u64;3]=std::array::from_fn(|i|self_search(&histories[i]).0);
    for &(fee,budget,renew) in cases{
        let third=mode!=0&&(fee==10000||((mode==2||mode==4||mode==5||mode==7)&&fee==9500));
        let attempt=third||mode==6||mode==8;
        let (sc,se,admit,trial_admit)=seller(budget,feedback,mode);
        let mut w=World::with_strict_capacity(1024,4096,5120);
        let mut p=Process::new(1,sc.clone(),START_CAPITAL);p.pc=se;w.load(p).unwrap();
        let mut codes=vec![];let mut draws=vec![];
        for i in 0..BUYERS{
            let (bc,be,draw)=customer(i,fee,mode);let mut p=Process::new(2+i as u64,bc.clone(),CAPITAL);p.pc=be;
            w.load(p).unwrap();codes.push(bc);draws.push(draw);
        }
        let mut episodes:[Episode;3]=std::array::from_fn(|_|Episode::default());
        let mut epoch=0_i64;let mut active=0_usize;
        let mut seller_steps=0_u64;let mut buyer_steps=[0_u64;BUYERS];
        let mut close_wakes=[0_u64;BUYERS];let mut cells=0;let mut units=0;let mut second_balance=None;let mut gate_balance=None;let mut second_min=None::<u64>;let mut first_second_receipt=None::<u64>;let mut final_sample=None::<u64>;let mut net_change=None::<i64>;let mut profit_flag=None::<i64>;let mut profit_read=false;let mut third_start=None::<u64>;let mut trial_samples=0;let mut last_trial_sample=None::<u64>;let mut abort_balance=None::<u64>;let mut adaptive_reserve=None::<i64>;let mut reserve_reads=0;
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
                if feedback&&epoch==2&&final_sample.is_none()&&matches!(sc[ev.pc],Op::SenseOwnCredits{..}){
                    assert!(episodes[1].receipt.iter().all(|x|*x==Some(1)));
                    assert!(final_sample.replace(before).is_none());
                }
                if let EventKind::CellRead{key,..}=&ev.kind{if *key==POSITIVE_RETURN{assert!(mode!=0&&epoch==2&&!profit_read);assert!(profit_flag.is_some());profit_read=true;}}
                if let EventKind::CellRead{key,..}=&ev.kind{if *key==ADAPTIVE_RESERVE{assert!(mode>=7&&epoch==3);assert_eq!(w.cell(ADAPTIVE_RESERVE),adaptive_reserve);assert!(last_trial_sample.is_some());reserve_reads+=1;}}
                if mode>=5&&epoch==3&&matches!(sc[ev.pc],Op::SenseOwnCredits{..}){trial_samples+=1;last_trial_sample=Some(before-1);}
                if ev.pc==admit||trial_admit==Some(ev.pc){assert!(epoch>0);if trial_admit==Some(ev.pc){assert!(last_trial_sample.unwrap()>=adaptive_reserve.unwrap_or(EXPLORATION_RESERVE) as u64);}episodes[active].seen.push(w.cell(ID).unwrap());}
                if let EventKind::CellWritten{key,value}=&ev.kind{
                    match *key{
                        EPOCH=>{
                            assert!(matches!((epoch,*value),(0,1)|(1,2)|(1,-1)|(2,3)|(2,-1)|(3,-1)));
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
                            if epoch==2{
                                assert!(mode!=0&&profit_read);assert_eq!(*value,if attempt{3}else{-1});
                                assert!(episodes[1].receipt.iter().all(|x|*x==Some(1)));
                                for i in 0..BUYERS{let p=w.process(2+i as u64).unwrap();assert_eq!(p.credits,0);assert!(!p.stopped);assert_eq!(p.pc,draws[i]);check_rows(&w,buyer_key(i,V_BEGIN),&histories[1]);}
                                check_rows(&w,BEGIN,&histories[1]);
                                if attempt{third_start=Some(before-1);assert!(before>=budget as u64-10);if mode==1||mode==3{assert_eq!(profit_flag,Some(1));}}
                            }
                            if epoch==3{assert!(mode==6||mode==8);assert_eq!(*value,-1);assert!(episodes[2].offer.is_none());assert!(last_trial_sample.unwrap()<adaptive_reserve.unwrap_or(EXPLORATION_RESERVE) as u64);abort_balance=Some(before-1);for i in 0..BUYERS{let p=w.process(2+i as u64).unwrap();assert_eq!(p.credits,0);assert_eq!(p.pc,draws[i]);}}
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
                        ADAPTIVE_RESERVE=>{
                            assert!(mode>=7&&epoch==3);assert_eq!(*value,EXPLORATION_RESERVE+4*(-net_change.unwrap()).max(0));assert!(adaptive_reserve.replace(*value).is_none());
                        },
                        CAPITAL_BEFORE=>{
                            assert!(feedback&&epoch==1);let g=gate_balance.unwrap() as i64;assert_eq!(*value,g-1);
                        },
                        NET_CHANGE=>{
                            assert!(feedback&&epoch==2);assert_eq!(*value,final_sample.unwrap() as i64-gate_balance.unwrap() as i64);assert!(net_change.replace(*value).is_none());
                        },
                        POSITIVE_RETURN=>{
                            assert!(feedback&&epoch==2);assert_eq!(*value,i64::from(net_change.unwrap()>0));assert!(profit_flag.replace(*value).is_none());
                        },
                        MODEL_ONE|MODEL_TWO|MODEL_THREE=>{
                            assert_eq!(*key,[MODEL_ONE,MODEL_TWO,MODEL_THREE][active]);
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
        let rounds=if third{3}else if renew{2}else{1};assert_eq!(epoch,if third{3}else if renew&&mode==0{2}else{-1});assert!(gate_balance.is_some());
        let mut total_paid=0_u64;let mut total_wakes=0_u64;
        for ep in &episodes[..rounds]{
            assert_eq!(ep.rows,[27;BUYERS]);assert_eq!(ep.receipt,[Some(1);BUYERS]);assert_eq!(ep.wakes,[1;BUYERS]);
            total_paid+=ep.paid.iter().sum::<u64>();total_wakes+=ep.wakes.iter().sum::<u64>();
        }
        total_wakes+=close_wakes.iter().sum::<u64>();
        assert_eq!(close_wakes,if third||(renew&&mode==0){[0;BUYERS]}else{[1;BUYERS]});
        assert_eq!(w.cell(MODEL_ONE),episodes[0].model);assert_eq!(w.cell(MODEL_TWO),episodes[1].model);
        if renew{assert_ne!(episodes[0].model,episodes[1].model);}
        assert_eq!(w.cell(MODEL_THREE),episodes[2].model);
        if third{assert_ne!(episodes[2].model,episodes[0].model);assert_ne!(episodes[2].model,episodes[1].model);}
        assert_eq!(profit_read,mode!=0);
        if feedback&&renew{
            let net=net_change.unwrap();assert_eq!(w.cell(NET_CHANGE),Some(net));assert_eq!(profit_flag,Some(i64::from(fee==10000)));
            assert_eq!(w.cell(POSITIVE_RETURN),profit_flag);
            println!("U32D FEEDBACK fee={fee} baseline={:?} end_sample={final_sample:?} net={net} positive={profit_flag:?}",w.cell(CAPITAL_BEFORE));
        }else{assert!(net_change.is_none()&&profit_flag.is_none());}
        assert_eq!(w.available_compute_pool(),0);
        let seller_final=w.process(1).unwrap().credits;
        assert_eq!(seller_final,START_CAPITAL+total_paid-seller_steps-total_wakes);
        if mode==4{assert!(seller_final as i64>third_start.unwrap() as i64);assert!(seller_final>50089);}
        if mode==3{assert_eq!(seller_final,50089);}
        if mode>=5{
            let (ids,_)=expected(&histories[2]);assert_eq!(episodes[2].seen,ids[..episodes[2].seen.len()]);
            assert!(trial_samples>0);assert!(seller_final>=15000);
            if mode==5||mode==7{assert!(seller_final>50089);assert!(abort_balance.is_none());assert_eq!(trial_samples,episodes[2].seen.len());}
            else{assert!(abort_balance.is_some());assert_eq!(trial_samples,episodes[2].seen.len()+1);assert_eq!(episodes[2].paid,[0;BUYERS]);assert_eq!(episodes[2].wakes,[0;BUYERS]);assert_eq!(episodes[2].rows,[0;BUYERS]);assert!(episodes[2].receipt.iter().all(Option::is_none));}
            println!("U32G TRIAL mode={mode} samples={trial_samples} admitted={} last_sample={last_trial_sample:?} abort_balance={abort_balance:?} final={seller_final}",episodes[2].seen.len());
        }
        if mode>=7{assert_eq!(reserve_reads,trial_samples);assert_eq!(adaptive_reserve,Some(24552));if mode==8{assert!(seller_final>=23000);assert!(seller_final>16857);}println!("U32H ADAPTIVE mode={mode} reserve={adaptive_reserve:?} reads={reserve_reads} final={seller_final}");}
        if mode!=0{println!("U32E DECISION mode={mode} fee={fee} third={third} profit_read={profit_read} third_start={third_start:?} third_net={:?} final={seller_final}",third_start.map(|start|seller_final as i64-start as i64));}
        assert!(w.process(1).unwrap().stopped);assert_eq!(w.process(1).unwrap().code.nodes,sc);
        let mut buyer_costs=[0_u64;BUYERS];
        for i in 0..BUYERS{
            let p=w.process(2+i as u64).unwrap();assert!(p.stopped);assert_eq!(p.code.nodes,codes[i]);
            let paid=episodes.iter().map(|ep|ep.paid[i]).sum::<u64>();
            let wakes=episodes.iter().map(|ep|ep.wakes[i]).sum::<u64>()+close_wakes[i];
            assert_eq!(p.credits,CAPITAL+wakes-paid-buyer_steps[i]);buyer_costs[i]=CAPITAL-p.credits;
            assert!(buyer_costs[i]<direct[..rounds].iter().sum::<u64>());
            check_rows(&w,buyer_key(i,V_BEGIN),&histories[if attempt{2}else{rounds-1}]);
        }
        check_rows(&w,BEGIN,&histories[if attempt{2}else{rounds-1}]);
        let spent=seller_steps+buyer_steps.iter().sum::<u64>();let reference=BUYERS as u64*direct[..rounds].iter().sum::<u64>();
        assert!(spent<reference);
        println!("U32 RENEWAL CASE fee={fee} budget={budget} renew={renew} rounds={rounds} gate_balance={gate_balance:?} models={:?} second_balance={second_balance:?} second_min={second_min:?} first_second_receipt={first_second_receipt:?} gate_to_receipt_spend={:?} seller_steps={seller_steps} paid={total_paid} seller_final={seller_final} buyer_steps={buyer_steps:?} buyer_costs={buyer_costs:?} direct={direct:?} world_spent={spent} self_search_reference={reference} cells={cells} units={units}",episodes.iter().map(|ep|ep.model).collect::<Vec<_>>(),gate_balance.zip(first_second_receipt).map(|(g,r)|g-r));
        assert_eq!(total_paid,fee as u64*BUYERS as u64*rounds as u64);
        assert_eq!(second_balance.is_some(),renew);
        if fee==0{assert!(seller_final<START_CAPITAL);}
        if renew{if mode!=6&&mode!=8{assert!(seller_final>START_CAPITAL);}assert!(second_min.unwrap()>0);assert!(first_second_receipt.is_some());}else{assert!(second_min.is_none());assert!(first_second_receipt.is_none());}
    }
    println!("U32 RENEWAL NATIVE cases={} repeated_seller=true repeated_buyers=true host_topup=false",cases.len());
}

#[test]
fn u32a_revenue_funded_knowledge_renewal(){
    renewal_cases(&[(KNOWLEDGE_PRICE,SECOND_BUDGET,true),(0,SECOND_BUDGET,false)],false,0);
}

#[test]
fn u32b_causal_revenue_threshold(){
    renewal_cases(&[(8000,SECOND_BUDGET,false),(9000,SECOND_BUDGET,false),(9500,SECOND_BUDGET,true)],false,0);
}

#[test]
fn u32c_working_capital_vs_fixed_gate(){
    renewal_cases(&[(9000,SECOND_BUDGET,false),(9000,49000,true),(8000,49000,false)],false,0);
}

#[test]
fn u32d_native_realized_capital_feedback(){
    renewal_cases(&[(9000,49000,true),(9500,49000,true),(10000,49000,true)],true,0);
}

#[test]
fn u32e_realized_feedback_controls_third_episode(){
    renewal_cases(&[(9000,49000,true),(9500,49000,true),(10000,49000,true)],true,1);
    renewal_cases(&[(9500,49000,true)],true,2);
}

#[test]
fn u32f_task_shift_counterexample(){
    renewal_cases(&[(9500,49000,true)],true,3);
    renewal_cases(&[(9500,49000,true)],true,4);
}

#[test]
fn u32g_bounded_paid_exploration(){
    renewal_cases(&[(9500,49000,true)],true,5);
    renewal_cases(&[(9500,49000,true)],true,6);
}

#[test]
fn u32h_loss_conditioned_exploration_reserve(){
    renewal_cases(&[(9500,49000,true)],true,7);
    renewal_cases(&[(9500,49000,true)],true,8);
}
