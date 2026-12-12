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
fn graph_with_shared(compact:bool,shared:bool)->Graph{
    let g=revocation::graph_with_shared(compact,shared);let mut c=g.code;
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
    let mut next=compare(&mut c,NL,2,true,old_bad,final_commit);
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
    loss:[i64;2],cells:usize,units:usize,phases:Vec<PhaseTrace>}
fn run(g:&Graph,history:&[[i64;4]],later:Reply,recheck:Reply,error:Option<usize>,budget:u64)->Run{
    run_observed(g,history,later,recheck,error,budget,false)
}
fn run_observed(g:&Graph,history:&[[i64;4]],later:Reply,recheck:Reply,error:Option<usize>,budget:u64,audit:bool)->Run{
    let mut w=World::with_strict_capacity(320,2400,2720).with_native_executable_edit_trace();
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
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
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert_eq!(ev.origin,Origin::Internal(1));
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
                match (*key,*value){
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
                    (VALID,1)=>{
                        let p=w.cell(RESULT).unwrap();
                        if w.cell(PHASE)==Some(1){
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
        if matches!(&ev.kind,EventKind::Halted){break;}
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
