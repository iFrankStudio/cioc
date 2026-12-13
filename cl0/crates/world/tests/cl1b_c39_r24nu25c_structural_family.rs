//! U25c: paid native enumeration of a bounded structural hypothesis family.
//! Host supplies evidence only. Descriptor generation, evaluation and fit
//! bookkeeping are native CIL. This component does not alter the life graph.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn label(p:&[i64],v:[i64;3])->i64{target(p,v)}
}
const G:i64=100;
const T:i64=101;
const F:i64=102;
const ID:i64=103;
const PTR:i64=104;
const COUNT:i64=105;
const LAST:i64=106;
const DONE:i64=107;
const BEGIN:i64=2000;
const END:i64=2108;
const BUDGET:u64=500000;
const GUARDS:[(usize,usize);3]=[(0,1),(0,2),(1,2)];

fn emit(c:&mut Vec<Op>,op:Op)->usize{let pc=c.len();c.push(op);pc}
fn read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    emit(c,Op::Const{dst:3,value:key,next:r})
}
fn write(c:&mut Vec<Op>,key:i64,value:usize,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value,next});
    emit(c,Op::Const{dst:3,value:key,next:w})
}
fn constant(c:&mut Vec<Op>,key:i64,value:i64,next:usize)->usize{
    let w=write(c,key,0,next);
    emit(c,Op::Const{dst:0,value,next:w})
}
fn inc(c:&mut Vec<Op>,key:i64,amount:i64,next:usize)->usize{
    let w=write(c,key,0,next);
    let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let n=emit(c,Op::Const{dst:1,value:amount,next:a});
    read(c,key,0,n)
}
fn inc_limit(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let n=emit(c,Op::Const{dst:1,value:limit,next:d});
    inc(c,key,1,n)
}
// Read one live record field. Preserve r0/r1 unless it is the destination.
fn field(c:&mut Vec<Op>,offset:usize,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    let a=emit(c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
    let o=emit(c,Op::Const{dst:2,value:offset as i64,next:a});
    read(c,PTR,3,o)
}
fn dispatch(c:&mut Vec<Op>,id:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    emit(c,Op::Const{dst:1,value:id,next:d})
}
fn atom(c:&mut Vec<Op>,d:usize,next:usize)->usize{
    if d<3{return field(c,d,0,next);}
    let op=match d{
        3|5=>Op::Add{dst:0,lhs:0,rhs:1,next},
        4|6=>Op::Sub{dst:0,lhs:0,rhs:1,next},
        7=>Op::LessThan{dst:0,lhs:0,rhs:1,next},
        8=>Op::LessThan{dst:0,lhs:1,rhs:0,next},
        _=>unreachable!(),
    };
    let op=emit(c,op);
    let rhs=field(c,if d==5||d==6{2}else{1},1,op);
    field(c,0,0,rhs)
}
pub(crate) fn graph()->(Vec<Op>,usize,usize){let (c,e,a,_,_)=graph_with_external(false);(c,e,a)}
pub(crate) fn graph_with_external(external:bool)->(Vec<Op>,usize,usize,usize,usize){graph_with_goal(external,false)}
fn graph_with_goal(external:bool,first:bool)->(Vec<Op>,usize,usize,usize,usize){
    let mut c=vec![Op::Halt];
    let exhausted=if first{constant(&mut c,OFFER,-1,0)}else{0};
    let done=constant(&mut c,DONE,1,exhausted);
    let check=emit(&mut c,Op::Halt);
    let next_g=inc_limit(&mut c,G,3,check,done);
    let reset_t=constant(&mut c,T,0,next_g);
    let next_t=inc_limit(&mut c,T,9,check,reset_t);
    let reset_f=constant(&mut c,F,0,next_t);
    let next_f=inc_limit(&mut c,F,9,check,reset_f);
    let advance=inc(&mut c,ID,1,next_f);

    let found=if first{constant(&mut c,OFFER,1,0)}else{advance};
    let fit_count=inc(&mut c,COUNT,1,found);
    let last=write(&mut c,LAST,0,fit_count);
    let survivor=read(&mut c,ID,0,last);
    let evaluate=emit(&mut c,Op::Halt);
    let more=emit(&mut c,Op::Branch{test:2,nonzero:evaluate,zero:survivor});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:more});
    let end=emit(&mut c,Op::Const{dst:1,value:END,next:cmp});
    let next_record=inc(&mut c,PTR,4,end);
    let equal=emit(&mut c,Op::Branch{test:2,nonzero:advance,zero:next_record});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:equal});
    let label=field(&mut c,3,1,diff);

    if !external{
    let mut atoms=0;
    for d in (0..9).rev(){
        let calc=atom(&mut c,d,label);
        atoms=dispatch(&mut c,d as i64,calc,atoms);
    }
    let on_true=read(&mut c,T,0,atoms);
    let on_false=read(&mut c,F,0,atoms);
    let mut guards=0;
    for (g,(i,j)) in GUARDS.into_iter().enumerate().rev(){
        let branch=emit(&mut c,Op::Branch{test:2,nonzero:on_false,zero:on_true});
        let cmp=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:branch});
        let rhs=field(&mut c,j,1,cmp);
        let lhs=field(&mut c,i,0,rhs);
        guards=dispatch(&mut c,g as i64,lhs,guards);
    }
    let guard_read=emit(&mut c,Op::Read{dst:0,address:3,next:guards});
    c[evaluate]=Op::Const{dst:3,value:G,next:guard_read};
    }

    let admit=constant(&mut c,PTR,BEGIN,evaluate);
    let distinct=emit(&mut c,Op::Branch{test:2,nonzero:admit,zero:advance});
    let cmp=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:distinct});
    let rhs=read(&mut c,F,1,cmp);
    let lhs=read(&mut c,T,0,rhs);
    c[check]=Op::Const{dst:3,value:0,next:lhs};
    let mut entry=check;
    for (key,value) in [(G,0),(T,0),(F,0),(ID,0),(PTR,BEGIN),(COUNT,0),(LAST,-1),(DONE,0)]{
        entry=constant(&mut c,key,value,entry);
    }
    if first{entry=constant(&mut c,OFFER,0,entry);}
    (c,entry,admit,evaluate,label)
}

fn oracle_atom(d:usize,[a,x,y]:[i64;3])->i64{
    [a,x,y,a+x,a-x,a+y,a-y,i64::from(a<x),i64::from(x<a)][d]
}
fn oracle(g:usize,t:usize,f:usize,v:[i64;3])->i64{
    let (i,j)=GUARDS[g];
    oracle_atom(if v[i]==v[j]{t}else{f},v)
}
fn expected(records:&[[i64;4]])->(Vec<i64>,Vec<i64>){
    let mut admitted=vec![];let mut fits=vec![];
    for g in 0..3{for t in 0..9{for f in 0..9{
        if t==f{continue;}
        let id=(g*81+t*9+f) as i64;
        admitted.push(id);
        if records.iter().all(|r|oracle(g,t,f,[r[0],r[1],r[2]])==r[3]){
            fits.push(id);
        }
    }}}
    (admitted,fits)
}
struct Run{steps:u64,commit:Option<u64>,admitted:Vec<i64>,fits:Vec<i64>,cells:usize,units:usize}
fn run(code:&[Op],entry:usize,admit:usize,records:&[[i64;4]],budget:u64)->Run{
    assert_eq!(records.len(),27);
    let mut w=World::with_strict_capacity(160,512,672);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let mut out=Run{steps:0,commit:None,admitted:vec![],fits:vec![],cells:w.used_cells(),units:w.occupied_units()};
    while w.step(){
        out.steps+=1;
        assert_eq!(w.total_compute_inventory(),Some(budget-out.steps));
        out.cells=out.cells.max(w.used_cells());
        out.units=out.units.max(w.occupied_units());
        let ev=w.events().last().unwrap();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==admit{
            let (g,t,f)=(w.cell(G).unwrap(),w.cell(T).unwrap(),w.cell(F).unwrap());
            let id=w.cell(ID).unwrap();
            assert!((0..3).contains(&g)&&(0..9).contains(&t)&&(0..9).contains(&f)&&t!=f);
            assert_eq!(id,g*81+t*9+f);out.admitted.push(id);
        }
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((G..=DONE).contains(key),"unexpected write to evidence or other storage");
            if *key==LAST&&*value>=0{out.fits.push(*value);}
            if *key==DONE&&*value==1{assert!(out.commit.replace(out.steps).is_none());}
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(out.commit.is_some()));
    if out.commit.is_some(){
        assert_eq!(w.cell(ID),Some(243));assert_eq!(w.cell(G),Some(3));
        assert_eq!(w.cell(COUNT),Some(out.fits.len() as i64));
        assert_eq!(w.cell(LAST),Some(*out.fits.last().unwrap_or(&-1)));
    }else{assert_eq!(out.steps,budget);}
    out
}

#[test]
fn u25c_paid_structural_family(){
    let (code,entry,admit)=graph();
    assert!(code.len()<=512);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let mut peak=0;let mut cells=0;let mut units=0;
    let mut cases=0;
    for (name,target) in [("clean_in_grammar",vec![5,0,0,4,4]),("single_bad_probe",vec![5,0,0,4,4]),
        ("clean_multiply",vec![6]),("clean_parity",vec![7]),("clean_product_minus",vec![8]),
        ("clean_conditional",vec![9]),("alternate_structure",vec![])]{
        let records=inputs.iter().enumerate().map(|(i,&v)|{
            let label=if name=="alternate_structure"{oracle(2,3,6,v)}
                else{fixture::label(&target,v)+i64::from(name=="single_bad_probe"&&i==26)};
            [v[0],v[1],v[2],label]
        }).collect::<Vec<_>>();
        let (admissions,fits)=expected(&records);
        assert_eq!(admissions.len(),216);
        if name=="clean_conditional"{assert_eq!(fits,vec![90]);}
        if name=="alternate_structure"{assert!(fits.contains(&(2*81+3*9+6)));}
        let got=run(&code,entry,admit,&records,BUDGET);
        assert_eq!(got.admitted,admissions);assert_eq!(got.fits,fits);
        let commit=got.commit.unwrap();
        assert_eq!(got.steps,commit+1);
        peak=peak.max(got.steps);cells=cells.max(got.cells);units=units.max(got.units);
        println!("U25C CASE name={name} admitted={} fits={:?} paid_steps={} commit={commit}",got.admitted.len(),got.fits,got.steps);
        cases+=1;
        if name=="clean_conditional"{
            let cut=run(&code,entry,admit,&records,commit-1);
            assert!(cut.commit.is_none());assert_eq!(cut.admitted,admissions);assert_eq!(cut.fits,fits);
            println!("U25C CUT budget={} done=0 fits={:?}",cut.steps,cut.fits);
            cases+=1;
        }
    }
    println!("U25C NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}

#[allow(dead_code)]
#[path="cl1b_c39_r24nu25fa_pair_prediction.rs"]
mod shared_prediction;
const S_NEW:i64=221;const S_A:i64=222;const S_X:i64=223;const S_Y:i64=224;
const S_G:i64=228;const S_T:i64=229;const S_F:i64=230;const S_OUT:i64=232;
const S_VALID:i64=233;const S_MODE:i64=234;
const POST:i64=235;const POST_VALID:i64=236;const POST_RESULT:i64=237;
const POST_INPUT:[i64;3]=[12,-5,12];
struct SharedGraph{code:Vec<Op>,entry:usize,admit:usize,core:usize,decode:usize}
fn shared_census_graph()->SharedGraph{
    let (mut c,mut entry,admit,evaluate,label)=graph_with_external(true);
    let (pred,pe,core)=shared_prediction::graph_with_core(true);
    let base=c.len();
    for op in pred{
        c.push(match op{
            Op::Halt=>Op::Halt,
            Op::Const{dst,value,next}=>Op::Const{dst,value:if dst==3&&(100..=114).contains(&value){value+120}else{value},next:base+next},
            Op::Read{dst,address,next}=>Op::Read{dst,address,next:base+next},
            Op::Write{address,value,next}=>Op::Write{address,value,next:base+next},
            Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:base+next},
            Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:base+next},
            Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:base+next},
            Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:base+nonzero,zero:base+zero},
            _=>panic!("unsupported predictor opcode"),
        });
    }
    let halt=emit(&mut c,Op::Halt);
    let commit=constant(&mut c,POST_VALID,1,halt);
    let w=write(&mut c,POST_RESULT,0,commit);
    let post=read(&mut c,S_OUT,0,w);
    let census=read(&mut c,S_OUT,0,label);
    let b=emit(&mut c,Op::Branch{test:0,nonzero:post,zero:census});
    let route=read(&mut c,POST,0,b);
    let b=emit(&mut c,Op::Branch{test:0,nonzero:route,zero:halt});
    let valid=read(&mut c,S_VALID,0,b);
    c[base]=Op::Const{dst:3,value:0,next:valid};
    let request=constant(&mut c,POST,1,base+pe);
    let mode=constant(&mut c,S_MODE,2,request);
    let w=write(&mut c,S_NEW,0,mode);
    let copy=read(&mut c,LAST,0,w);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:halt,zero:copy});
    let sub=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:sub});
    let unique=read(&mut c,COUNT,0,one);
    c[0]=Op::Const{dst:3,value:0,next:unique};
    let mut next=constant(&mut c,S_VALID,0,base+core);
    for (offset,key) in [(0,S_A),(1,S_X),(2,S_Y)].into_iter().rev(){
        let w=write(&mut c,key,0,next);next=field(&mut c,offset,0,w);
    }
    for (src,dst) in [(G,S_G),(T,S_T),(F,S_F)].into_iter().rev(){
        let w=write(&mut c,dst,0,next);next=read(&mut c,src,0,w);
    }
    c[evaluate]=Op::Const{dst:3,value:0,next};
    for (key,value) in [(POST,0),(POST_VALID,0)]{entry=constant(&mut c,key,value,entry);}
    SharedGraph{code:c,entry,admit,core:base+core,decode:base+pe}
}
#[derive(Default)]
struct SharedRun{
    steps:u64,commit:Option<u64>,post_commit:Option<u64>,admitted:Vec<i64>,fits:Vec<i64>,
    census_calls:usize,post_calls:usize,decode_calls:usize,post_requests:usize,result:Option<i64>,
    cells:usize,units:usize,
}
fn run_shared(g:&SharedGraph,records:&[[i64;4]],budget:u64)->SharedRun{
    let mut w=World::with_strict_capacity(192,768,960);
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let mut r=SharedRun::default();let mut current=None;
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==g.admit{
            let (g,t,f)=(w.cell(G).unwrap(),w.cell(T).unwrap(),w.cell(F).unwrap());
            assert_eq!(w.cell(ID),Some(g*81+t*9+f));assert_ne!(t,f);
            r.admitted.push(g*81+t*9+f);
        }
        if ev.pc==g.decode{
            assert!(r.commit.is_some()&&r.post_requests==1);
            r.decode_calls+=1;
        }
        if ev.pc==g.core{
            let d=[S_G,S_T,S_F].map(|k|w.cell(k).unwrap() as usize);
            let v=[S_A,S_X,S_Y].map(|k|w.cell(k).unwrap());
            assert_eq!(w.cell(S_VALID),Some(0));
            if r.commit.is_none(){
                let ptr=w.cell(PTR).unwrap();
                assert_eq!(v,[w.cell(ptr).unwrap(),w.cell(ptr+1).unwrap(),w.cell(ptr+2).unwrap()]);
                assert_eq!(d,[G,T,F].map(|k|w.cell(k).unwrap() as usize));
                r.census_calls+=1;
            }else{
                assert_eq!(v,POST_INPUT);r.post_calls+=1;
            }
            assert!(current.replace(oracle(d[0],d[1],d[2],v)).is_none());
        }
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((G..=DONE).contains(key)||(220..=237).contains(key));
            match (*key,*value){
                (S_VALID,1)=>assert_eq!(w.cell(S_OUT),current.take()),
                (LAST,v) if v>=0=>r.fits.push(v),
                (DONE,1)=>{assert!(r.commit.replace(r.steps).is_none());},
                (POST,1)=>{
                    assert!(r.commit.is_some());assert_eq!(r.fits.len(),1);
                    assert_eq!(w.cell(S_NEW),Some(r.fits[0]));assert_eq!(w.cell(S_MODE),Some(2));
                    for (key,value) in [(S_A,POST_INPUT[0]),(S_X,POST_INPUT[1]),(S_Y,POST_INPUT[2])]{
                        w.intervene(Intervention::SetCell{key,value}).unwrap();
                    }
                    r.post_requests+=1;
                },
                (POST_VALID,1)=>{
                    assert_eq!(r.post_calls,1);assert_eq!(r.decode_calls,1);
                    let id=r.fits[0] as usize;
                    let v=w.cell(POST_RESULT).unwrap();
                    assert_eq!(v,oracle(id/81,(id%81)/9,id%9,POST_INPUT));
                    r.result=Some(v);assert!(r.post_commit.replace(r.steps).is_none());
                },
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.process(1).unwrap().code.nodes,g.code);
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(r.commit.is_some()));
    assert_eq!(w.cell(POST_VALID).unwrap_or(0),i64::from(r.post_commit.is_some()));
    r
}
#[test]
fn u28d_shared_structural_census_core(){
    let (base,entry,admit)=graph();let g=shared_census_graph();
    let (pred,_)=shared_prediction::graph_with_modes(true);
    assert!(g.code.len()<=768);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for (name,target) in [("clean_in_grammar",vec![5,0,0,4,4]),("single_bad_probe",vec![5,0,0,4,4]),
        ("clean_multiply",vec![6]),("clean_parity",vec![7]),("clean_product_minus",vec![8]),
        ("clean_conditional",vec![9]),("alternate_structure",vec![])]{
        let records=inputs.iter().enumerate().map(|(i,&v)|{
            let label=if name=="alternate_structure"{oracle(2,3,6,v)}
                else{fixture::label(&target,v)+i64::from(name=="single_bad_probe"&&i==26)};
            [v[0],v[1],v[2],label]
        }).collect::<Vec<_>>();
        let (admissions,fits)=expected(&records);
        let a=run(&base,entry,admit,&records,BUDGET);let r=run_shared(&g,&records,BUDGET);
        assert_eq!(r.admitted,admissions);assert_eq!(r.fits,fits);
        assert_eq!(a.admitted,r.admitted);assert_eq!(a.fits,r.fits);assert!(r.commit.is_some());
        let want_calls=admissions.iter().map(|&id|{
            let d=id as usize;
            records.iter().position(|v|oracle(d/81,(d%81)/9,d%9,[v[0],v[1],v[2]])!=v[3]).map_or(records.len(),|i|i+1)
        }).sum::<usize>();
        assert_eq!(r.census_calls,want_calls);
        assert_eq!(r.post_calls,usize::from(fits.len()==1));assert_eq!(r.decode_calls,r.post_calls);
        assert_eq!(r.post_commit.is_some(),fits.len()==1);
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U28D CASE name={name} census_calls={} fits={:?} original_census_steps={} shared_census_steps={} total={} post={:?}",
            r.census_calls,r.fits,a.commit.unwrap(),r.commit.unwrap(),r.steps,r.result);
        if name=="clean_conditional"{
            for (label,budget) in [("census",r.commit.unwrap()-1),("post",r.post_commit.unwrap()-1)]{
                let cut=run_shared(&g,&records,budget);
                assert_eq!(cut.steps,budget);assert_eq!(cut.commit.is_some(),label=="post");assert!(cut.post_commit.is_none());cases+=1;
            }
        }
    }
    println!("U28D NATIVE cases={cases} separate_nodes={} shared_nodes={} delta={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",
        base.len()+pred.len(),g.code.len(),g.code.len() as i64-(base.len()+pred.len()) as i64);
}

const OFFER:i64=108;const RECEIPT:i64=241;const V_PTR:i64=240;
const V_BEGIN:i64=2200;const V_END:i64=2308;
const KNOWLEDGE_PRICE:i64=10000;const CAPITAL:u64=100000;
fn first_fit_graph(trade:bool)->(Vec<Op>,usize,usize){
    let (mut c,e,a,_,_)=graph_with_goal(false,true);
    if trade{
        let halt=emit(&mut c,Op::Halt);
        let wake=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:halt});
        let one=emit(&mut c,Op::Const{dst:3,value:1,next:wake});
        c[0]=Op::Const{dst:2,value:2,next:one};
    }
    (c,e,a)
}
fn vfield(c:&mut Vec<Op>,offset:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    let a=emit(c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
    let o=emit(c,Op::Const{dst:2,value:offset,next:a});read(c,V_PTR,3,o)
}
fn buyer_graph()->(Vec<Op>,usize){buyer_graph_dormant(false)}
fn buyer_graph_dormant(dormant:bool)->(Vec<Op>,usize){
    let (pred,pe,core)=shared_prediction::graph_with_core(true);
    // Relocate memory only; all predictor edges retain their node indices.
    let mut c=pred.into_iter().map(|op|match op{
        Op::Const{dst:3,value,next} if (100..=114).contains(&value)=>Op::Const{dst:3,value:value+120,next},
        op=>op,
    }).collect::<Vec<_>>();
    let halt=emit(&mut c,Op::Halt);
    let (reject,recipient)=if dormant{
        let wake=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:halt});
        let amount=emit(&mut c,Op::Const{dst:3,value:1,next:wake});
        let recipient=emit(&mut c,Op::Const{dst:2,value:1,next:amount});
        let reject=constant(&mut c,RECEIPT,-1,recipient);
        let pay=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:halt});
        let amount=emit(&mut c,Op::Const{dst:3,value:KNOWLEDGE_PRICE,next:pay});
        let recipient=emit(&mut c,Op::Const{dst:2,value:1,next:amount});
        let accept=constant(&mut c,RECEIPT,1,recipient);
        (reject,accept)
    }else{
        let reject=constant(&mut c,RECEIPT,-1,halt);
        let accept=constant(&mut c,RECEIPT,1,halt);
        let pay=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:accept});
        let amount=emit(&mut c,Op::Const{dst:3,value:KNOWLEDGE_PRICE,next:pay});
        let recipient=emit(&mut c,Op::Const{dst:2,value:1,next:amount});
        (reject,recipient)
    };
    let repeat=emit(&mut c,Op::Halt);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:repeat,zero:recipient});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let end=emit(&mut c,Op::Const{dst:1,value:V_END,next:cmp});
    let next_record=inc(&mut c,V_PTR,4,end);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:reject,zero:next_record});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let label=vfield(&mut c,3,1,diff);
    let result=read(&mut c,S_OUT,0,label);
    let b=emit(&mut c,Op::Branch{test:0,nonzero:result,zero:reject});
    let valid=read(&mut c,S_VALID,0,b);
    c[0]=Op::Const{dst:3,value:0,next:valid};
    let copy_inputs=|c:&mut Vec<Op>,next:usize|{
        let mut next=next;
        for (offset,key) in [(0,S_A),(1,S_X),(2,S_Y)].into_iter().rev(){
            let w=write(c,key,0,next);next=vfield(c,offset,0,w);
        }
        next
    };
    let clear=constant(&mut c,S_VALID,0,core);
    let next=copy_inputs(&mut c,clear);
    c[repeat]=Op::Const{dst:3,value:0,next};
    let first=copy_inputs(&mut c,pe);
    let ptr=constant(&mut c,V_PTR,V_BEGIN,first);
    let mode=constant(&mut c,S_MODE,2,ptr);
    let w=write(&mut c,S_NEW,0,mode);
    let offer=read(&mut c,LAST,0,w);
    let b=dispatch(&mut c,1,offer,reject);
    let gate=read(&mut c,OFFER,0,b);
    let draw=emit(&mut c,Op::DrawCompute{amount:0,next:gate});
    let ret=emit(&mut c,Op::ReturnCompute{amount:0,next:draw});
    let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:ret});
    let three=emit(&mut c,Op::Const{dst:1,value:3,next:sub});
    let entry=emit(&mut c,Op::SenseOwnCredits{dst:0,next:three});
    (c,entry)
}
fn install_rows(w:&mut World,base:i64,rows:&[[i64;4]]){
    assert_eq!(rows.len(),27);
    for (i,row) in rows.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:base+(4*i+j) as i64,value:v}).unwrap();
    }}
}
fn check_rows(w:&World,base:i64,rows:&[[i64;4]]){
    for (i,row) in rows.iter().enumerate(){for (j,&v) in row.iter().enumerate(){
        assert_eq!(w.cell(base+(4*i+j) as i64),Some(v));
    }}
}
fn self_search(rows:&[[i64;4]])->(u64,Option<i64>){
    let (code,entry,admit)=first_fit_graph(false);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,code.clone(),CAPITAL);p.pc=entry;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,rows);
    let (ids,fits)=expected(rows);let mut seen=vec![];let mut steps=0;
    while w.step(){
        steps+=1;assert_eq!(w.total_compute_inventory(),Some(CAPITAL-steps));
        let ev=w.events().last().unwrap();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==admit{seen.push(w.cell(ID).unwrap());}
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    let want=fits.first().copied();
    assert_eq!(w.cell(OFFER),Some(if want.is_some(){1}else{-1}));
    assert_eq!(w.cell(DONE),Some(i64::from(want.is_none())));
    let last=w.cell(LAST).unwrap();assert_eq!(last,want.unwrap_or(-1));
    let length=want.map_or(ids.len(),|id|ids.iter().position(|&x|x==id).unwrap()+1);
    assert_eq!(seen,ids[..length]);
    check_rows(&w,BEGIN,rows);assert_eq!(w.process(1).unwrap().code.nodes,code);
    (steps,want)
}
#[derive(Default)]
struct Exchange{seller:u64,buyer:u64,paid:u64,wakes:u64,rows:usize,offer:Option<i64>,receipt:Option<i64>,units:usize,cells:usize}
fn exchange(seller_rows:&[[i64;4]],buyer_rows:&[[i64;4]])->Exchange{
    let (sc,se,admit)=first_fit_graph(true);let (bc,be)=buyer_graph();
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.clone(),CAPITAL);p.pc=se;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,seller_rows);install_rows(&mut w,V_BEGIN,buyer_rows);
    let (ids,fits)=expected(seller_rows);let mut seen=vec![];
    let mut r=Exchange::default();
    while w.total_compute_inventory().unwrap()>0{
        let before=w.process(1).unwrap().credits;let cb=w.process(2).unwrap().credits;
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        if ev.process==1{
            r.seller+=1;
            if ev.pc==admit{seen.push(w.cell(ID).unwrap());}
            if w.process(2).unwrap().credits>cb{
                assert_eq!((cb,w.process(2).unwrap().credits),(0,1));
                assert_eq!(before-w.process(1).unwrap().credits,2);assert!(r.offer.is_some());r.wakes+=1;
            }
            match &ev.kind{
                EventKind::CellRead{key,..}=>assert!(!(V_BEGIN..V_END).contains(key)),
                EventKind::CellWritten{key,value}=>{
                    assert!((G..=OFFER).contains(key));
                    if *key==OFFER&&*value!=0{
                        assert!(r.offer.replace(*value).is_none());
                        assert_eq!(w.cell(LAST),Some(fits.first().copied().unwrap_or(-1)));
                    }
                },
                _=>{},
            }
        }else{
            assert_eq!(ev.process,2);r.buyer+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{assert_eq!(gain,KNOWLEDGE_PRICE as u64);assert_eq!(r.rows,27);assert!(r.receipt.is_none());r.paid+=gain;}
            match &ev.kind{
                EventKind::CellRead{key,..}=>{
                    assert!(!(BEGIN..END).contains(key));
                    if (G..=OFFER).contains(key){assert!([LAST,OFFER].contains(key));assert!(r.offer.is_some());}
                },
                EventKind::CellWritten{key,value}=>{
                    assert!((220..=234).contains(key)||[RECEIPT,V_PTR].contains(key));
                    if *key==S_VALID&&*value==1{
                        let id=w.cell(S_NEW).unwrap() as usize;
                        let ptr=w.cell(V_PTR).unwrap();
                        assert_eq!(ptr,V_BEGIN+4*r.rows as i64);let row=buyer_rows[r.rows];
                        assert_eq!(w.cell(S_OUT),Some(oracle(id/81,(id%81)/9,id%9,[row[0],row[1],row[2]])));
                        r.rows+=1;
                    }
                    if *key==RECEIPT{assert!(r.receipt.replace(*value).is_none());}
                },
                _=>{},
            }
        }
        assert_eq!(w.total_compute_inventory(),Some(2*CAPITAL-r.seller-r.buyer));
    }
    let want=fits.first().copied();
    let length=want.map_or(ids.len(),|id|ids.iter().position(|&x|x==id).unwrap()+1);
    assert_eq!(seen,ids[..length]);
    let accepted=want.is_some_and(|id|expected(buyer_rows).1.contains(&id));
    assert_eq!(r.offer,Some(if want.is_some(){1}else{-1}));
    assert_eq!(r.receipt,Some(if accepted{1}else{-1}));
    assert_eq!(r.paid,if accepted{KNOWLEDGE_PRICE as u64}else{0});
    assert_eq!(r.wakes,1);assert_eq!(w.available_compute_pool(),0);
    assert_eq!(w.process(1).unwrap().credits,CAPITAL+r.paid-r.seller-r.wakes);
    assert_eq!(w.process(2).unwrap().credits,CAPITAL+r.wakes-r.paid-r.buyer);
    assert!(w.process(1).unwrap().stopped&&w.process(2).unwrap().stopped);
    assert_eq!(w.process(1).unwrap().code.nodes,sc);assert_eq!(w.process(2).unwrap().code.nodes,bc);
    check_rows(&w,BEGIN,seller_rows);check_rows(&w,V_BEGIN,buyer_rows);
    r
}
#[test]
fn u31c_native_model_certificate_exchange(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    for name in ["conditional","alternate","buyer_mismatch","no_fit"]{
        let seller=inputs.iter().map(|&v|{
            let [a,x,y]=v;
            let label=match name{"alternate"=>oracle(2,3,6,v),"no_fit"=>1000,_=>if a==y{x}else{a}};
            [a,x,y,label]
        }).collect::<Vec<_>>();
        let mut buyer=seller.clone();if name=="buyer_mismatch"{buyer[26][3]+=1000;}
        let (direct,id)=self_search(&buyer);let r=exchange(&seller,&buyer);
        let cost=r.buyer+r.paid-r.wakes;
        if name=="conditional"||name=="alternate"{
            assert!(id.is_some());assert_eq!(r.receipt,Some(1));assert_eq!(r.rows,27);
            assert!(cost<direct,"certificate purchase fails buyer advantage {name}");
        }else{assert_eq!(r.receipt,Some(-1));assert_eq!(r.paid,0);}
        println!("U31C CASE name={name} direct_steps={direct} offer={:?} receipt={:?} seller_steps={} buyer_steps={} checked_rows={} paid={} buyer_cost={cost} buyer_saving={} seller_net={} world_spent={} cells={} units={}",
            r.offer,r.receipt,r.seller,r.buyer,r.rows,r.paid,direct as i64-cost as i64,r.paid as i64-r.seller as i64-r.wakes as i64,r.seller+r.buyer,r.cells,r.units);
    }
    println!("U31C NATIVE cases=4 price={KNOWLEDGE_PRICE} capital_each={CAPITAL}");
}

const BUYERS:usize=5;
fn buyer_offset(i:usize)->i64{3000*(i as i64+1)}
fn buyer_key(i:usize,key:i64)->i64{key+buyer_offset(i)}
fn batch_buyer(i:usize)->(Vec<Op>,usize){batch_buyer_dormant(i,false)}
fn batch_buyer_dormant(i:usize,dormant:bool)->(Vec<Op>,usize){
    let (mut c,e)=buyer_graph_dormant(dormant);
    // Only address literals feeding Read/Write, plus the two pointer
    // values and the end-of-evidence bound, require relocation.
    // Preserve the shared offer and descriptor addresses.
    let delta=buyer_offset(i);
    let original=c.clone();
    for op in &mut c{
        if let Op::Const{dst,value,next}=op{
            if *dst==3&&((220..=241).contains(value)){
                assert!(matches!(&original[*next],Op::Read{address:3,..}|Op::Write{address:3,..}));
                *value+=delta;
            }else if (*dst==0&&*value==V_BEGIN)||(*dst==1&&*value==V_END){
                *value+=delta;
            }
        }
    }
    (c,e)
}
fn batch_seller(dispatch_only:bool)->(Vec<Op>,usize,usize){
    let (mut c,e,a)=first_fit_graph(false);
    let halt=emit(&mut c,Op::Halt);
    let mut next=halt;
    for i in (0..BUYERS).rev(){
        let resume=if dispatch_only{next}else{
            let poll=emit(&mut c,Op::Halt);
            let nonzero=emit(&mut c,Op::Branch{test:0,nonzero:next,zero:poll});
            let read_receipt=read(&mut c,buyer_key(i,RECEIPT),0,nonzero);
            c[poll]=Op::Const{dst:3,value:0,next:read_receipt};poll
        };
        let wake=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:resume});
        let one=emit(&mut c,Op::Const{dst:3,value:1,next:wake});
        next=emit(&mut c,Op::Const{dst:2,value:(i+2) as i64,next:one});
    }
    c[0]=Op::Const{dst:3,value:0,next};
    // Read defaults to zero for absent cells? Do not rely on that:
    // initialize each receipt natively before any buyer is woken.
    let mut entry=e;
    if !dispatch_only{for i in 0..BUYERS{entry=constant(&mut c,buyer_key(i,RECEIPT),0,entry);}}
    (c,entry,a)
}
#[derive(Default)]
struct BatchExchange{
    seller:u64,buyer:[u64;BUYERS],paid:[u64;BUYERS],wakes:[u64;BUYERS],
    rows:[usize;BUYERS],receipt:[Option<i64>;BUYERS],offer:Option<i64>,
    cells:usize,units:usize,nodes:usize,
}
fn batch_exchange(seller_rows:&[[i64;4]],buyers:&[Vec<[i64;4]>;BUYERS],dispatch_only:bool)->BatchExchange{
    let (sc,se,admit)=batch_seller(dispatch_only);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.clone(),CAPITAL);p.pc=se;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,seller_rows);
    let mut codes=vec![];
    let mut r=BatchExchange::default();r.nodes=sc.len();
    for i in 0..BUYERS{
        let (bc,be)=batch_buyer(i);
        let mut p=Process::new(2+i as u64,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
        install_rows(&mut w,buyer_key(i,V_BEGIN),&buyers[i]);
        r.nodes+=bc.len();codes.push(bc);
    }
    assert!(r.nodes<=4096);
    let (ids,fits)=expected(seller_rows);let mut seen=vec![];
    let mut total=0_u64;
    loop{
        let before=w.process(1).unwrap().credits;
        let cb:[u64;BUYERS]=std::array::from_fn(|i|w.process(2+i as u64).unwrap().credits);
        if !w.step(){break;}
        total+=1;
        let ev=w.events().last().unwrap().clone();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        assert_eq!(w.total_compute_inventory(),Some((BUYERS as u64+1)*CAPITAL-total));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        if ev.process==1{
            r.seller+=1;
            if ev.pc==admit{seen.push(w.cell(ID).unwrap());}
            for i in 0..BUYERS{
                let now=w.process(2+i as u64).unwrap().credits;
                if now>cb[i]{
                    assert_eq!((cb[i],now),(0,1));
                    assert_eq!(before-w.process(1).unwrap().credits,2);
                    assert!(r.offer.is_some()&&r.wakes[..i].iter().all(|&n|n==1));
                    if !dispatch_only{assert!(r.receipt[..i].iter().all(Option::is_some));}
                    r.wakes[i]+=1;assert_eq!(r.wakes[i],1);
                }
            }
            match &ev.kind{
                EventKind::CellRead{key,..}=>assert!((G..=OFFER).contains(key)||(BEGIN..END).contains(key)
                    ||(!dispatch_only&&(0..BUYERS).any(|i|*key==buyer_key(i,RECEIPT)))), 
                EventKind::CellWritten{key,value}=>{
                    assert!((G..=OFFER).contains(key)||(!dispatch_only&&*value==0&&(0..BUYERS).any(|i|*key==buyer_key(i,RECEIPT))));
                    if *key==OFFER&&*value!=0{
                        assert!(r.offer.replace(*value).is_none());
                        assert_eq!(w.cell(LAST),Some(fits.first().copied().unwrap_or(-1)));
                    }
                },
                _=>{},
            }
        }else{
            let i=(ev.process-2) as usize;assert!(i<BUYERS);r.buyer[i]+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{
                assert_eq!(gain,KNOWLEDGE_PRICE as u64);assert_eq!(r.rows[i],27);
                assert!(r.receipt[i].is_none());r.paid[i]+=gain;
            }
            match &ev.kind{
                EventKind::CellRead{key,..}=>{
                    assert!([LAST,OFFER].contains(key)||(buyer_key(i,220)..=buyer_key(i,241)).contains(key)
                        ||(buyer_key(i,V_BEGIN)..buyer_key(i,V_END)).contains(key));
                    if [LAST,OFFER].contains(key){assert!(r.offer.is_some()&&r.wakes[i]==1);}
                },
                EventKind::CellWritten{key,value}=>{
                    assert!((buyer_key(i,220)..=buyer_key(i,234)).contains(key)
                        ||[buyer_key(i,RECEIPT),buyer_key(i,V_PTR)].contains(key));
                    if *key==buyer_key(i,S_VALID)&&*value==1{
                        let id=w.cell(buyer_key(i,S_NEW)).unwrap() as usize;
                        let ptr=w.cell(buyer_key(i,V_PTR)).unwrap();
                        assert_eq!(ptr,buyer_key(i,V_BEGIN)+4*r.rows[i] as i64);
                        let row=buyers[i][r.rows[i]];
                        assert_eq!(w.cell(buyer_key(i,S_OUT)),Some(oracle(id/81,(id%81)/9,id%9,[row[0],row[1],row[2]])));
                        r.rows[i]+=1;
                    }
                    if *key==buyer_key(i,RECEIPT){assert!(r.receipt[i].replace(*value).is_none());}
                },
                _=>{},
            }
        }
    }
    let want=fits.first().copied();
    let length=want.map_or(ids.len(),|id|ids.iter().position(|&x|x==id).unwrap()+1);
    assert_eq!(seen,ids[..length]);assert_eq!(r.wakes,[1;BUYERS]);
    assert_eq!(r.offer,Some(if want.is_some(){1}else{-1}));
    assert_eq!(w.cell(LAST),Some(want.unwrap_or(-1)));
    assert_eq!(w.available_compute_pool(),0);
    assert_eq!(w.process(1).unwrap().credits,CAPITAL+r.paid.iter().sum::<u64>()-r.seller-BUYERS as u64);
    assert!(w.process(1).unwrap().stopped);assert_eq!(w.process(1).unwrap().code.nodes,sc);
    for i in 0..BUYERS{
        let accepted=want.is_some_and(|id|expected(&buyers[i]).1.contains(&id));
        assert_eq!(r.receipt[i],Some(if accepted{1}else{-1}));
        assert_eq!(r.paid[i],if accepted{KNOWLEDGE_PRICE as u64}else{0});
        let p=w.process(2+i as u64).unwrap();
        assert!(p.stopped);assert_eq!(p.code.nodes,codes[i]);
        assert_eq!(p.credits,CAPITAL+1-r.paid[i]-r.buyer[i]);
        check_rows(&w,buyer_key(i,V_BEGIN),&buyers[i]);
    }
    check_rows(&w,BEGIN,seller_rows);
    assert_eq!(total,r.seller+r.buyer.iter().sum::<u64>());
    r
}
#[test]
fn u31d_shared_knowledge_amortization(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    for name in ["conditional","alternate","one_incompatible"]{
        let seller=inputs.iter().map(|&v|{
            let [a,x,y]=v;
            [a,x,y,if name=="conditional"{if a==y{x}else{a}}else{oracle(2,3,6,v)}]
        }).collect::<Vec<_>>();
        let mut buyers:[Vec<[i64;4]>;BUYERS]=std::array::from_fn(|_|seller.clone());
        if name=="one_incompatible"{buyers[2][26][3]+=1000;}
        let r=batch_exchange(&seller,&buyers,false);
        let mut reference=0_u64;let mut accepted=0;let mut buyer_savings=0_i64;
        for i in 0..BUYERS{
            let (direct,id)=self_search(&buyers[i]);
            let cost=r.buyer[i]+r.paid[i]-r.wakes[i];
            if r.receipt[i]==Some(1){
                assert!(id.is_some());assert_eq!(r.rows[i],27);assert!(cost<direct);
                reference+=direct;accepted+=1;buyer_savings+=direct as i64-cost as i64;
            }else{assert_eq!(name,"one_incompatible");assert_eq!(i,2);assert_eq!(r.paid[i],0);}
            println!("U31D BUYER name={name} pid={} receipt={:?} direct_steps={direct} cost={cost} paid={} rows={}",i+2,r.receipt[i],r.paid[i],r.rows[i]);
        }
        let paid=r.paid.iter().sum::<u64>();
        let spent=r.seller+r.buyer.iter().sum::<u64>();
        let net=paid as i64-r.seller as i64-BUYERS as i64;
        println!("U31D CASE name={name} accepted={accepted} seller_steps={} receipts={paid} seller_net={net} buyer_savings={buyer_savings} successful_self_search_reference={reference} world_spent={spent} nodes={} cells={} units={}",r.seller,r.nodes,r.cells,r.units);
        // Historical U31d failed the alternate positivity gate. Preserve
        // that falsification as an explicit negative regression, not a pass
        // for the original protocol's economic claim.
        if name!="one_incompatible"{assert_eq!(accepted,BUYERS);assert!(spent<reference);assert_eq!(net>0,name=="conditional");}
        else{assert_eq!(accepted,BUYERS-1);}
    }
    println!("U31D NATIVE cases=3 buyers={BUYERS} price={KNOWLEDGE_PRICE} alternate_recovery=false");
}

#[test]
fn u31e_nonblocking_knowledge_dissemination(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    for name in ["conditional","alternate","one_incompatible"]{
        let seller=inputs.iter().map(|&v|{
            let [a,x,y]=v;
            [a,x,y,if name=="conditional"{if a==y{x}else{a}}else{oracle(2,3,6,v)}]
        }).collect::<Vec<_>>();
        let mut buyers:[Vec<[i64;4]>;BUYERS]=std::array::from_fn(|_|seller.clone());
        if name=="one_incompatible"{buyers[2][26][3]+=1000;}
        let a=batch_exchange(&seller,&buyers,false);
        let b=batch_exchange(&seller,&buyers,true);
        assert_eq!(a.offer,b.offer);assert_eq!(a.receipt,b.receipt);assert_eq!(a.rows,b.rows);
        assert_eq!(a.paid,b.paid);assert_eq!(a.wakes,b.wakes);assert_eq!(a.buyer,b.buyer);
        assert!(b.seller<a.seller);assert!(b.nodes<a.nodes);
        let mut reference=0_u64;let mut savings=0_i64;let mut accepted=0;
        for i in 0..BUYERS{
            let (direct,id)=self_search(&buyers[i]);
            if b.receipt[i]==Some(1){
                assert!(id.is_some());assert_eq!(b.rows[i],27);
                let cost=b.buyer[i]+b.paid[i]-b.wakes[i];
                assert!(cost<direct);reference+=direct;savings+=direct as i64-cost as i64;accepted+=1;
            }else{assert_eq!(name,"one_incompatible");assert_eq!(i,2);assert_eq!(b.paid[i],0);}
        }
        let paid=b.paid.iter().sum::<u64>();
        let serial_net=paid as i64-a.seller as i64-BUYERS as i64;
        let dispatch_net=paid as i64-b.seller as i64-BUYERS as i64;
        let serial_spent=a.seller+a.buyer.iter().sum::<u64>();
        let dispatch_spent=b.seller+b.buyer.iter().sum::<u64>();
        assert_eq!(serial_spent-dispatch_spent,a.seller-b.seller);
        println!("U31E CASE name={name} accepted={accepted} receipts={paid} serial_seller_steps={} dispatch_seller_steps={} serial_net={serial_net} dispatch_net={dispatch_net} buyer_savings={savings} successful_self_search_reference={reference} serial_world_spent={serial_spent} dispatch_world_spent={dispatch_spent} nodes={} cells={} units={}",
            a.seller,b.seller,b.nodes,b.cells,b.units);
        if name!="one_incompatible"{
            assert_eq!(accepted,BUYERS);assert!(dispatch_net>0);assert!(dispatch_spent<reference);
            assert_eq!(serial_net>0,name=="conditional");
        }else{assert_eq!(accepted,BUYERS-1);}
    }
    println!("U31E NATIVE cases=3 buyers={BUYERS} price={KNOWLEDGE_PRICE} seller_stopped=true");
}

const RESUMED:i64=109;
struct DormantSeller{code:Vec<Op>,entry:usize,admit:usize,deposit:[usize;BUYERS],draw:[usize;BUYERS]}
fn dormant_seller()->DormantSeller{
    let (mut c,e,admit)=first_fit_graph(false);
    let halt=emit(&mut c,Op::Halt);
    let resumed=constant(&mut c,RESUMED,1,halt);
    let mut next=resumed;
    let mut deposit=[0;BUYERS];let mut draw=[0;BUYERS];
    for i in (0..BUYERS).rev(){
        // Receipt is the verified verdict, published before the transfer.
        // The actor is eligible again only after the actual transfer.
        let b=emit(&mut c,Op::Branch{test:0,nonzero:next,zero:halt});
        let receipt=read(&mut c,buyer_key(i,RECEIPT),0,b);
        draw[i]=emit(&mut c,Op::DrawCompute{amount:0,next:receipt});
        deposit[i]=emit(&mut c,Op::ReturnCompute{amount:0,next:draw[i]});
        let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:deposit[i]});
        let three=emit(&mut c,Op::Const{dst:1,value:3,next:sub});
        let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:three});
        let wake=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:sense});
        let one=emit(&mut c,Op::Const{dst:3,value:1,next:wake});
        next=emit(&mut c,Op::Const{dst:2,value:(i+2) as i64,next:one});
    }
    c[0]=Op::Const{dst:3,value:0,next};
    let entry=constant(&mut c,RESUMED,0,e);
    DormantSeller{code:c,entry,admit,deposit,draw}
}
#[derive(Default)]
struct DormantExchange{
    base:BatchExchange,reject_wakes:[u64;BUYERS],deposits:[u64;BUYERS],
    draws:[u64;BUYERS],settled:[bool;BUYERS],sleep_ticks:[u64;BUYERS],resumed:bool,
}
fn dormant_exchange(seller_rows:&[[i64;4]],buyers:&[Vec<[i64;4]>;BUYERS])->DormantExchange{
    let sc=dormant_seller();
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.code.clone(),CAPITAL);p.pc=sc.entry;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,seller_rows);
    let mut codes=vec![];
    let mut r=DormantExchange::default();r.base.nodes=sc.code.len();
    for i in 0..BUYERS{
        let (bc,be)=batch_buyer_dormant(i,true);
        let mut p=Process::new(2+i as u64,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
        install_rows(&mut w,buyer_key(i,V_BEGIN),&buyers[i]);
        r.base.nodes+=bc.len();codes.push(bc);
    }
    assert!(r.base.nodes<=4096);
    let (ids,fits)=expected(seller_rows);let mut seen=vec![];
    let mut total=0_u64;let mut sleeping:Option<usize>=None;
    loop{
        let before=w.process(1).unwrap().credits;
        let pool=w.available_compute_pool();
        let cb:[u64;BUYERS]=std::array::from_fn(|i|w.process(2+i as u64).unwrap().credits);
        if !w.step(){break;}
        total+=1;
        let ev=w.events().last().unwrap().clone();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        assert_eq!(w.total_compute_inventory(),Some((BUYERS as u64+1)*CAPITAL-total));
        r.base.cells=r.base.cells.max(w.used_cells());r.base.units=r.base.units.max(w.occupied_units());
        if let Some(i)=sleeping{
            assert_eq!(before,0);assert_ne!(ev.process,1);
            assert!(!w.process(1).unwrap().stopped);
            assert_eq!(w.process(1).unwrap().pc,sc.draw[i]);
            r.sleep_ticks[i]+=1;
        }
        if ev.process==1{
            r.base.seller+=1;
            if ev.pc==sc.admit{seen.push(w.cell(ID).unwrap());}
            if let Some(i)=sc.deposit.iter().position(|&pc|pc==ev.pc){
                assert!(sleeping.is_none()&&r.base.wakes[i]==1&&!r.settled[i]);
                assert!(r.base.receipt[i].is_none());
                assert_eq!(w.process(1).unwrap().credits,0);
                assert_eq!(w.process(1).unwrap().pc,sc.draw[i]);
                assert!(!w.process(1).unwrap().stopped);
                let amount=w.available_compute_pool()-pool;
                assert_eq!(amount,before-1);assert!(amount>0);
                r.deposits[i]=amount;sleeping=Some(i);
            }
            if let Some(i)=sc.draw.iter().position(|&pc|pc==ev.pc){
                assert!(r.settled[i]&&sleeping.is_none());
                assert_eq!(pool-w.available_compute_pool(),r.deposits[i]);
                assert_eq!(w.process(1).unwrap().credits,before-1+r.deposits[i]);
                r.draws[i]=r.deposits[i];
            }
            for i in 0..BUYERS{
                let now=w.process(2+i as u64).unwrap().credits;
                if now>cb[i]{
                    assert_eq!((cb[i],now),(0,1));assert_eq!(before-w.process(1).unwrap().credits,2);
                    assert!(r.offer_is_ready()&&r.settled[..i].iter().all(|&v|v));
                    r.base.wakes[i]+=1;assert_eq!(r.base.wakes[i],1);
                }
            }
            match &ev.kind{
                EventKind::CellRead{key,..}=>assert!((G..=OFFER).contains(key)||(BEGIN..END).contains(key)
                    ||(0..BUYERS).any(|i|*key==buyer_key(i,RECEIPT)&&r.settled[i])),
                EventKind::CellWritten{key,value}=>{
                    assert!((G..=OFFER).contains(key)||*key==RESUMED);
                    if *key==OFFER&&*value!=0{
                        assert!(r.base.offer.replace(*value).is_none());
                        assert_eq!(w.cell(LAST),Some(fits.first().copied().unwrap_or(-1)));
                    }
                    if *key==RESUMED&&*value==1{
                        assert!(r.settled.iter().all(|&v|v));assert_eq!(r.draws,r.deposits);
                        assert!(!r.resumed);r.resumed=true;
                    }
                },
                _=>{},
            }
        }else{
            let i=(ev.process-2) as usize;assert!(i<BUYERS);r.base.buyer[i]+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{
                assert_eq!(sleeping,Some(i));assert!(!r.settled[i]);
                match r.base.receipt[i]{
                    Some(1)=>{assert_eq!(gain,KNOWLEDGE_PRICE as u64);assert_eq!(r.base.rows[i],27);r.base.paid[i]+=gain;},
                    Some(-1)=>{assert_eq!(gain,1);r.reject_wakes[i]+=1;},
                    _=>panic!("wake before native verdict"),
                }
                r.settled[i]=true;sleeping=None;
            }
            match &ev.kind{
                EventKind::CellRead{key,..}=>{
                    assert!([LAST,OFFER].contains(key)||(buyer_key(i,220)..=buyer_key(i,241)).contains(key)
                        ||(buyer_key(i,V_BEGIN)..buyer_key(i,V_END)).contains(key));
                    if [LAST,OFFER].contains(key){assert!(r.base.offer.is_some()&&r.base.wakes[i]==1);}
                },
                EventKind::CellWritten{key,value}=>{
                    assert!((buyer_key(i,220)..=buyer_key(i,234)).contains(key)
                        ||[buyer_key(i,RECEIPT),buyer_key(i,V_PTR)].contains(key));
                    if *key==buyer_key(i,S_VALID)&&*value==1{
                        let id=w.cell(buyer_key(i,S_NEW)).unwrap() as usize;
                        let ptr=w.cell(buyer_key(i,V_PTR)).unwrap();
                        assert_eq!(ptr,buyer_key(i,V_BEGIN)+4*r.base.rows[i] as i64);
                        let row=buyers[i][r.base.rows[i]];
                        assert_eq!(w.cell(buyer_key(i,S_OUT)),Some(oracle(id/81,(id%81)/9,id%9,[row[0],row[1],row[2]])));
                        r.base.rows[i]+=1;
                    }
                    if *key==buyer_key(i,RECEIPT){
                        assert!(r.base.receipt[i].replace(*value).is_none());assert!(!r.settled[i]);
                    }
                },
                _=>{},
            }
        }
    }
    let want=fits.first().copied();
    let length=want.map_or(ids.len(),|id|ids.iter().position(|&x|x==id).unwrap()+1);
    assert_eq!(seen,ids[..length]);assert_eq!(r.base.wakes,[1;BUYERS]);
    assert_eq!(r.base.offer,Some(if want.is_some(){1}else{-1}));
    assert_eq!(w.cell(LAST),Some(want.unwrap_or(-1)));
    assert!(r.resumed&&sleeping.is_none());assert_eq!(r.draws,r.deposits);
    assert!(r.sleep_ticks.iter().all(|&n|n>0));
    assert_eq!(w.available_compute_pool(),0);
    assert_eq!(w.process(1).unwrap().credits,CAPITAL+r.base.paid.iter().sum::<u64>()+r.reject_wakes.iter().sum::<u64>()-r.base.seller-BUYERS as u64);
    assert!(w.process(1).unwrap().stopped);assert_eq!(w.process(1).unwrap().code.nodes,sc.code);
    for i in 0..BUYERS{
        let accepted=want.is_some_and(|id|expected(&buyers[i]).1.contains(&id));
        assert_eq!(r.base.receipt[i],Some(if accepted{1}else{-1}));
        assert_eq!(r.base.paid[i],if accepted{KNOWLEDGE_PRICE as u64}else{0});
        assert_eq!(r.reject_wakes[i],u64::from(!accepted));
        let p=w.process(2+i as u64).unwrap();
        assert!(p.stopped);assert_eq!(p.code.nodes,codes[i]);
        assert_eq!(p.credits,CAPITAL+1-r.base.paid[i]-r.reject_wakes[i]-r.base.buyer[i]);
        check_rows(&w,buyer_key(i,V_BEGIN),&buyers[i]);
    }
    check_rows(&w,BEGIN,seller_rows);
    assert_eq!(total,r.base.seller+r.base.buyer.iter().sum::<u64>());
    r
}
impl DormantExchange{fn offer_is_ready(&self)->bool{self.base.offer.is_some()}}
#[test]
fn u31f_settlement_driven_dormancy(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    for name in ["conditional","alternate","one_incompatible"]{
        let seller=inputs.iter().map(|&v|{
            let [a,x,y]=v;
            [a,x,y,if name=="conditional"{if a==y{x}else{a}}else{oracle(2,3,6,v)}]
        }).collect::<Vec<_>>();
        let mut buyers:[Vec<[i64;4]>;BUYERS]=std::array::from_fn(|_|seller.clone());
        if name=="one_incompatible"{buyers[2][26][3]+=1000;}
        let serial=batch_exchange(&seller,&buyers,false);
        let dispatch=batch_exchange(&seller,&buyers,true);
        let r=dormant_exchange(&seller,&buyers);let b=&r.base;
        assert_eq!(b.receipt,serial.receipt);assert_eq!(b.paid,serial.paid);
        assert_eq!(b.rows,serial.rows);assert_eq!(b.offer,serial.offer);
        assert!(b.seller<serial.seller);assert!(b.seller>dispatch.seller);
        let mut reference=0_u64;let mut savings=0_i64;let mut accepted=0;
        for i in 0..BUYERS{
            let (direct,id)=self_search(&buyers[i]);
            if b.receipt[i]==Some(1){
                assert!(id.is_some());assert_eq!(b.rows[i],27);
                let cost=b.buyer[i]+b.paid[i]+r.reject_wakes[i]-b.wakes[i];
                assert!(cost<direct);reference+=direct;savings+=direct as i64-cost as i64;accepted+=1;
            }
        }
        let paid=b.paid.iter().sum::<u64>();let reject=r.reject_wakes.iter().sum::<u64>();
        let net=paid as i64+reject as i64-b.seller as i64-BUYERS as i64;
        let spent=b.seller+b.buyer.iter().sum::<u64>();
        println!("U31F CASE name={name} accepted={accepted} seller_steps={} receipts={paid} rejection_wake={reject} seller_net={net} buyer_savings={savings} successful_self_search_reference={reference} world_spent={spent} sleep_ticks={:?} deposits={:?} draws={:?} nodes={} cells={} units={} resumed={}",b.seller,r.sleep_ticks,r.deposits,r.draws,b.nodes,b.cells,b.units,r.resumed);
        if name!="one_incompatible"{assert_eq!(accepted,BUYERS);assert!(net>0);assert!(spent<reference);}
        else{assert_eq!(accepted,BUYERS-1);assert_eq!(reject,1);}
    }
    println!("U31F NATIVE cases=3 buyers={BUYERS} price={KNOWLEDGE_PRICE} same_pid_resumed=true");
}

const RESTORE:i64=110;
struct RestoreGraph{code:Vec<Op>,entry:usize,deposit:usize,restore:usize,partial:Option<usize>}
fn restore_seller(recover:bool)->RestoreGraph{
    let (mut c,e,_)=first_fit_graph(false);
    let halt=emit(&mut c,Op::Halt);
    let full=constant(&mut c,RESTORE,1,halt);
    let (restore,partial)=if recover{
        let degraded=constant(&mut c,RESTORE,-1,halt);
        let partial=emit(&mut c,Op::DrawCompute{amount:0,next:degraded});
        let sense=emit(&mut c,Op::SenseComputePool{dst:0,next:partial});
        let b=emit(&mut c,Op::Branch{test:1,nonzero:full,zero:sense});
        (emit(&mut c,Op::TryDrawCompute{amount:0,dst:1,next:b}),Some(partial))
    }else{(emit(&mut c,Op::DrawCompute{amount:0,next:full}),None)};
    let deposit=emit(&mut c,Op::ReturnCompute{amount:0,next:restore});
    let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:deposit});
    let three=emit(&mut c,Op::Const{dst:1,value:3,next:sub});
    let sense=emit(&mut c,Op::SenseOwnCredits{dst:0,next:three});
    let wake=emit(&mut c,Op::TransferCompute{recipient:2,amount:3,next:sense});
    let one=emit(&mut c,Op::Const{dst:3,value:1,next:wake});
    c[0]=Op::Const{dst:2,value:2,next:one};
    let entry=constant(&mut c,RESTORE,0,e);
    RestoreGraph{code:c,entry,deposit,restore,partial}
}
fn competing_buyer(extra:i64)->(Vec<Op>,usize,usize){
    let (mut c,e)=buyer_graph_dormant(true);
    let commits=c.iter().filter_map(|op|{
        if let Op::Const{dst:0,value:1,next:a}=op{
            if let Op::Const{dst:3,value:RECEIPT,next:w}=&c[*a]{
                if matches!(&c[*w],Op::Write{address:3,value:0,..}){return Some(*w);}
            }
        }
        None
    }).collect::<Vec<_>>();
    assert_eq!(commits.len(),1);
    let w=commits[0];let next=match &c[w]{Op::Write{next,..}=>*next,_=>unreachable!()};
    let draw=emit(&mut c,Op::DrawCompute{amount:0,next});
    let amount=emit(&mut c,Op::Const{dst:0,value:extra,next:draw});
    c[w]=Op::Write{address:3,value:0,next:amount};
    (c,e,draw)
}
#[derive(Default,Debug)]
struct RestoreRun{
    seller:u64,buyer:u64,deposit:u64,restored:u64,withdrawn:u64,
    paid:u64,sleep_ticks:u64,status:i64,trapped:bool,seller_credit:u64,buyer_credit:u64,pool:u64,
}
fn restore_competition(rows:&[[i64;4]],extra:i64,recover:bool)->RestoreRun{
    let sc=restore_seller(recover);let (bc,be,extra_pc)=competing_buyer(extra);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.code.clone(),CAPITAL);p.pc=sc.entry;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,rows);install_rows(&mut w,V_BEGIN,rows);
    let mut r=RestoreRun::default();let mut sleeping=false;let mut checked=0_usize;let mut wake=0;
    let mut offered=false;let mut extra_seen=false;let mut receipt=false;
    loop{
        let before=w.process(1).unwrap().credits;let buyer_before=w.process(2).unwrap().credits;
        let pool=w.available_compute_pool();
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();
        if sleeping{
            assert_eq!(before,0);assert_eq!(ev.process,2);assert_eq!(w.process(1).unwrap().pc,sc.restore);
            assert!(!w.process(1).unwrap().stopped);r.sleep_ticks+=1;
        }
        if ev.process==1{
            r.seller+=1;
            if w.process(2).unwrap().credits>buyer_before{
                assert_eq!((buyer_before,w.process(2).unwrap().credits),(0,1));assert!(offered);wake+=1;
            }
            if ev.pc==sc.deposit{
                assert!(!sleeping&&wake==1&&!receipt);assert_eq!(w.process(1).unwrap().credits,0);
                r.deposit=w.available_compute_pool()-pool;assert_eq!(r.deposit,before-1);
                sleeping=true;
            }
            if ev.pc==sc.restore{
                assert!(!sleeping&&receipt&&extra_seen);assert_eq!(r.paid,KNOWLEDGE_PRICE as u64);
                assert_eq!(pool,r.deposit-extra as u64);
                match &ev.kind{
                    EventKind::Trapped(message)=>{
                        assert!(!recover&&extra>0);assert_eq!(message,"insufficient world compute pool");
                        r.trapped=true;assert_eq!(w.available_compute_pool(),pool);
                    },
                    EventKind::ComputeDrawTried{requested,available_before,success}=>{
                        assert!(recover);assert_eq!(*requested,r.deposit);assert_eq!(*available_before,pool);
                        assert_eq!(*success,extra==0);r.restored+=pool-w.available_compute_pool();
                    },
                    _=>{assert!(!recover&&extra==0);r.restored+=pool-w.available_compute_pool();}
                }
            }else{assert!(!matches!(&ev.kind,EventKind::Trapped(_)));}
            if sc.partial==Some(ev.pc){
                assert!(recover&&extra>0);assert_eq!(r.restored,0);assert_eq!(pool,r.deposit-extra as u64);
                r.restored+=pool-w.available_compute_pool();
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==OFFER&&*value==1{assert!(!offered);offered=true;assert_eq!(w.cell(LAST),Some(90));}
                if *key==RESTORE&&*value!=0{
                    assert_eq!(r.status,0);r.status=*value;
                    assert_eq!(r.restored,r.deposit-extra as u64);
                }
            }
        }else{
            assert_eq!(ev.process,2);r.buyer+=1;assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
            if ev.pc==extra_pc{
                assert!(sleeping&&receipt&&!extra_seen);assert_eq!(pool,r.deposit);
                r.withdrawn=pool-w.available_compute_pool();assert_eq!(r.withdrawn,extra as u64);
                assert_eq!(w.process(2).unwrap().credits,buyer_before-1+r.withdrawn);extra_seen=true;
            }
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{
                assert!(sleeping&&receipt&&extra_seen);assert_eq!(gain,KNOWLEDGE_PRICE as u64);
                assert_eq!(checked,27);r.paid+=gain;sleeping=false;
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==S_VALID&&*value==1{
                    let row=rows[checked];assert_eq!(w.cell(V_PTR),Some(V_BEGIN+4*checked as i64));
                    assert_eq!(w.cell(S_OUT),Some(row[3]));checked+=1;
                }
                if *key==RECEIPT{assert_eq!(*value,1);assert_eq!(checked,27);assert!(!receipt);receipt=true;}
            }
        }
        assert_eq!(w.total_compute_inventory(),Some(2*CAPITAL-r.seller-r.buyer));
    }
    assert!(offered&&receipt&&extra_seen&&!sleeping);assert_eq!(wake,1);
    assert!(r.sleep_ticks>0);assert_eq!(r.paid,KNOWLEDGE_PRICE as u64);
    r.seller_credit=w.process(1).unwrap().credits;r.buyer_credit=w.process(2).unwrap().credits;
    r.pool=w.available_compute_pool();
    assert_eq!(r.seller_credit,CAPITAL+r.paid-r.seller-1-r.deposit+r.restored);
    assert_eq!(r.buyer_credit,CAPITAL+1+r.withdrawn-r.paid-r.buyer);
    assert_eq!(r.pool,r.deposit-r.withdrawn-r.restored);
    assert_eq!(r.status,w.cell(RESTORE).unwrap());
    assert!(w.process(1).unwrap().stopped&&w.process(2).unwrap().stopped);
    assert_eq!(w.process(1).unwrap().code.nodes,sc.code);assert_eq!(w.process(2).unwrap().code.nodes,bc);
    check_rows(&w,BEGIN,rows);check_rows(&w,V_BEGIN,rows);
    r
}
#[test]
fn u31g_public_pool_competition(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let rows=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    for recover in [false,true]{
        let mut control=None;
        for extra in [0,1,1000]{
            let r=restore_competition(&rows,extra,recover);
            assert_eq!(r.withdrawn,extra as u64);assert_eq!(r.trapped,!recover&&extra>0);
            assert_eq!(r.status,if extra==0{1}else if recover{-1}else{0});
            if extra==0||recover{assert_eq!(r.restored,r.deposit-extra as u64);assert_eq!(r.pool,0);}
            else{assert_eq!(r.restored,0);assert_eq!(r.pool,r.deposit-extra as u64);}
            if let Some((credit,steps,buyer_steps,deposit))=control{
                assert_eq!(r.buyer,buyer_steps);assert_eq!(r.deposit,deposit);
                if recover{assert_eq!(credit as i64-r.seller_credit as i64,extra+r.seller as i64-steps as i64);}
            }else{control=Some((r.seller_credit,r.seller,r.buyer,r.deposit));}
            println!("U31G CASE recover={recover} extra={extra} deposit={} restored={} paid={} status={} trapped={} seller_steps={} buyer_steps={} seller_credit={} buyer_credit={} pool={} sleep_ticks={}",
                r.deposit,r.restored,r.paid,r.status,r.trapped,r.seller,r.buyer,r.seller_credit,r.buyer_credit,r.pool,r.sleep_ticks);
        }
    }
    println!("U31G NATIVE cases=6 protected_reserve=false");
}

const CUSTODY:i64=111;
struct CustodySeller{code:Vec<Op>,entry:usize,transfer:usize,resume:usize}
fn custody_seller()->CustodySeller{
    let (mut c,e,_)=first_fit_graph(false);
    let halt=emit(&mut c,Op::Halt);
    let full=constant(&mut c,RESTORE,1,halt);
    let partial=constant(&mut c,RESTORE,-1,halt);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:partial,zero:full});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let add=emit(&mut c,Op::Add{dst:1,lhs:1,rhs:2,next:diff});
    let paid=emit(&mut c,Op::Const{dst:2,value:KNOWLEDGE_PRICE-1,next:add});
    let rejected=emit(&mut c,Op::Const{dst:2,value:-1,next:add});
    let yes=read(&mut c,CUSTODY,1,paid);
    let no=read(&mut c,CUSTODY,1,rejected);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(&mut c,Op::Sub{dst:2,lhs:1,rhs:2,next:b});
    let one=emit(&mut c,Op::Const{dst:2,value:1,next:d});
    let receipt=read(&mut c,RECEIPT,1,one);
    let resume=emit(&mut c,Op::SenseOwnCredits{dst:0,next:receipt});
    let transfer=emit(&mut c,Op::TransferCompute{recipient:2,amount:0,next:resume});
    let recipient=emit(&mut c,Op::Const{dst:2,value:2,next:transfer});
    let save=write(&mut c,CUSTODY,0,recipient);
    let sub=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:save});
    let six=emit(&mut c,Op::Const{dst:1,value:6,next:sub});
    c[0]=Op::SenseOwnCredits{dst:0,next:six};
    let entry=constant(&mut c,RESTORE,0,e);
    CustodySeller{code:c,entry,transfer,resume}
}
fn custody_buyer(withheld:i64,no_return:bool)->(Vec<Op>,usize){
    let (mut c,e)=buyer_graph_dormant(true);
    let commits=c.iter().filter_map(|op|{
        if let Op::Const{dst:0,value:v,next:a}=op{
            if [1,-1].contains(v){
                if let Op::Const{dst:3,value:RECEIPT,next:w}=&c[*a]{
                    if matches!(&c[*w],Op::Write{address:3,value:0,..}){return Some((*v,*w));}
                }
            }
        }
        None
    }).collect::<Vec<_>>();
    assert_eq!(commits.len(),2);
    for (verdict,w) in commits{
        let halt=emit(&mut c,Op::Halt);
        let next=if no_return{halt}else{
            let transfer=emit(&mut c,Op::TransferCompute{recipient:2,amount:0,next:halt});
            let recipient=emit(&mut c,Op::Const{dst:2,value:1,next:transfer});
            let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:recipient});
            let adjust=emit(&mut c,Op::Const{dst:1,value:if verdict==1{KNOWLEDGE_PRICE-withheld}else{-withheld},next:add});
            read(&mut c,CUSTODY,0,adjust)
        };
        c[w]=Op::Write{address:3,value:0,next};
    }
    (c,e)
}
#[derive(Default,Debug)]
struct CustodyRun{
    seller:u64,buyer:u64,principal:u64,restitution:u64,sleep_ticks:u64,
    verdict:Option<i64>,status:i64,seller_credit:u64,buyer_credit:u64,
    pool:u64,seller_stopped:bool,
}
fn custody_exchange(seller_rows:&[[i64;4]],buyer_rows:&[[i64;4]],withheld:i64,no_return:bool)->CustodyRun{
    let sc=custody_seller();let (bc,be)=custody_buyer(withheld,no_return);
    let mut w=World::with_strict_capacity(1024,4096,5120);
    let mut p=Process::new(1,sc.code.clone(),CAPITAL);p.pc=sc.entry;w.load(p).unwrap();
    let mut p=Process::new(2,bc.clone(),CAPITAL);p.pc=be;w.load(p).unwrap();
    install_rows(&mut w,BEGIN,seller_rows);install_rows(&mut w,V_BEGIN,buyer_rows);
    let mut r=CustodyRun::default();let mut sleeping=false;let mut checked=0_usize;
    let mut offered=false;let mut resumed=false;
    loop{
        let before=w.process(1).unwrap().credits;
        let buyer_before=w.process(2).unwrap().credits;
        let pool=w.available_compute_pool();
        if !w.step(){break;}
        let ev=w.events().last().unwrap().clone();
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if sleeping{
            assert_eq!(before,0);assert_eq!(ev.process,2);
            assert_eq!(w.process(1).unwrap().pc,sc.resume);
            assert!(!w.process(1).unwrap().stopped);r.sleep_ticks+=1;
        }
        if ev.process==1{
            r.seller+=1;
            assert_eq!(pool,w.available_compute_pool(),"seller must not use public pool");
            if ev.pc==sc.transfer{
                assert!(offered&&!sleeping&&r.principal==0);assert_eq!(buyer_before,0);
                assert_eq!(w.process(1).unwrap().credits,0);
                r.principal=w.process(2).unwrap().credits-buyer_before;
                assert_eq!(r.principal,before-1);assert_eq!(w.cell(CUSTODY),Some(r.principal as i64));
                assert_eq!(w.process(1).unwrap().pc,sc.resume);sleeping=true;
            }
            if ev.pc==sc.resume{
                assert!(!sleeping&&!resumed);assert_eq!(before,r.restitution);assert!(r.verdict.is_some());
                resumed=true;
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==OFFER&&*value==1{assert!(!offered);offered=true;assert_eq!(w.cell(LAST),Some(90));}
                if *key==RESTORE&&*value!=0{
                    assert!(resumed&&r.status==0);r.status=*value;
                }
            }
        }else{
            assert_eq!(ev.process,2);r.buyer+=1;
            let gain=w.process(1).unwrap().credits-before;
            if gain>0{
                assert!(sleeping&&!no_return&&r.restitution==0);
                let fee=if r.verdict==Some(1){KNOWLEDGE_PRICE}else{assert_eq!(r.verdict,Some(-1));0};
                assert_eq!(gain,(r.principal as i64+fee-withheld) as u64);
                assert_eq!(w.process(2).unwrap().credits,buyer_before-1-gain);
                r.restitution=gain;sleeping=false;
            }
            if let EventKind::CellRead{key,..}=&ev.kind{
                assert!(!(BEGIN..END).contains(key));
                if (G..=CUSTODY).contains(key){assert!([LAST,OFFER,CUSTODY].contains(key));}
            }
            if let EventKind::CellWritten{key,value}=&ev.kind{
                if *key==S_VALID&&*value==1{
                    let row=buyer_rows[checked];assert_eq!(w.cell(V_PTR),Some(V_BEGIN+4*checked as i64));
                    let [a,x,y,_]=row;assert_eq!(w.cell(S_OUT),Some(if a==y{x}else{a}));checked+=1;
                }
                if *key==RECEIPT{
                    assert!(r.verdict.replace(*value).is_none());assert_eq!(checked,27);
                }
            }
        }
        assert_eq!(w.total_compute_inventory(),Some(2*CAPITAL-r.seller-r.buyer));
    }
    assert!(offered&&r.verdict.is_some()&&r.principal>0&&r.sleep_ticks>0);
    r.seller_credit=w.process(1).unwrap().credits;r.buyer_credit=w.process(2).unwrap().credits;
    r.pool=w.available_compute_pool();assert_eq!(r.pool,0);
    r.seller_stopped=w.process(1).unwrap().stopped;
    assert!(w.process(2).unwrap().stopped);
    assert_eq!(r.seller_credit,CAPITAL-r.seller-r.principal+r.restitution);
    assert_eq!(r.buyer_credit,CAPITAL-r.buyer+r.principal-r.restitution);
    assert_eq!(r.status,w.cell(RESTORE).unwrap());
    assert_eq!(r.seller_stopped,!no_return);assert_eq!(resumed,!no_return);
    if no_return{
        assert!(sleeping);assert_eq!(r.seller_credit,0);assert_eq!(r.status,0);
        assert_eq!(w.process(1).unwrap().pc,sc.resume);
    }
    assert_eq!(w.process(1).unwrap().code.nodes,sc.code);assert_eq!(w.process(2).unwrap().code.nodes,bc);
    check_rows(&w,BEGIN,seller_rows);check_rows(&w,V_BEGIN,buyer_rows);
    r
}
#[test]
fn u31h_delegated_custody_restitution(){
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let seller=inputs.iter().map(|&[a,x,y]|[a,x,y,if a==y{x}else{a}]).collect::<Vec<_>>();
    let mut mismatched=seller.clone();mismatched[26][3]+=1000;
    let mut control:Option<CustodyRun>=None;
    for (name,withheld,no_return,reject) in [("full",0,false,false),("short_one",1,false,false),
        ("short_thousand",1000,false,false),("rejected",0,false,true),("no_return",0,true,false)]{
        let r=custody_exchange(&seller,if reject{&mismatched}else{&seller},withheld,no_return);
        assert_eq!(r.verdict,Some(if reject{-1}else{1}));
        assert_eq!(r.status,if no_return{0}else if withheld>0{-1}else{1});
        if let Some(a)=&control{
            assert_eq!(r.principal,a.principal);
            if withheld>0{
                assert_eq!(r.buyer,a.buyer);assert_eq!(r.seller,a.seller);
                assert_eq!(a.seller_credit-r.seller_credit,withheld as u64);
            }
        }
        println!("U31H CASE name={name} principal={} restitution={} verdict={:?} status={} seller_steps={} buyer_steps={} seller_credit={} buyer_credit={} pool={} sleep_ticks={} seller_stopped={}",
            r.principal,r.restitution,r.verdict,r.status,r.seller,r.buyer,r.seller_credit,r.buyer_credit,r.pool,r.sleep_ticks,r.seller_stopped);
        if name=="full"{control=Some(r);}
    }
    println!("U31H NATIVE cases=5 protected_reserve=false trust_required=true");
}

#[path="c39_multislot/u31i_private_reserve.rs"]
mod u31i_private_reserve;

#[path="c39_multislot/u32a_knowledge_renewal.rs"]
mod u32a_knowledge_renewal;
