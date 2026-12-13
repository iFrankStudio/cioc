//! U26e: paid reactivation of a revoked executable structure on fresh evidence.
use cl0_world::{EventKind,Intervention,Op,Origin,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu26d_executable_revocation.rs"]
mod revocation;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
}
const READY:i64=407;const RESULT:i64=408;const VALID:i64=409;
const ROLLED:i64=415;const DONE:i64=416;const ADOPT:i64=262;
const PHASE:i64=440;const REQ:i64=441;const RESP:i64=442;
const OL:i64=443;const NL:i64=444;const INTENT:i64=445;const FINAL:i64=446;
const NEW_TASK:i64=447;const LOG:i64=450;
const BUDGET:u64=5_000_000;
const HELD:[[i64;3];3]=[[11,-8,11],[7,-3,7],[-8,9,-8]];
const REVIEW:[[i64;3];3]=[[6,-2,6],[-4,7,-4],[5,2,5]];
const FRESH:[i64;3]=[12,-5,12];
fn emit(c:&mut Vec<Op>,op:Op)->usize{let i=c.len();c.push(op);i}
fn read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});emit(c,Op::Const{dst:3,value:key,next:r})
}
fn write(c:&mut Vec<Op>,key:i64,value:usize,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value,next});emit(c,Op::Const{dst:3,value:key,next:w})
}
fn constant(c:&mut Vec<Op>,key:i64,value:i64,next:usize)->usize{
    let w=write(c,key,0,next);emit(c,Op::Const{dst:0,value,next:w})
}
fn compare(c:&mut Vec<Op>,key:i64,value:i64,lt:bool,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:if lt{yes}else{no},zero:if lt{no}else{yes}});
    let d=emit(c,if lt{Op::LessThan{dst:2,lhs:0,rhs:1,next:b}}else{Op::Sub{dst:2,lhs:0,rhs:1,next:b}});
    let v=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,v)
}
fn inc(c:&mut Vec<Op>,key:i64,next:usize)->usize{
    let w=write(c,key,0,next);let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let v=emit(c,Op::Const{dst:1,value:1,next:a});read(c,key,0,v)
}
fn mismatch(c:&mut Vec<Op>,response:i64,pred:i64,loss:i64,next:usize)->usize{
    let bad=inc(c,loss,next);
    let b=emit(c,Op::Branch{test:2,nonzero:bad,zero:next});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let p=read(c,pred,1,d);read(c,response,0,p)
}
struct Graph{code:Vec<Op>,entry:usize,edges:[usize;3],bases:[usize;3]}
fn graph()->Graph{graph_with_quotient(false)}
fn graph_with_quotient(compact:bool)->Graph{graph_with_shared(compact,false)}
fn graph_with_shared(compact:bool,shared:bool)->Graph{graph_with_scope(compact,shared,false)}
pub(crate) fn graph_with_scope(compact:bool,shared:bool,tier:bool)->Graph{
    let g=revocation::graph_with_scope(compact,shared,tier);let mut c=g.code;
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let commits=c.iter().filter_map(|op|{
        if let Op::Const{dst:0,value:1,next:a}=op{
            if let Op::Const{dst:3,value:VALID,next:w}=&c[*a]{
                if matches!(&c[*w],Op::Write{address:3,value:0,..}){return Some(*w);}
            }
        }None
    }).collect::<Vec<_>>();
    assert_eq!(commits.len(),1);
    let w=commits[0];let resume=match &c[w]{Op::Write{next,..}=>*next,_=>unreachable!()};
    let halt=emit(&mut c,Op::Halt);
    let final_commit=constant(&mut c,FINAL,1,halt);
    let adopt=constant(&mut c,ADOPT,1,final_commit);
    let ready=compare(&mut c,READY,1,false,adopt,halt);
    let phase=compare(&mut c,PHASE,1,false,ready,resume);
    c[w]=Op::Write{address:3,value:0,next:phase};
    let request=constant(&mut c,NEW_TASK,1,g.spec_entry);
    let phase=constant(&mut c,PHASE,1,request);
    let intent=constant(&mut c,INTENT,1,phase);
    let copy=write(&mut c,400,0,intent);let model=read(&mut c,221,0,copy);
    let old_bad=compare(&mut c,OL,2,true,final_commit,model);
    let unsupported=if tier{
        let request=constant(&mut c,201,1,final_commit);
        let scoped=compare(&mut c,114,1,false,request,final_commit);
        compare(&mut c,OL,2,true,final_commit,scoped)
    }else{final_commit};
    let mut next=compare(&mut c,NL,2,true,old_bad,unsupported);
    for i in (0..3_i64).rev(){
        let base=3000+5*i;
        let n=mismatch(&mut c,LOG+i,base+4,NL,next);
        let o=mismatch(&mut c,LOG+i,base+3,OL,n);
        let s=write(&mut c,LOG+i,0,o);let r=read(&mut c,RESP,0,s);
        next=constant(&mut c,REQ,i+1,r);
    }
    let invalid=compare(&mut c,ADOPT,0,false,next,halt);
    let rolled=compare(&mut c,ROLLED,1,false,invalid,halt);
    let gate=compare(&mut c,DONE,1,false,rolled,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:gate};
    let mut entry=g.entry;
    for (k,v) in [(PHASE,0),(REQ,0),(OL,0),(NL,0),(INTENT,0),(FINAL,0),(NEW_TASK,0)]{
        entry=constant(&mut c,k,v,entry);
    }
    Graph{code:c,entry,edges:g.edges,bases:g.bases}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Reply{Old,New,Outsider}
fn truth(r:Reply,[a,x,y]:[i64;3])->i64{match r{
    Reply::Old=>a,Reply::New=>if a==y{x}else{a},Reply::Outsider=>100}}
#[derive(Default)]
struct PhaseTrace{
    pcs:std::collections::BTreeSet<usize>,
    reads:std::collections::BTreeSet<i64>,
    writes:std::collections::BTreeSet<i64>,
    read_before_write:std::collections::BTreeSet<i64>,
    steps:u64,
}
#[derive(Default)]
struct Run{steps:u64,edits:usize,rolled:bool,first_reapply:Option<u64>,final_commit:Option<u64>,
    outputs:Vec<i64>,fresh:Option<i64>,responses:Vec<i64>,intent:bool,adopt:i64,ready:i64,
    loss:[i64;2],cells:usize,units:usize,phases:Vec<PhaseTrace>,buyer_steps:u64,paid:u64,wakes:u64,market_result:Option<i64>,market_ack:i64,seller_credit:u64,buyer_credit:u64,market_requests:usize,market_results:Vec<i64>,settlements:Vec<(i64,u64,u64)>,market_closed:bool,scoped:bool,deep_request:Option<u64>,customer_steps:[u64;3],customer_paid:[u64;3],customer_wakes:[u64;3]}
fn run(g:&Graph,history:&[[i64;4]],later:Reply,recheck:Reply,error:Option<usize>,budget:u64)->Run{
    run_observed(g,history,later,recheck,error,budget,false)
}
fn run_observed(g:&Graph,history:&[[i64;4]],later:Reply,recheck:Reply,error:Option<usize>,budget:u64,audit:bool)->Run{
    run_configured(g,history,later,recheck,error,budget,audit,None)
}
fn run_configured(g:&Graph,history:&[[i64;4]],later:Reply,recheck:Reply,error:Option<usize>,budget:u64,audit:bool,market:Option<Market>)->Run{
    run_configured_batch(g,history,later,recheck,error,budget,audit,market,false)
}
fn run_configured_batch(g:&Graph,history:&[[i64;4]],later:Reply,recheck:Reply,error:Option<usize>,budget:u64,audit:bool,market:Option<Market>,batch:bool)->Run{
    let mut w=if market.is_some(){World::with_strict_capacity(1024,4096,5120)}else{World::with_strict_capacity(320,2400,2720)}.with_native_executable_edit_trace();
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
    let customers=if batch{3}else{1};
    let initial=budget+if market.is_some(){BUYER_CREDIT*customers as u64}else{0};
    let repeated=market.is_some_and(|m|m.repeat.is_some());
    if let Some(m)=market{for i in 0..customers{
        let code=if batch{buyer_graph_batch(m,Some((i,(i as i64+1)*40+1)))}else{buyer_graph(m)};
        w.load(Process::new(2+i as u64,code,BUYER_CREDIT)).unwrap();
    }}
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:2000+(4*i+j) as i64,value:v}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        w.intervene(Intervention::SetCell{key:140+(row*6+d) as i64,value:i64::from(table[row*8..row*8+6].contains(&(d as i64)))}).unwrap();
    }}
    let mut r=Run::default();let mut phase=0_usize;
    if audit{r.phases=(0..8).map(|_|PhaseTrace::default()).collect();}
    let mut expected=g.code.clone();let mut probes=vec![];
    let mut diag=vec![];let mut reviewed=vec![];let mut feedback=vec![];
    loop{
        let before=w.process(1).unwrap().credits;
        let buyer_before=[2,3,4].map(|id|w.process(id).map(|p|p.credits));
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        if ev.process!=1{
            let m=market.expect("unexpected buyer");r.buyer_steps+=1;
            let i=(ev.process-2) as usize;assert!(i<customers);r.customer_steps[i]+=1;
            assert_eq!(ev.origin,Origin::Internal(ev.process));assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
            assert_eq!(w.total_compute_inventory(),Some(initial-r.steps-r.buyer_steps));
            let gain=w.process(1).unwrap().credits-before;
            let price=if r.market_ack==0{m.reward}else{m.repeat.map_or(0,|repeat|repeat.reward)} as u64;
            if gain>0{
                assert_eq!(gain,price);assert!(r.final_commit.is_some()&&r.fresh.is_some());
                if r.market_ack>0{assert_eq!(w.cell(MARKET_DONE),Some(r.market_ack));assert_eq!(r.market_results.len(),r.market_ack as usize);}
                if batch{assert_eq!(i,if r.market_ack<=40{0}else if r.market_ack<=80{1}else{2});}
                r.paid+=gain;r.customer_paid[i]+=gain;
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                assert_eq!(*key,MARKET_ACK);
                if batch{assert_eq!(i,if r.market_ack<=40{0}else if r.market_ack<=80{1}else{2});}
                let prior=r.market_ack;assert!(prior>=0);
                assert!(*value==-1||*value==prior+1);
                if prior>0{assert!(repeated);assert_eq!(w.cell(MARKET_DONE),Some(prior));assert_eq!(r.market_results.len(),prior as usize);}
                let previous_paid=r.settlements.last().map_or(0,|x|x.2);
                assert_eq!(r.paid-previous_paid,if *value>0{price}else{0});
                r.market_ack=*value;r.settlements.push((*value,w.process(1).unwrap().credits,r.paid));
            }
            continue;
        }
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-r.steps-r.buyer_steps));
        assert_eq!(ev.origin,Origin::Internal(1));
        for i in 0..customers{
            if let (Some(old),Some(p))=(buyer_before[i],w.process(2+i as u64)){
                if p.credits>old{assert_eq!((old,p.credits),(0,1));assert_eq!(before-w.process(1).unwrap().credits,2);r.wakes+=1;r.customer_wakes[i]+=1;
                    if batch{assert_eq!(r.market_ack,[0,41,81][i]);}
                }
            }
        }
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if audit{
            let p=&mut r.phases[phase];p.steps+=1;p.pcs.insert(ev.pc);
            match &ev.kind{
                EventKind::CellRead{key,..}=>{p.reads.insert(*key);if !p.writes.contains(key){p.read_before_write.insert(*key);}},
                EventKind::CellWritten{key,value}=>{
                    p.writes.insert(*key);
                    if *value==1&&matches!((phase,*key),(0,199)|(1,238)|(2,255)|(3,262)|(4,272)|(5,415)|(6,446)){phase+=1;}
                },
                _=>{},
            }
        }
        match &ev.kind{
            EventKind::ExecutableEdgePatched{node,before,after}=>{
                if r.scoped{assert_eq!(w.cell(201),Some(0));assert_eq!(w.cell(114),Some(1));assert_eq!(w.cell(199),Some(0));}
                assert!(r.edits<9);let j=r.edits%3;assert_eq!(*node,g.edges[j]);
                assert!(matches!(&expected[*node],Op::Const{next,..} if *next==*before));
                if (3..6).contains(&r.edits){
                    assert_eq!(w.cell(420+j as i64),Some(*after as i64));
                    assert_eq!(w.cell(ADOPT),Some(0));
                }else{
                    assert_eq!(*after,g.bases[j]+[1,1,0][j]);
                    if r.edits>=6{
                        assert!(r.rolled&&r.intent);assert_eq!(w.cell(ADOPT),Some(0));
                        if r.edits==6{r.first_reapply=Some(r.steps);}
                    }
                }
                expected[*node]=Op::Const{dst:3,value:0,next:*after};r.edits+=1;
            },
            EventKind::CellWritten{key,value}=>{
                assert!(![251,268,412,RESP].contains(key));
                if r.scoped{for (k,v) in [(113,1),(114,1),(112,0),(199,0),(200,1)]{assert_eq!(w.cell(k),Some(v));}}
                match (*key,*value){
                    (200,1)=>{
                        assert!(!r.scoped);assert_eq!(w.cell(114),Some(1));assert_eq!(w.cell(112),Some(0));assert_eq!(w.cell(199),Some(0));r.scoped=true;
                    },
                    (201,1)=>{
                        assert!(r.scoped&&r.rolled);assert_eq!(r.edits,6);assert_eq!(w.cell(ADOPT),Some(0));assert_eq!(w.cell(READY),Some(0));
                        assert_eq!(r.responses.len(),3);assert!(r.deep_request.replace(r.steps).is_none());
                    },
                    (250,n) if n>0=>{
                        let base=3000+5*(n-1);let row:[i64;5]=std::array::from_fn(|i|w.cell(base+i as i64).unwrap());
                        let v=truth(Reply::New,[row[0],row[1],row[2]]);
                        w.intervene(Intervention::SetCell{key:251,value:v}).unwrap();
                        probes.push(row);diag.push(v);
                    },
                    (264,n) if n>0=>{
                        let v=REVIEW[(n-1) as usize];
                        for (k,value) in [(222,v[0]),(223,v[1]),(224,v[2])]{w.intervene(Intervention::SetCell{key:k,value}).unwrap();}
                    },
                    (266,1)=>{
                        let v=truth(Reply::New,REVIEW[reviewed.len()]);
                        w.intervene(Intervention::SetCell{key:268,value:v}).unwrap();reviewed.push(v);
                    },
                    (410,n) if n>0=>{
                        let v=HELD[(n-1) as usize];
                        for (k,value) in [(401,v[0]),(402,v[1]),(403,v[2])]{w.intervene(Intervention::SetCell{key:k,value}).unwrap();}
                    },
                    (MARKET_TASK,n) if n>0=>{
                        assert!(market.is_some()&&r.market_ack==n&&r.fresh.is_some());
                        assert_eq!(w.cell(VALID),Some(0));assert_eq!(r.edits,9);assert_eq!(n,r.market_requests as i64+1);
                        assert_eq!(r.market_results.len(),r.market_requests);assert!(repeated||n==1);
                        assert!(w.process(1).unwrap().credits>=19000);
                        let v=market_input(n as usize,batch);assert!(!history.iter().any(|h|h[..3]==v));
                        assert!(!probes.iter().any(|h|h[..3]==v));assert!(!REVIEW.contains(&v)&&!HELD.contains(&v)&&v!=FRESH);
                        for (key,value) in [(401,v[0]),(402,v[1]),(403,v[2])]{w.intervene(Intervention::SetCell{key,value}).unwrap();}
                        r.market_requests+=1;
                    },
                    (MARKET_DONE,n) if n>0=>{
                        assert!(market.is_some()&&r.market_requests==n as usize);assert_eq!(w.cell(VALID),Some(1));
                        assert_eq!(r.market_results.len()+1,n as usize);
                        let result=w.cell(RESULT).unwrap();assert_eq!(result,truth(Reply::New,market_input(n as usize,batch)));
                        r.market_result=Some(result);r.market_results.push(result);
                    },
                    (MARKET_CLOSE,1)=>{assert!(repeated&&!r.market_closed);r.market_closed=true;}
                    (VALID,1)=>{
                        if r.scoped{assert_eq!(w.cell(201),Some(0));}
                        let p=w.cell(RESULT).unwrap();
                        if market.is_some()&&w.cell(MARKET_TASK).unwrap_or(0)>0{
                            assert_eq!(p,truth(Reply::New,market_input(r.market_requests,batch)));assert_eq!(w.cell(ADOPT),Some(1));
                        }else if w.cell(PHASE)==Some(1){
                            assert!(r.intent&&r.rolled);assert_eq!(r.edits,9);assert_eq!(w.cell(ADOPT),Some(0));
                            assert_eq!(p,truth(Reply::New,FRESH));assert!(r.fresh.replace(p).is_none());
                        }else{
                            let v=HELD[r.outputs.len()];assert_eq!(p,truth(Reply::New,v));
                            let label=truth(later,v);
                            w.intervene(Intervention::SetCell{key:412,value:label}).unwrap();
                            r.outputs.push(p);feedback.push(label);
                        }
                    },
                    (ROLLED,1)=>{
                        assert_eq!(r.edits,6);assert_eq!(expected,g.code);r.rolled=true;
                    },
                    (REQ,n) if n>0=>{
                        assert!(r.rolled);assert_eq!(w.cell(DONE),Some(1));assert_eq!(w.cell(ADOPT),Some(0));
                        assert_eq!(n,r.responses.len() as i64+1);
                        let row=probes[(n-1) as usize];let input=[row[0],row[1],row[2]];
                        let law=if error==Some((n-1) as usize){match recheck{Reply::New=>Reply::Old,Reply::Old=>Reply::New,Reply::Outsider=>Reply::Outsider}}else{recheck};
                        let v=truth(law,input);
                        let inv=w.total_compute_inventory();
                        w.intervene(Intervention::SetCell{key:RESP,value:v}).unwrap();assert_eq!(inv,w.total_compute_inventory());
                        r.responses.push(v);
                    },
                    (INTENT,1)=>{
                        assert!(r.rolled);assert_eq!(r.responses.len(),3);assert_eq!(w.cell(400),w.cell(221));
                        assert_eq!(w.cell(ADOPT),Some(0));assert!(!r.intent);r.intent=true;
                    },
                    (NEW_TASK,1)=>{
                        assert!(r.intent&&r.rolled);assert_eq!(r.edits,6);
                        assert!(!history.iter().any(|h|h[..3]==FRESH));assert!(!HELD.contains(&FRESH)&&!REVIEW.contains(&FRESH));
                        for (k,value) in [(401,FRESH[0]),(402,FRESH[1]),(403,FRESH[2])]{w.intervene(Intervention::SetCell{key:k,value}).unwrap();}
                    },
                    (ADOPT,1) if r.rolled=>assert!(r.fresh.is_some()&&r.edits==9),
                    (FINAL,1)=>{assert!(r.rolled);assert_eq!(r.responses.len(),3);assert!(r.final_commit.replace(r.steps).is_none());},
                    _=>{},
                }
            },
            _=>{},
        }
        if matches!(&ev.kind,EventKind::Halted)&&!repeated{break;}
    }
    assert_eq!(w.process(1).unwrap().code.nodes,expected);
    if r.rolled&&r.edits==6{assert_eq!(expected,g.code);}
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){assert_eq!(w.cell(2000+(4*i+j) as i64),Some(v));}}
    for (i,row) in probes.iter().enumerate(){for (j,&v) in row.iter().enumerate(){assert_eq!(w.cell(3000+(5*i+j) as i64),Some(v));}}
    for (i,&v) in diag.iter().enumerate(){assert_eq!(w.cell(256+i as i64),Some(v));}
    for (i,&v) in reviewed.iter().enumerate(){let input=REVIEW[i];let row=[input[0],input[1],input[2],truth(Reply::Old,input),truth(Reply::New,input),v];for (j,&x) in row.iter().enumerate(){assert_eq!(w.cell(3100+(6*i+j) as i64),Some(x));}}
    for (i,&v) in feedback.iter().enumerate(){assert_eq!(w.cell(430+i as i64),Some(v));}
    for (i,&v) in r.responses.iter().enumerate(){assert_eq!(w.cell(LOG+i as i64),Some(v));}
    for j in 0..3{assert!(matches!(&g.code[g.edges[j]],Op::Const{next,..} if w.cell(420+j as i64)==Some(*next as i64)));}
    r.seller_credit=w.process(1).unwrap().credits;
    r.buyer_credit=w.process(2).map_or(0,|p|p.credits);
    if market.is_some(){
        assert_eq!(r.seller_credit,budget+r.paid-r.steps-r.wakes);
        assert_eq!(w.total_compute_inventory(),Some(initial-r.steps-r.buyer_steps));
        assert_eq!(r.market_ack,w.cell(MARKET_ACK).unwrap_or(0));
        if repeated{assert!(r.market_closed);assert!(w.process(1).unwrap().stopped&&w.process(2).unwrap().stopped);}
        if batch{for i in 0..customers{
            let p=w.process(2+i as u64).unwrap();assert!(p.stopped);
            assert_eq!(p.credits,BUYER_CREDIT+r.customer_wakes[i]-r.customer_paid[i]-r.customer_steps[i]);
        }assert_eq!(w.available_compute_pool(),0);}

    }
    if r.scoped{
        for (k,v) in [(113,1),(114,1),(112,0),(199,0),(200,1)]{assert_eq!(w.cell(k),Some(v));}
        assert_eq!(w.cell(201),Some(i64::from(r.deep_request.is_some())));
    }
    r.adopt=w.cell(ADOPT).unwrap_or(0);r.ready=w.cell(READY).unwrap_or(0);
    r.loss=[w.cell(OL).unwrap_or(0),w.cell(NL).unwrap_or(0)];
    assert_eq!(w.cell(FINAL).unwrap_or(0),i64::from(r.final_commit.is_some()));
    if r.final_commit.is_some(){
        assert_eq!(r.loss,[r.responses.iter().zip(&probes).filter(|(a,b)|**a!=b[3]).count() as i64,
            r.responses.iter().zip(&probes).filter(|(a,b)|**a!=b[4]).count() as i64]);
    }
    r
}
#[test]
fn u26e_native_reactivation(){
    let g=graph();assert!(g.code.len()<=2400);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for recheck in [Reply::New,Reply::Old,Reply::Outsider]{
        for error in [None,Some(0),Some(1),Some(2)]{
            if recheck==Reply::Outsider&&error.is_some(){continue;}
            let r=run(&g,&history,Reply::Old,recheck,error,BUDGET);
            let yes=recheck==Reply::New;
            assert!(r.rolled&&r.final_commit.is_some());assert_eq!(r.intent,yes);
            assert_eq!(r.edits,if yes{9}else{6});assert_eq!(r.adopt,i64::from(yes));assert_eq!(r.ready,i64::from(yes));
            assert_eq!(r.fresh,yes.then_some(-5));
            peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
            println!("U26E CASE recheck={recheck:?} error={error:?} loss={:?} edits={} fresh={:?} steps={}",r.loss,r.edits,r.fresh,r.steps);
            if yes&&error.is_none(){
                for (name,budget,edits) in [("reapply",r.first_reapply.unwrap()-1,6),("final",r.final_commit.unwrap()-1,9)]{
                    let cut=run(&g,&history,Reply::Old,recheck,error,budget);
                    assert_eq!(cut.steps,budget);assert_eq!(cut.edits,edits);assert!(cut.final_commit.is_none());
                    if name=="reapply"{assert_eq!((cut.adopt,cut.ready),(0,0));assert!(cut.fresh.is_none());}
                    println!("U26E CUT name={name} budget={budget} edits={edits} final=0");cases+=1;
                }
            }
        }
    }
    let r=run(&g,&history,Reply::New,Reply::New,None,BUDGET);
    assert!(!r.rolled&&r.final_commit.is_none()&&r.responses.is_empty()&&r.edits==3);
    cases+=1;
    println!("U26E NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",g.code.len());
}

#[test]
fn u27a_actual_phase_residency(){
    use std::collections::BTreeSet;
    let g=graph();
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let r=run_observed(&g,&history,Reply::Old,Reply::New,None,BUDGET,true);
    assert_eq!(g.code.len(),2173);assert_eq!(r.steps,3067612);
    assert_eq!(r.edits,9);assert_eq!(r.fresh,Some(-5));assert!(r.final_commit.is_some());
    assert_eq!(r.phases.iter().map(|p|p.steps).sum::<u64>(),r.steps);
    let mut all_pcs=BTreeSet::new();let mut all_addresses=BTreeSet::new();
    for (i,p) in r.phases.iter().enumerate(){
        let other_pcs=r.phases.iter().enumerate().filter(|(j,_)|*j!=i)
            .flat_map(|(_,v)|v.pcs.iter().copied()).collect::<BTreeSet<_>>();
        let addresses=p.reads.union(&p.writes).copied().collect::<BTreeSet<_>>();
        let other_addresses=r.phases.iter().enumerate().filter(|(j,_)|*j!=i)
            .flat_map(|(_,v)|v.reads.union(&v.writes).copied()).collect::<BTreeSet<_>>();
        assert!(p.steps>0);assert!(p.pcs.iter().all(|pc|*pc<g.code.len()));
        println!("U27A PHASE index={i} name={} attempts={} pcs={} exclusive_pcs={} shared_pcs={} reads={} writes={} addresses={} exclusive_addresses={} shared_addresses={}",
            ["census","selection","diagnosis","adoption","review","compile_and_revoke","reactivation","halt"][i],
            p.steps,p.pcs.len(),p.pcs.difference(&other_pcs).count(),p.pcs.intersection(&other_pcs).count(),
            p.reads.len(),p.writes.len(),addresses.len(),addresses.difference(&other_addresses).count(),addresses.intersection(&other_addresses).count());
        all_pcs.extend(p.pcs.iter().copied());all_addresses.extend(addresses);
    }
    println!("U27A RESIDENCY installed={} visited={} unvisited={} touched_addresses={} peak_cells={} peak_units={} paid_steps={}",
        g.code.len(),all_pcs.len(),g.code.len()-all_pcs.len(),all_addresses.len(),r.cells,r.units,r.steps);
    // Conservative comparison, NOT an observed simultaneous allocation.
    println!("U27A LIFE physical_headroom_nodes={} cells={} units={} incremental_headroom_nodes={} cells={}",
        4096-3861,1024-944,5120-4996,3865-3861,949-944);
}

fn same_semantics(a:&Run,b:&Run){
    same_behavior(a,b);
    assert_eq!(a.cells,b.cells);
}
fn same_behavior(a:&Run,b:&Run){
    assert_eq!(a.steps,b.steps);
    assert_eq!(a.edits,b.edits);
    assert_eq!(a.rolled,b.rolled);
    assert_eq!(a.first_reapply,b.first_reapply);
    assert_eq!(a.final_commit,b.final_commit);
    assert_eq!(a.outputs,b.outputs);
    assert_eq!(a.fresh,b.fresh);
    assert_eq!(a.responses,b.responses);
    assert_eq!(a.intent,b.intent);
    assert_eq!((a.adopt,a.ready,a.loss),(b.adopt,b.ready,b.loss));
}
#[test]
fn u27b_exact_cognitive_quotient(){
    let baseline=graph();let compact=graph_with_quotient(true);
    assert_eq!(baseline.code.len(),2173);
    let saved=baseline.code.len()-compact.code.len();assert!(saved>0);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;
    let mut compare=|later,recheck,error,budget|{
        let a=run(&baseline,&history,later,recheck,error,budget);
        let b=run(&compact,&history,later,recheck,error,budget);
        same_semantics(&a,&b);
        assert_eq!(a.units-b.units,saved);
        println!("U27B CASE later={later:?} recheck={recheck:?} error={error:?} budget={budget} paid={} edits={} original_units={} compact_units={}",a.steps,a.edits,a.units,b.units);
        cases+=1;a
    };
    for recheck in [Reply::New,Reply::Old,Reply::Outsider]{
        for error in [None,Some(0),Some(1),Some(2)]{
            if recheck==Reply::Outsider&&error.is_some(){continue;}
            let a=compare(Reply::Old,recheck,error,BUDGET);
            if recheck==Reply::New&&error.is_none(){
                for budget in [a.first_reapply.unwrap()-1,a.final_commit.unwrap()-1]{
                    compare(Reply::Old,recheck,error,budget);
                }
            }
        }
    }
    compare(Reply::New,Reply::New,None,BUDGET);
    assert_eq!(cases,12);
    println!("U27B SUMMARY cases={cases} original={} compact={} saved={saved}",baseline.code.len(),compact.code.len());
}

const SCRATCH_ALIAS:[(i64,i64);12]=[(225,100),(226,101),(227,102),(228,103),(229,104),(230,105),
    (234,106),(235,107),(236,120),(404,121),(405,122),(406,123)];
fn reused_scratch_graph()->Graph{
    let mut g=graph_with_quotient(true);
    let mut changes=0;
    for i in 0..g.code.len(){
        if let Op::Const{dst:3,value,next}=g.code[i].clone(){
            if let Some(&(_,new))=SCRATCH_ALIAS.iter().find(|&&(old,_)|old==value){
                assert!(matches!(&g.code[next],Op::Read{address:3,..}|Op::Write{address:3,..}),
                    "unexpected address operand {value} at PC {i}");
                g.code[i]=Op::Const{dst:3,value:new,next};changes+=1;
            }
        }
    }
    assert!(changes>0);
    println!("U27C STATIC rewritten_address_constants={changes} nodes={}",g.code.len());
    g
}
fn audit_scratch_pair(a:&Run,b:&Run)->usize{
    use std::collections::BTreeSet;
    same_behavior(a,b);
    assert_eq!(a.phases.len(),b.phases.len());
    let mut logical_initialized=BTreeSet::new();
    let mut used=BTreeSet::new();
    let remap=|key:i64|SCRATCH_ALIAS.iter().find(|&&(old,_)|old==key).map_or(key,|&(_,new)|new);
    // No source address used before the census commit; every destination
    // has already been allocated by the original census, not the host.
    for &(src,dst) in &SCRATCH_ALIAS{
        assert!(!a.phases[0].reads.contains(&src)&&!a.phases[0].writes.contains(&src));
        assert!(a.phases[0].writes.contains(&dst),"retired scratch {dst} never allocated");
    }
    for (i,(p,q)) in a.phases.iter().zip(&b.phases).enumerate(){
        assert_eq!(p.steps,q.steps);assert_eq!(p.pcs,q.pcs);
        if i>0{
            for &(src,dst) in &SCRATCH_ALIAS{
                assert!(!p.reads.contains(&dst)&&!p.writes.contains(&dst),"retired scratch {dst} still live in phase {i}");
                if p.reads.contains(&src)||p.writes.contains(&src){
                    if !logical_initialized.contains(&src){
                        assert!(p.writes.contains(&src)&&!p.read_before_write.contains(&src),
                            "source {src} used before native initialization");
                        logical_initialized.insert(src);
                    }
                    used.insert(src);
                }
            }
        }
        let mapped=|set:&BTreeSet<i64>|set.iter().map(|&key|if i==0{key}else{remap(key)}).collect::<BTreeSet<_>>();
        assert_eq!(mapped(&p.reads),q.reads);
        assert_eq!(mapped(&p.writes),q.writes);
        assert_eq!(mapped(&p.read_before_write),q.read_before_write);
    }
    let saved=used.len();assert!(saved>0);
    assert_eq!(a.cells-b.cells,saved);
    assert_eq!(a.units-b.units,saved);
    saved
}
#[test]
fn u27c_phase_disjoint_scratch_reuse(){
    let baseline=graph_with_quotient(true);let reused=reused_scratch_graph();
    assert_eq!(baseline.code.len(),reused.code.len());
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut min_saved=usize::MAX;let mut max_saved=0;
    let mut compare=|later,recheck,error,budget|{
        let a=run_observed(&baseline,&history,later,recheck,error,budget,true);
        let b=run_observed(&reused,&history,later,recheck,error,budget,true);
        let saved=audit_scratch_pair(&a,&b);
        min_saved=min_saved.min(saved);max_saved=max_saved.max(saved);cases+=1;
        println!("U27C CASE later={later:?} recheck={recheck:?} error={error:?} budget={budget} paid={} cells_before={} cells_after={} units_before={} units_after={} saved={saved}",
            a.steps,a.cells,b.cells,a.units,b.units);
        a
    };
    for recheck in [Reply::New,Reply::Old,Reply::Outsider]{
        for error in [None,Some(0),Some(1),Some(2)]{
            if recheck==Reply::Outsider&&error.is_some(){continue;}
            let a=compare(Reply::Old,recheck,error,BUDGET);
            if recheck==Reply::New&&error.is_none(){
                for budget in [a.first_reapply.unwrap()-1,a.final_commit.unwrap()-1]{
                    compare(Reply::Old,recheck,error,budget);
                }
            }
        }
    }
    compare(Reply::New,Reply::New,None,BUDGET);
    assert_eq!(cases,12);
    println!("U27C SUMMARY cases={cases} nodes={} min_saved={min_saved} max_saved={max_saved}",reused.code.len());
}

fn same_evolution_outcome(a:&Run,b:&Run){
    assert_eq!(a.edits,b.edits);assert_eq!(a.rolled,b.rolled);
    assert_eq!(a.first_reapply.is_some(),b.first_reapply.is_some());
    assert_eq!(a.final_commit.is_some(),b.final_commit.is_some());
    assert_eq!(a.outputs,b.outputs);assert_eq!(a.fresh,b.fresh);
    assert_eq!(a.responses,b.responses);assert_eq!(a.intent,b.intent);
    assert_eq!((a.adopt,a.ready,a.loss),(b.adopt,b.ready,b.loss));
}
#[test]
fn u28g_shared_executable_evolution(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for compact in [false,true]{
        let base=graph_with_shared(compact,false);let shared=graph_with_shared(compact,true);
        assert!(shared.code.len()<base.code.len());
        let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
        let mut compare=|later,recheck,error|{
            let a=run(&base,&history,later,recheck,error,BUDGET);
            let b=run(&shared,&history,later,recheck,error,BUDGET);
            same_evolution_outcome(&a,&b);
            assert!(b.units<a.units);
            peak=peak.max(b.steps);cells=cells.max(b.cells);units=units.max(b.units);cases+=1;
            println!("U28G CASE compact={compact} later={later:?} recheck={recheck:?} error={error:?} edits={} fresh={:?} base_steps={} shared_steps={} base_units={} shared_units={}",b.edits,b.fresh,a.steps,b.steps,a.units,b.units);
            if later==Reply::Old&&recheck==Reply::New&&error.is_none(){
                for (ca,cb) in [(a.first_reapply.unwrap()-1,b.first_reapply.unwrap()-1),(a.final_commit.unwrap()-1,b.final_commit.unwrap()-1)]{
                    let x=run(&base,&history,later,recheck,error,ca);
                    let y=run(&shared,&history,later,recheck,error,cb);
                    assert_eq!(x.steps,ca);assert_eq!(y.steps,cb);
                    assert!(x.final_commit.is_none()&&y.final_commit.is_none());
                    same_evolution_outcome(&x,&y);cases+=1;
                }
            }
        };
        for recheck in [Reply::New,Reply::Old,Reply::Outsider]{
            for error in [None,Some(0),Some(1),Some(2)]{
                if recheck==Reply::Outsider&&error.is_some(){continue;}
                compare(Reply::Old,recheck,error);
            }
        }
        compare(Reply::New,Reply::New,None);
        assert_eq!(cases,12);
        println!("U28G NATIVE compact={compact} cases={cases} base_nodes={} shared_nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",base.code.len(),shared.code.len());
    }
}

const BUYER_CREDIT:u64=100_000;
const SELLER_CREDIT:u64=3_120_000;
const MARKET_ACK:i64=460;const MARKET_TASK:i64=461;const MARKET_DONE:i64=462;
const MARKET_INPUT:[i64;3]=[13,-6,13];
#[derive(Clone,Copy)]
struct Market{reward:i64,law:Reply,repeat:Option<RepeatMarket>}
#[derive(Clone,Copy)]
struct RepeatMarket{reward:i64,reject_second:bool}
const MARKET_CLOSE:i64=463;
const MARKET_INPUTS:[[i64;3];4]=[MARKET_INPUT,[14,4,14],[6,-4,9],[-12,8,-12]];
fn market_input(n:usize,batch:bool)->[i64;3]{
    if n<=4{return MARKET_INPUTS[n-1];}
    assert!(batch&&n<=120);let a=16+n as i64;[a,-(n as i64),if n%2==0{a}else{a-1}]
}
fn buyer_graph(m:Market)->Vec<Op>{buyer_graph_batch(m,None)}
fn buyer_graph_batch(m:Market,batch:Option<(usize,i64)>)->Vec<Op>{
    let mut c=vec![Op::Halt];
    let accept=constant(&mut c,MARKET_ACK,1,0);
    let reject=constant(&mut c,MARKET_ACK,-1,0);
    let pay=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:accept});
    let amount=emit(&mut c,Op::Const{dst:3,value:m.reward,next:pay});
    let recipient=emit(&mut c,Op::Const{dst:2,value:1,next:amount});
    let b=emit(&mut c,Op::Branch{test:2,nonzero:reject,zero:recipient});
    let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let result=read(&mut c,RESULT,1,d);
    let old=read(&mut c,401,0,result);
    let expectation=if m.law==Reply::New{
        let new=read(&mut c,402,0,result);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:old,zero:new});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let y=read(&mut c,403,1,d);read(&mut c,401,0,y)
    }else{old};
    let mut gate=expectation;
    for key in [FINAL,READY,ADOPT,VALID]{gate=compare(&mut c,key,1,false,gate,reject);}
    let draw=emit(&mut c,Op::DrawCompute{amount:0,next:gate});
    let ret=emit(&mut c,Op::ReturnCompute{amount:0,next:draw});
    let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:ret});
    let three=emit(&mut c,Op::Const{dst:1,value:3,next:sub});
    c[0]=Op::Halt;
    // Entry is a separate first instruction, relocated to index zero by
    // swapping the halt to the end and redirecting its two callers.
    if let Some(repeat)=m.repeat{
        let poll=emit(&mut c,Op::Halt);
        let resume=if let Some((_,last))=batch{compare(&mut c,MARKET_ACK,last,false,0,poll)}else{poll};
        let ack=inc(&mut c,MARKET_ACK,resume);
        let pay=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:ack});
        let amount=emit(&mut c,Op::Const{dst:3,value:repeat.reward,next:pay});
        let recipient=emit(&mut c,Op::Const{dst:2,value:1,next:amount});
        let b=emit(&mut c,Op::Branch{test:2,nonzero:reject,zero:recipient});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let result=read(&mut c,RESULT,1,d);
        let old=read(&mut c,401,0,result);
        let new=read(&mut c,402,0,result);
        let b=emit(&mut c,Op::Branch{test:2,nonzero:old,zero:new});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let y=read(&mut c,403,1,d);let conditional=read(&mut c,401,0,y);
        let expectation=if repeat.reject_second{compare(&mut c,MARKET_DONE,2,false,old,conditional)}else{conditional};
        let mut gate=expectation;
        for key in [FINAL,READY,ADOPT,VALID]{gate=compare(&mut c,key,1,false,gate,reject);}
        let b=emit(&mut c,Op::Branch{test:2,nonzero:poll,zero:gate});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let done=read(&mut c,MARKET_DONE,1,d);let ack=read(&mut c,MARKET_ACK,0,done);
        let check=compare(&mut c,MARKET_CLOSE,1,false,0,ack);
        c[poll]=Op::Const{dst:3,value:0,next:check};
        if batch.is_some_and(|(i,_)|i>0){c[draw]=Op::DrawCompute{amount:0,next:poll};}
        let address=match &c[accept]{Op::Const{next,..}=>*next,_=>unreachable!()};
        let writer=match &c[address]{Op::Const{next,..}=>*next,_=>unreachable!()};
        assert!(matches!(&c[writer],Op::Write{next:0,..}));
        c[writer]=Op::Write{address:3,value:0,next:poll};
        // All stop continuations still point to the original Halt index0;
        // below, relocate them before replacing it with the sleeping entry.
        let stop=emit(&mut c,Op::Halt);
        for op in &mut c[..stop]{
            if let Op::Branch{nonzero,zero,..}=op{if *nonzero==0{*nonzero=stop;}if *zero==0{*zero=stop;}}
        }
        // Route initial and subsequent rejection to the original final halt.
    }
    let halt=emit(&mut c,Op::Halt);
    for op in &mut c[..halt]{
        if let Op::Write{next,..}=op{if *next==0{*next=halt;}}
    }
    c[0]=Op::SenseOwnCredits{dst:0,next:three};
    c
}
fn market_graph()->Graph{market_graph_variant(false)}
fn market_graph_variant(repeated:bool)->Graph{market_graph_scope(repeated,false)}
fn market_graph_scope(repeated:bool,tier:bool)->Graph{market_graph_batch(repeated,tier,false)}
fn market_graph_batch(repeated:bool,tier:bool,batch:bool)->Graph{
    let mut g=graph_with_scope(true,true,tier);let c=&mut g.code;
    let exits=c.iter().enumerate().filter_map(|(i,o)|matches!(o,Op::Halt).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let commits=c.iter().filter_map(|op|{
        if let Op::Const{dst:0,value:1,next:a}=op{
            if let Op::Const{dst:3,value:VALID,next:w}=&c[*a]{
                if matches!(&c[*w],Op::Write{address:3,value:0,..}){return Some(*w);}
            }
        }None
    }).collect::<Vec<_>>();
    assert_eq!(commits.len(),1);
    let w=commits[0];let resume=match &c[w]{Op::Write{next,..}=>*next,_=>unreachable!()};
    let halt=emit(c,Op::Halt);
    let stop=if repeated{constant(c,MARKET_CLOSE,1,halt)}else{halt};
    let next_round=if repeated{emit(c,Op::Halt)}else{halt};
    let done=if repeated{let w=write(c,MARKET_DONE,0,next_round);read(c,MARKET_TASK,0,w)}else{constant(c,MARKET_DONE,1,halt)};
    let route=if repeated{compare(c,MARKET_TASK,0,false,resume,done)}else{compare(c,MARKET_TASK,1,false,done,resume)};
    c[w]=Op::Write{address:3,value:0,next:route};
    let request=if repeated{inc(c,MARKET_TASK,g.edges[0])}else{constant(c,MARKET_TASK,1,g.edges[0])};
    let reset=constant(c,VALID,0,request);
    let reset=if batch{
        let mut route=reset;
        for (ordinal,pid) in [(40,3),(80,4)]{
            let wake=emit(c,Op::TransferCompute{recipient:2,amount:3,next:reset});
            let amount=emit(c,Op::Const{dst:3,value:1,next:wake});
            let recipient=emit(c,Op::Const{dst:2,value:pid,next:amount});
            route=compare(c,MARKET_TASK,ordinal,false,recipient,route);
        }
        route
    }else{reset};
    let b=emit(c,Op::Branch{test:2,nonzero:stop,zero:reset});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let limit=emit(c,Op::Const{dst:1,value:20000,next:d});
    let sense=emit(c,Op::SenseOwnCredits{dst:0,next:limit});
    let wait=emit(c,Op::Halt);
    let check=if repeated{
        let limit=compare(c,MARKET_TASK,if batch{120}else{4},false,stop,sense);
        let b=emit(c,Op::Branch{test:2,nonzero:wait,zero:limit});
        let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let one=emit(c,Op::Const{dst:2,value:1,next:d});
        // r0=ack, r1=task; require ack=task+1.
        let a=emit(c,Op::Add{dst:1,lhs:1,rhs:2,next:d});
        c[one]=Op::Const{dst:2,value:1,next:a};
        let task=read(c,MARKET_TASK,1,one);let ack=read(c,MARKET_ACK,0,task);
        compare(c,MARKET_ACK,0,true,stop,ack)
    }else{
        let accepted=compare(c,MARKET_ACK,1,false,sense,halt);
        compare(c,MARKET_ACK,0,false,wait,accepted)
    };
    c[wait]=Op::Const{dst:3,value:0,next:check};
    if repeated{c[next_round]=Op::Const{dst:3,value:0,next:wait};g.entry=constant(c,MARKET_CLOSE,0,g.entry);}
    let wake=emit(c,Op::TransferCompute{recipient:2,amount:3,next:wait});
    let one=emit(c,Op::Const{dst:3,value:1,next:wake});
    c[exits[0]]=Op::Const{dst:2,value:2,next:one};
    for key in [MARKET_ACK,MARKET_TASK,MARKET_DONE]{g.entry=constant(c,key,0,g.entry);}
    g
}
#[test]
fn u29a_customer_funded_continuation(){
    let g=market_graph();
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,recheck,law,reward,ack,continued) in [
        ("funded",Reply::New,Reply::New,50000,1,true),
        ("zero_price",Reply::New,Reply::New,0,1,false),
        ("wrong_customer_law",Reply::New,Reply::Old,50000,-1,false),
        ("old_supported",Reply::Old,Reply::Old,50000,-1,false),
        ("unknown",Reply::Outsider,Reply::New,50000,-1,false)]{
        let r=run_configured(&g,&history,Reply::Old,recheck,None,SELLER_CREDIT,false,Some(Market{reward,law,repeat:None}));
        assert_eq!(r.market_ack,ack);assert_eq!(r.wakes,1);
        assert_eq!(r.paid,if ack==1{reward as u64}else{0});
        assert_eq!(r.market_result,continued.then_some(-6));assert_eq!(r.market_requests,usize::from(continued));
        assert_eq!(r.edits,if recheck==Reply::New{9}else{6});
        assert!(r.final_commit.is_some());
        assert!(r.buyer_steps>4);
        println!("U29A CASE name={name} ack={ack} paid={} seller_steps={} buyer_steps={} seller_credit={} buyer_credit={} second_result={:?} edits={} cells={} units={}",r.paid,r.steps,r.buyer_steps,r.seller_credit,r.buyer_credit,r.market_result,r.edits,r.cells,r.units);
    }
    println!("U29A NATIVE cases=5 seller_nodes={} buyer_initial={BUYER_CREDIT} seller_initial={SELLER_CREDIT}",g.code.len());
}

#[test]
fn u29b_repeated_native_sales(){
    let g=market_graph_variant(true);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for (name,initial_price,recurring,reject_second,requests,ack,paid) in [
        ("recurring_paid",50000,1000,false,4,5,54000),
        ("recurring_free",50000,0,false,4,5,50000),
        ("second_rejected",50000,1000,true,2,-1,51000),
        ("first_free",0,1000,false,0,1,0)]{
        let r=run_configured(&g,&history,Reply::Old,Reply::New,None,SELLER_CREDIT,false,
            Some(Market{reward:initial_price,law:Reply::New,repeat:Some(RepeatMarket{reward:recurring,reject_second})}));
        assert_eq!(r.market_requests,requests);assert_eq!(r.market_results.len(),requests);
        assert_eq!(r.market_ack,ack);assert_eq!(r.paid,paid);
        assert_eq!(r.edits,9);assert_eq!(r.wakes,1);assert!(r.final_commit.is_some()&&r.market_closed);
        assert_eq!(r.settlements.len(),requests+1);
        assert_eq!(r.market_results,MARKET_INPUTS[..requests].iter().map(|&v|truth(Reply::New,v)).collect::<Vec<_>>());
        let first=r.settlements[0].1;
        let net=r.seller_credit as i64-first as i64;
        if name=="recurring_paid"{assert!(net>0);assert!(r.settlements.windows(2).all(|p|p[1].1>p[0].1));}
        if name=="recurring_free"{assert!(net<0);assert!(r.settlements.windows(2).all(|p|p[1].1<p[0].1));}
        println!("U29B CASE name={name} requests={requests} ack={ack} paid={} seller_steps={} buyer_steps={} marginal_net={net} settlements={:?} results={:?} cells={} units={}",
            r.paid,r.steps,r.buyer_steps,r.settlements,r.market_results,r.cells,r.units);
    }
    println!("U29B NATIVE cases=4 seller_nodes={}",g.code.len());
}

#[test]
fn u30d_scoped_executable_evolution(){
    let base=graph_with_shared(true,true);let scoped=graph_with_scope(true,true,true);
    assert!(scoped.code.len()<=2400);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    let mut compare=|later,recheck,error|{
        let a=run(&base,&history,later,recheck,error,BUDGET);
        let b=run(&scoped,&history,later,recheck,error,BUDGET);
        same_evolution_outcome(&a,&b);assert!(b.scoped&&!a.scoped);
        assert!(b.steps<200_000);
        assert_eq!(b.deep_request.is_some(),recheck==Reply::Outsider);
        if b.deep_request.is_some(){assert_eq!((b.adopt,b.ready,b.edits),(0,0,6));}
        peak=peak.max(b.steps);cells=cells.max(b.cells);units=units.max(b.units);cases+=1;
        println!("U30D CASE later={later:?} recheck={recheck:?} error={error:?} full=false edits={} fresh={:?} escalation={} baseline_steps={} scoped_steps={} base_units={} scoped_units={}",b.edits,b.fresh,b.deep_request.is_some(),a.steps,b.steps,a.units,b.units);
        if later==Reply::Old&&recheck==Reply::New&&error.is_none(){
            for (ca,cb) in [(a.first_reapply.unwrap()-1,b.first_reapply.unwrap()-1),(a.final_commit.unwrap()-1,b.final_commit.unwrap()-1)]{
                let x=run(&base,&history,later,recheck,error,ca);
                let y=run(&scoped,&history,later,recheck,error,cb);
                assert_eq!(x.steps,ca);assert_eq!(y.steps,cb);assert!(y.scoped);
                assert!(x.final_commit.is_none()&&y.final_commit.is_none());
                same_evolution_outcome(&x,&y);cases+=1;
            }
        }
        if let Some(t)=b.deep_request{
            let cut=run(&scoped,&history,later,recheck,error,t-1);
            assert_eq!(cut.steps,t-1);assert!(cut.scoped&&cut.rolled);assert_eq!((cut.adopt,cut.ready,cut.edits),(0,0,6));
            assert!(cut.deep_request.is_none()&&cut.final_commit.is_none());cases+=1;
        }
    };
    for recheck in [Reply::New,Reply::Old,Reply::Outsider]{
        for error in [None,Some(0),Some(1),Some(2)]{
            if recheck==Reply::Outsider&&error.is_some(){continue;}
            compare(Reply::Old,recheck,error);
        }
    }
    compare(Reply::New,Reply::New,None);
    assert_eq!(cases,13);
    println!("U30D NATIVE cases={cases} baseline_nodes={} scoped_nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",base.code.len(),scoped.code.len());
}

const SCOPED_CAPITAL:u64=152_500;
fn audit_full_low_capital_prefix(g:&Graph,history:&[[i64;4]]){
    let mut w=World::with_strict_capacity(1024,4096,5120).with_native_executable_edit_trace();
    let mut p=Process::new(1,g.code.clone(),SCOPED_CAPITAL);p.pc=g.entry;w.load(p).unwrap();
    let m=Market{reward:50000,law:Reply::New,repeat:Some(RepeatMarket{reward:1000,reject_second:false})};
    w.load(Process::new(2,buyer_graph(m),BUYER_CREDIT)).unwrap();
    for (i,row) in history.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:2000+(4*i+j) as i64,value:v}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        w.intervene(Intervention::SetCell{key:140+(row*6+d) as i64,
            value:i64::from(table[row*8..row*8+6].contains(&(d as i64)))}).unwrap();
    }}
    let mut seller=0_u64;let mut buyer=0_u64;
    while w.step(){
        let ev=w.events().last().unwrap();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)|EventKind::Halted|EventKind::ExecutableEdgePatched{..}));
        if ev.process==1{seller+=1;}else{assert_eq!(ev.process,2);buyer+=1;}
        assert_eq!(w.total_compute_inventory(),Some(SCOPED_CAPITAL+BUYER_CREDIT-seller-buyer));
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!(!(*value>0&&[112,197,199,250,262,409,446,460,461,462,463].contains(key)));
        }
    }
    assert_eq!(seller,SCOPED_CAPITAL);assert_eq!(buyer,4);
    assert_eq!(w.process(1).unwrap().credits,0);assert_eq!(w.process(2).unwrap().credits,0);
    assert_eq!(w.process(1).unwrap().code.nodes,g.code);
    assert_eq!(w.available_compute_pool(),BUYER_CREDIT-buyer);
    println!("U30E CENSORED full_search seller_initial={SCOPED_CAPITAL} seller_steps={seller} buyer_steps={buyer} paid=0 publication=0");
}
#[test]
fn u30e_low_capital_scoped_market(){
    let base=market_graph_variant(true);let scoped=market_graph_scope(true,true);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    audit_full_low_capital_prefix(&base,&history);
    for (name,recheck,first,recurring,reject_second,requests,ack,paid) in [
        ("recurring_paid",Reply::New,50000,1000,false,4,5,54000),
        ("recurring_free",Reply::New,50000,0,false,4,5,50000),
        ("second_rejected",Reply::New,50000,1000,true,2,-1,51000),
        ("first_free",Reply::New,0,1000,false,0,1,0),
        ("unknown",Reply::Outsider,50000,1000,false,0,-1,0)]{
        let m=Market{reward:first,law:Reply::New,repeat:Some(RepeatMarket{reward:recurring,reject_second})};
        let a=run_configured(&base,&history,Reply::Old,recheck,None,SELLER_CREDIT,false,Some(m));
        let b=run_configured(&scoped,&history,Reply::Old,recheck,None,SCOPED_CAPITAL,false,Some(m));
        same_evolution_outcome(&a,&b);
        assert!(b.scoped&&!a.scoped);assert_eq!(b.deep_request.is_some(),name=="unknown");
        assert_eq!(b.market_requests,requests);assert_eq!(a.market_requests,b.market_requests);
        assert_eq!(a.market_results,b.market_results);assert_eq!(a.market_ack,b.market_ack);
        assert_eq!(b.market_ack,ack);assert_eq!(b.paid,paid);assert_eq!(a.paid,b.paid);
        assert_eq!(b.edits,if name=="unknown"{6}else{9});assert_eq!(b.wakes,1);
        assert!(b.final_commit.is_some()&&b.market_closed);
        assert_eq!(b.settlements.len(),requests+1);
        assert!(b.steps<200_000);
        assert_eq!(b.market_results,MARKET_INPUTS[..requests].iter().map(|&v|truth(Reply::New,v)).collect::<Vec<_>>());
        let net=b.seller_credit as i64-SCOPED_CAPITAL as i64;
        let marginal=b.seller_credit as i64-b.settlements[0].1 as i64;
        if name=="recurring_paid"{assert!(marginal>0);}
        if name=="recurring_free"{assert!(marginal<0);}
        if name=="first_free"{assert!(b.seller_credit<20000);}
        if name=="unknown"{assert!(b.rolled&&b.fresh.is_none());assert_eq!((b.adopt,b.ready),(0,0));}
        assert!(net<0);
        println!("U30E CASE name={name} initial={SCOPED_CAPITAL} baseline_initial={SELLER_CREDIT} requests={requests} ack={ack} paid={} baseline_steps={} scoped_steps={} buyer_steps={} final_balance={} whole_net={net} marginal_net={marginal} escalation={} settlements={:?} results={:?} cells={} units={}",
            b.paid,a.steps,b.steps,b.buyer_steps,b.seller_credit,b.deep_request.is_some(),b.settlements,b.market_results,b.cells,b.units);
    }
    println!("U30E NATIVE cases=6 base_seller_nodes={} scoped_seller_nodes={}",base.code.len(),scoped.code.len());
}

#[test]
fn u31a_multi_customer_cost_recovery(){
    let g=market_graph_batch(true,true,true);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut all=std::collections::BTreeSet::new();
    for n in 1..=120{assert!(all.insert(market_input(n,true)));}
    for recurring in [1000,0]{
        let m=Market{reward:50000,law:Reply::New,repeat:Some(RepeatMarket{reward:recurring,reject_second:false})};
        let r=run_configured_batch(&g,&history,Reply::Old,Reply::New,None,SCOPED_CAPITAL,false,Some(m),true);
        assert!(r.scoped&&r.deep_request.is_none());assert!(r.market_closed&&r.final_commit.is_some());
        assert_eq!(r.edits,9);assert_eq!(r.wakes,3);assert_eq!(r.customer_wakes,[1,1,1]);
        assert_eq!(r.market_requests,120);assert_eq!(r.market_ack,121);assert_eq!(r.settlements.len(),121);
        assert_eq!(r.market_results,(1..=120).map(|n|truth(Reply::New,market_input(n,true))).collect::<Vec<_>>());
        assert_eq!(r.customer_paid,[50000+40*recurring as u64,40*recurring as u64,40*recurring as u64]);
        assert_eq!(r.paid,50000+120*recurring as u64);
        let net=r.seller_credit as i64-SCOPED_CAPITAL as i64;
        assert_eq!(net>0,recurring>0);
        let first=r.settlements[0].1;
        let crossing=r.settlements.iter().position(|&(_,balance,_)|balance>=SCOPED_CAPITAL);
        assert_eq!(crossing.is_some(),recurring>0);
        println!("U31A CASE recurring={recurring} receipts={} seller_steps={} customer_steps={:?} customer_paid={:?} seller_final={} whole_net={net} post_first_net={} crossing_followups={crossing:?} cells={} units={} world_spent={}",
            r.paid,r.steps,r.customer_steps,r.customer_paid,r.seller_credit,r.seller_credit as i64-first as i64,r.cells,r.units,r.steps+r.buyer_steps);
    }
    println!("U31A NATIVE cases=2 customers=3 seller_nodes={} seller_initial={SCOPED_CAPITAL} buyer_initial_each={BUYER_CREDIT}",g.code.len());
}

const DIRECT_REQ:i64=470;const DIRECT_DONE:i64=471;const DIRECT_VALID:i64=472;
const DIRECT_RESULT:i64=473;const DIRECT_LIMIT:i64=474;
fn customer_direct_graph()->(Vec<Op>,usize){
    let mut c=vec![Op::Halt];
    let again=emit(&mut c,Op::Halt);
    let next=emit(&mut c,Op::Branch{test:2,nonzero:again,zero:0});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next});
    let limit=read(&mut c,DIRECT_LIMIT,1,diff);
    let done=write(&mut c,DIRECT_DONE,0,limit);
    let done=read(&mut c,DIRECT_REQ,0,done);
    let valid=constant(&mut c,DIRECT_VALID,1,done);
    let result=write(&mut c,DIRECT_RESULT,0,valid);
    // Same conditional expectation already present in U31a's buyers.
    // Publish it directly instead of comparing against a paid seller result.
    let old=read(&mut c,401,0,result);
    let new=read(&mut c,402,0,result);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:old,zero:new});
    let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let y=read(&mut c,403,1,d);let expectation=read(&mut c,401,0,y);
    let request=inc(&mut c,DIRECT_REQ,expectation);
    let clear=constant(&mut c,DIRECT_VALID,0,request);
    c[again]=Op::Const{dst:3,value:0,next:clear};
    let entry=constant(&mut c,DIRECT_REQ,0,clear);
    let entry=constant(&mut c,DIRECT_DONE,0,entry);
    (c,entry)
}
fn direct_customer(tasks:&[[i64;3]])->(u64,usize,usize,usize){
    let (code,entry)=customer_direct_graph();
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(2,code.clone(),BUYER_CREDIT);p.pc=entry;w.load(p).unwrap();
    w.intervene(Intervention::SetCell{key:DIRECT_LIMIT,value:tasks.len() as i64}).unwrap();
    let mut steps=0;let mut requests=0;let mut commits=0;
    let mut cells=w.used_cells();let mut units=w.occupied_units();
    while w.step(){
        steps+=1;assert_eq!(w.total_compute_inventory(),Some(BUYER_CREDIT-steps));
        cells=cells.max(w.used_cells());units=units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();
        assert_eq!(ev.origin,Origin::Internal(2));assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!([DIRECT_REQ,DIRECT_DONE,DIRECT_VALID,DIRECT_RESULT].contains(key));
            match (*key,*value){
                (DIRECT_REQ,n) if n>0=>{
                    assert_eq!(n,requests as i64+1);assert_eq!(requests,commits);
                    assert_eq!(w.cell(DIRECT_VALID),Some(0));assert!(requests<tasks.len());
                    for (key,value) in [(401,tasks[requests][0]),(402,tasks[requests][1]),(403,tasks[requests][2])]{
                        w.intervene(Intervention::SetCell{key,value}).unwrap();
                    }
                    requests+=1;
                },
                (DIRECT_DONE,n) if n>0=>{
                    assert_eq!(n,commits as i64+1);assert_eq!(requests,commits+1);
                    assert_eq!(w.cell(DIRECT_REQ),Some(n));assert_eq!(w.cell(DIRECT_VALID),Some(1));
                    assert_eq!(w.cell(DIRECT_RESULT),Some(truth(Reply::New,tasks[commits])));
                    for (key,value) in [(401,tasks[commits][0]),(402,tasks[commits][1]),(403,tasks[commits][2])]{
                        assert_eq!(w.cell(key),Some(value));
                    }
                    commits+=1;
                },
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(requests,tasks.len());assert_eq!(commits,tasks.len());
    assert!(w.process(2).unwrap().stopped);assert_eq!(w.process(2).unwrap().code.nodes,code);
    (steps,code.len(),cells,units)
}
#[test]
fn u31b_customer_self_service_counterfactual(){
    // Frozen U31a job151039393072, not estimates.
    let paid=[90000_i64,40000,40000];
    let free=[50000_i64,0,0];
    let trading_steps=[4776_i64,4702,4702];
    let mut total_direct=0_i64;let mut paid_cost=0;let mut free_cost=0;
    for i in 0..3{
        let mut tasks=vec![];
        if i==0{tasks.push(FRESH);}
        tasks.extend((i*40+1..=(i+1)*40).map(|n|market_input(n,true)));
        let (steps,nodes,cells,units)=direct_customer(&tasks);
        let cost=steps as i64;
        let overhead=trading_steps[i]-1; // actual one-credit seller wake
        let pc=paid[i]+overhead;let fc=free[i]+overhead;
        assert!(cost<pc&&cost<fc&&cost<overhead);
        total_direct+=cost;paid_cost+=pc;free_cost+=fc;
        println!("U31B CASE customer={} tasks={} direct_steps={steps} paid_cost={pc} free_cost={fc} fee_ceiling={} nodes={nodes} cells={cells} units={units}",i+2,tasks.len(),cost-overhead);
    }
    let trading_overhead=trading_steps.iter().sum::<i64>()-3;
    let fee_ceiling=total_direct-trading_overhead;
    assert!(fee_ceiling<0);assert!(total_direct<155914);
    println!("U31B NATIVE tasks=121 direct_steps={total_direct} paid_customer_cost={paid_cost} zero_recurring_customer_cost={free_cost} trading_overhead={trading_overhead} aggregate_fee_ceiling={fee_ceiling} seller_attempts=155914");
}
