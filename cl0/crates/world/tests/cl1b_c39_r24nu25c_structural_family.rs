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
pub(crate) fn graph_with_external(external:bool)->(Vec<Op>,usize,usize,usize,usize){
    let mut c=vec![Op::Halt];
    let done=constant(&mut c,DONE,1,0);
    let check=emit(&mut c,Op::Halt);
    let next_g=inc_limit(&mut c,G,3,check,done);
    let reset_t=constant(&mut c,T,0,next_g);
    let next_t=inc_limit(&mut c,T,9,check,reset_t);
    let reset_f=constant(&mut c,F,0,next_t);
    let next_f=inc_limit(&mut c,F,9,check,reset_f);
    let advance=inc(&mut c,ID,1,next_f);

    let fit_count=inc(&mut c,COUNT,1,advance);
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
