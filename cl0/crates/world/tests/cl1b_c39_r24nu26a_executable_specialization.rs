//! U26a: descriptor-driven native executable specialization, isolated component.
use cl0_world::{EventKind,Intervention,Op,Origin,Process,World};
const ID:i64=100;const A:i64=101;const X:i64=102;const Y:i64=103;
const G:i64=104;const T:i64=105;const F:i64=106;const READY:i64=107;
const RESULT:i64=108;const VALID:i64=109;const BUDGET:u64=2048;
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
fn less(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value:limit,next:d});read(c,key,0,v)
}
// r0 remainder, r1 quotient. The bounded input is validated before division.
fn divmod(c:&mut Vec<Op>,base:i64,next:usize)->usize{
    let head=emit(c,Op::Halt);
    let inc=emit(c,Op::Add{dst:1,lhs:1,rhs:3,next:head});
    let one=emit(c,Op::Const{dst:3,value:1,next:inc});
    let sub=emit(c,Op::Sub{dst:0,lhs:0,rhs:2,next:one});
    let b=emit(c,Op::Branch{test:3,nonzero:next,zero:sub});
    c[head]=Op::LessThan{dst:3,lhs:0,rhs:2,next:b};
    let v=emit(c,Op::Const{dst:2,value:base,next:head});
    emit(c,Op::Const{dst:1,value:0,next:v})
}
fn patch(c:&mut Vec<Op>,key:i64,base:usize,node:usize,next:usize,failure:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:failure,zero:next});
    let d=emit(c,Op::Sub{dst:2,lhs:2,rhs:0,next:b});
    let r=emit(c,Op::ReadNext{dst:2,node:1,next:d});
    let p=emit(c,Op::PatchNext{node:1,target:0,next:r});
    let n=emit(c,Op::Const{dst:1,value:node as i64,next:p});
    let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:n});
    let v=emit(c,Op::Const{dst:1,value:base as i64,next:a});
    read(c,key,0,v)
}
fn trampoline(c:&mut Vec<Op>,targets:&[usize])->usize{
    let base=c.len();
    for &next in targets{emit(c,Op::Const{dst:3,value:0,next});}
    base
}
pub(crate) struct Graph{pub(crate) code:Vec<Op>,pub(crate) entry:usize,pub(crate) edges:[usize;3],pub(crate) bases:[usize;3]}
pub(crate) fn append(mut c:Vec<Op>,scratch:i64,success:usize,failure:usize)->Graph{
    assert!(success<c.len()&&failure<c.len());
    let [id,a,x,y,g,t,f,ready,result_key,valid_key]=std::array::from_fn(|i|scratch+i as i64);
    let valid=constant(&mut c,valid_key,1,success);
    let result=write(&mut c,result_key,0,valid);
    // Atom microblocks and equality-guard microblocks are generic
    // primitives, not task-specific full programs.
    let mut atoms=vec![];
    for d in 0..9{
        let entry=if d<3{read(&mut c,a+d as i64,0,result)}else{
            let op=match d{
                3|5=>Op::Add{dst:0,lhs:0,rhs:1,next:result},
                4|6=>Op::Sub{dst:0,lhs:0,rhs:1,next:result},
                7=>Op::LessThan{dst:0,lhs:0,rhs:1,next:result},
                _=>Op::LessThan{dst:0,lhs:1,rhs:0,next:result},
            };
            let op=emit(&mut c,op);
            let rhs=read(&mut c,if d==5||d==6{y}else{x},1,op);
            read(&mut c,a,0,rhs)
        };atoms.push(entry);
    }
    let atom_base=trampoline(&mut c,&atoms);
    let true_edge=emit(&mut c,Op::Const{dst:3,value:0,next:failure});
    let false_edge=emit(&mut c,Op::Const{dst:3,value:0,next:failure});
    let mut guards=vec![];
    for (i,j) in [(a,x),(a,y),(x,y)]{
        let b=emit(&mut c,Op::Branch{test:2,nonzero:false_edge,zero:true_edge});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let rhs=read(&mut c,j,1,d);guards.push(read(&mut c,i,0,rhs));
    }
    let guard_base=trampoline(&mut c,&guards);
    let guard_edge=emit(&mut c,Op::Const{dst:3,value:0,next:failure});
    let commit=constant(&mut c,ready,1,guard_edge);
    let pf=patch(&mut c,f,atom_base,false_edge,commit,failure);
    let pt=patch(&mut c,t,atom_base,true_edge,pf,failure);
    let pg=patch(&mut c,g,guard_base,guard_edge,pt,failure);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:pg,zero:failure});
    let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let rhs=read(&mut c,f,1,d);let distinct=read(&mut c,t,0,rhs);
    let st=write(&mut c,t,1,distinct);let sf=write(&mut c,f,0,st);
    let tf=divmod(&mut c,9,sf);
    let sg=write(&mut c,g,1,tf);
    let decode=divmod(&mut c,81,sg);
    let input=read(&mut c,id,0,decode);
    let upper=less(&mut c,id,243,input,failure);
    let lower=less(&mut c,id,0,failure,upper);
    let init=constant(&mut c,valid_key,0,lower);
    let entry=constant(&mut c,ready,0,init);
    Graph{code:c,entry,edges:[guard_edge,true_edge,false_edge],bases:[guard_base,atom_base,atom_base]}
}
fn graph()->Graph{append(vec![Op::Halt],ID,0,0)}
fn oracle(id:i64,v:[i64;3])->i64{
    let g=id/81;let t=(id%81)/9;let f=id%9;
    let (i,j)=[(0,1),(0,2),(1,2)][g as usize];
    let [a,x,y]=v;
    [a,x,y,a+x,a-x,a+y,a-y,i64::from(a<x),i64::from(x<a)][(if v[i]==v[j]{t}else{f}) as usize]
}
fn edge(op:&Op)->usize{match op{Op::Const{next,..}=>*next,_=>panic!("not trampoline edge")}}
#[derive(Default)]
struct Run{steps:u64,edits:usize,suppressed:usize,ready:Option<u64>,valid:Option<u64>,result:Option<i64>}
fn run(g:&Graph,id:i64,v:[i64;3],disabled:bool,budget:u64)->Run{
    let mut w=World::with_strict_capacity(32,512,544).with_native_executable_edit_trace();
    if disabled{w=w.with_native_patchnext_disabled();}
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
    for (key,value) in [(ID,id),(A,v[0]),(X,v[1]),(Y,v[2])]{
        w.intervene(Intervention::SetCell{key,value}).unwrap();
    }
    let mut r=Run::default();
    let indices=[id/81,(id%81)/9,id%9];
    let mut expected=g.code.clone();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        assert!(w.used_cells()<=10);
        let ev=w.events().last().unwrap();
        assert_eq!(ev.origin,Origin::Internal(1));
        assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        match &ev.kind{
            EventKind::ExecutableEdgePatched{node,before,after}=>{
                assert!(!disabled);let j=r.edits;assert!(j<3);
                assert_eq!(*node,g.edges[j]);assert_eq!(*before,0);
                assert_eq!(*after,g.bases[j]+indices[j] as usize);
                expected[*node]=Op::Const{dst:3,value:0,next:*after};r.edits+=1;
            },
            EventKind::NativeCodeEditSuppressed{..}=>{assert!(disabled);r.suppressed+=1;},
            EventKind::CellRead{key,..} if r.ready.is_some()=>assert!([A,X,Y].contains(key),"compiled execution read descriptor or decoder scratch"),
            EventKind::CellWritten{key,value}=>{
                assert!((G..=VALID).contains(key));
                if *key==READY&&*value==1{
                    assert_eq!(r.edits,3);assert!(r.ready.replace(r.steps).is_none());
                    for j in 0..3{assert_eq!(edge(&w.process(1).unwrap().code.nodes[g.edges[j]]),g.bases[j]+indices[j] as usize);}
                }
                if *key==VALID&&*value==1{
                    assert!(r.ready.is_some());assert!(r.valid.replace(r.steps).is_none());
                    r.result=w.cell(RESULT);
                }
            },
            _=>{},
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.process(1).unwrap().code.nodes,expected);
    assert_eq!(w.cell(READY).unwrap_or(0),i64::from(r.ready.is_some()));
    assert_eq!(w.cell(VALID).unwrap_or(0),i64::from(r.valid.is_some()));
    for (key,value) in [(ID,id),(A,v[0]),(X,v[1]),(Y,v[2])]{assert_eq!(w.cell(key),Some(value));}
    r
}
#[test]
fn u26a_native_executable_specialization(){
    let g=graph();assert!(g.code.len()<=512);
    let mut cases=0;let mut peak=0;
    for guard in 0..3{for t in 0..9{for f in 0..9{
        if t==f{continue;}
        let id=guard*81+t*9+f;
        // Force opposite guard outcomes for each valid descriptor.
        let mut equal=[7,-2,4];let (i,j)=[(0,1),(0,2),(1,2)][guard as usize];equal[j]=equal[i];
        for v in [equal,[7,-2,4]]{
            let r=run(&g,id,v,false,BUDGET);
            assert_eq!(r.result,Some(oracle(id,v)));assert_eq!(r.edits,3);
            assert_eq!(r.steps,r.valid.unwrap()+1);peak=peak.max(r.steps);cases+=1;
        }
        let r=run(&g,id,[7,-2,4],true,BUDGET);
        assert_eq!(r.suppressed,1);assert_eq!(r.edits,0);
        assert!(r.ready.is_none()&&r.result.is_none());cases+=1;
    }}}
    assert_eq!(cases,648);
    for id in [-1,243,0,91,242]{
        let r=run(&g,id,[7,-2,4],false,BUDGET);
        assert_eq!(r.edits,0);assert!(r.ready.is_none()&&r.result.is_none());cases+=1;
    }
    let r=run(&g,90,[7,-2,4],false,BUDGET);
    let cut=run(&g,90,[7,-2,4],false,r.ready.unwrap()-1);
    assert_eq!(cut.edits,3);assert!(cut.ready.is_none()&&cut.result.is_none());
    cases+=1;
    println!("U26A NATIVE cases={cases} correct_outputs=432 suppressed_controls=216 nodes={} peak_paid_steps={peak}",g.code.len());
}

#[test]
fn u26b_relocated_specialization(){
    const S:i64=400;
    const STATUS:i64=420;
    let v=[7,-2,7];
    for (id,disabled,want) in [(90,false,Some(-2)),(90,true,None),(243,false,None)]{
        // Two explicit exits in the prefix. Input words are written
        // by the native prefix rather than an intervention.
        let mut prefix=vec![Op::Halt];
        let success=constant(&mut prefix,STATUS,1,0);
        let failure=constant(&mut prefix,STATUS,-1,0);
        let bridge=emit(&mut prefix,Op::Halt);
        let mut entry=bridge;
        for (key,value) in [(S,id),(S+1,v[0]),(S+2,v[1]),(S+3,v[2])]{
            entry=constant(&mut prefix,key,value,entry);
        }
        let prefix_len=prefix.len();
        let mut g=append(prefix,S,success,failure);
        g.code[bridge]=Op::Const{dst:3,value:0,next:g.entry};
        assert!(g.edges.iter().all(|e|*e>=prefix_len));
        let mut expected=g.code.clone();
        let mut w=World::with_strict_capacity(32,512,544).with_native_executable_edit_trace();
        if disabled{w=w.with_native_patchnext_disabled();}
        let mut p=Process::new(1,g.code.clone(),BUDGET);p.pc=entry;w.load(p).unwrap();
        let mut steps=0;let mut edits=0;let mut suppressed=0;
        while w.step(){
            steps+=1;assert_eq!(w.total_compute_inventory(),Some(BUDGET-steps));
            let ev=w.events().last().unwrap();
            assert_eq!(ev.origin,Origin::Internal(1));assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
            match &ev.kind{
                EventKind::ExecutableEdgePatched{node,before,after}=>{
                    assert!(!disabled&&want.is_some());assert!(edits<3);
                    assert_eq!(*node,g.edges[edits]);assert_eq!(*before,failure);
                    let d=[id/81,(id%81)/9,id%9][edits] as usize;
                    assert_eq!(*after,g.bases[edits]+d);
                    expected[*node]=Op::Const{dst:3,value:0,next:*after};edits+=1;
                },
                EventKind::NativeCodeEditSuppressed{..}=>{assert!(disabled);suppressed+=1;},
                _=>{},
            }
            if matches!(&ev.kind,EventKind::Halted){break;}
        }
        assert_eq!(w.process(1).unwrap().code.nodes,expected);
        assert_eq!(w.cell(S+9),Some(i64::from(want.is_some())));
        assert_eq!(w.cell(S+7),Some(i64::from(want.is_some())));
        assert_eq!(w.cell(STATUS),Some(if want.is_some(){1}else{-1}));
        assert_eq!(w.cell(S+8),want);
        assert_eq!(edits,if want.is_some(){3}else{0});
        assert_eq!(suppressed,usize::from(disabled));
        println!("U26B CASE id={id} disabled={disabled} result={want:?} edits={edits} steps={steps}");
    }
}
