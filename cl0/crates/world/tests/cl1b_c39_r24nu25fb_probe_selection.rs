//! U25f-B: native norm-ordered distinct-query selection for one hypothesis pair.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25fa_pair_prediction.rs"]
mod prediction;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
}
const OLD:i64=100;const NEW:i64=101;const A:i64=102;const X:i64=103;const Y:i64=104;
const OPRED:i64=111;const NPRED:i64=112;const VALID:i64=113;
const NORM:i64=114;const HP:i64=115;const OUT:i64=116;const COUNT:i64=117;const DONE:i64=118;
const BEGIN:i64=2000;const END:i64=2108;const OUTPUT:i64=3000;const BUDGET:u64=1_000_000;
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
fn inc(c:&mut Vec<Op>,key:i64,amount:i64,next:usize)->usize{
    let w=write(c,key,0,next);
    let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let n=emit(c,Op::Const{dst:1,value:amount,next:a});read(c,key,0,n)
}
fn less(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let n=emit(c,Op::Const{dst:1,value:limit,next:d});read(c,key,0,n)
}
fn equal(c:&mut Vec<Op>,key:i64,value:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let n=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,n)
}
fn inc_limit(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let n=emit(c,Op::Const{dst:1,value:limit,next:d});inc(c,key,1,n)
}
fn append_word(c:&mut Vec<Op>,key:i64,next:usize)->usize{
    let next=inc(c,OUT,1,next);
    let w=emit(c,Op::Write{address:3,value:0,next});
    let ptr=read(c,OUT,3,w);read(c,key,0,ptr)
}
fn history_field(c:&mut Vec<Op>,offset:i64,next:usize)->usize{
    let r=emit(c,Op::Read{dst:1,address:3,next});
    let a=emit(c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
    let n=emit(c,Op::Const{dst:2,value:offset,next:a});read(c,HP,3,n)
}
pub(crate) fn graph_with_prediction()->(Vec<Op>,usize,usize){graph_with_modes(false)}
pub(crate) fn graph_with_modes(modes:bool)->(Vec<Op>,usize,usize){let (c,e,p,_)=graph_with_core(modes);(c,e,p)}
pub(crate) fn graph_with_core(modes:bool)->(Vec<Op>,usize,usize,usize){
    let (mut c,predict,core)=prediction::graph_with_core(modes);
    if modes{for op in &mut c{if let Op::Const{dst:3,value,..}=op{if *value==114{*value=119;}}}}
    assert!(matches!(&c[0],Op::Halt));
    let halt=emit(&mut c,Op::Halt);
    let done=constant(&mut c,DONE,1,halt);
    let visit=emit(&mut c,Op::Halt);
    let next_norm=inc_limit(&mut c,NORM,10,visit,done);
    let reset_a=constant(&mut c,A,-3,next_norm);
    let next_a=inc_limit(&mut c,A,4,visit,reset_a);
    let reset_x=constant(&mut c,X,-3,next_a);
    let next_x=inc_limit(&mut c,X,4,visit,reset_x);
    let reset_y=constant(&mut c,Y,-3,next_x);
    let advance=inc_limit(&mut c,Y,4,visit,reset_y);
    let count=inc_limit(&mut c,COUNT,3,advance,done);
    let mut append=count;
    for key in [A,X,Y,OPRED,NPRED].into_iter().rev(){append=append_word(&mut c,key,append);}
    let b=emit(&mut c,Op::Branch{test:2,nonzero:append,zero:advance});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let rhs=read(&mut c,NPRED,1,diff);let lhs=read(&mut c,OPRED,0,rhs);
    let valid=equal(&mut c,VALID,1,lhs,halt);
    // Every actual predictor return (valid or invalid) comes here.
    c[0]=Op::Const{dst:3,value:0,next:valid};

    // Scan the 27 immutable historical input triples; never read labels.
    let scan=emit(&mut c,Op::Halt);
    let check=less(&mut c,HP,END,scan,predict);
    let next_history=inc(&mut c,HP,4,check);
    let mut fields=advance;
    for (i,key) in [A,X,Y].into_iter().enumerate().rev(){
        let b=emit(&mut c,Op::Branch{test:2,nonzero:next_history,zero:fields});
        let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
        let f=history_field(&mut c,i as i64,d);
        fields=read(&mut c,key,0,f);
    }
    c[scan]=Op::Const{dst:3,value:0,next:fields};
    let history=constant(&mut c,HP,BEGIN,check);

    // Increasing L1 norm, then lexicographic enumeration. Every input
    // is predicted at most once even though the cube is scanned by norm.
    let b=emit(&mut c,Op::Branch{test:2,nonzero:advance,zero:history});
    let d=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let mut abs=read(&mut c,NORM,1,d);
    for key in [A,X,Y].into_iter().rev(){
        let plus=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:abs});
        let minus=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:abs});
        let b=emit(&mut c,Op::Branch{test:3,nonzero:minus,zero:plus});
        let cmp=emit(&mut c,Op::LessThan{dst:3,lhs:1,rhs:2,next:b});
        let zero=emit(&mut c,Op::Const{dst:2,value:0,next:cmp});
        abs=read(&mut c,key,1,zero);
    }
    c[visit]=Op::Const{dst:0,value:0,next:abs};
    let mut entry=visit;
    for (key,value) in [(A,-3),(X,-3),(Y,-3),(NORM,0),(HP,BEGIN),(OUT,OUTPUT),(COUNT,0),(DONE,0)]{
        entry=constant(&mut c,key,value,entry);
    }
    if modes{entry=constant(&mut c,119,0,entry);}
    (c,entry,predict,core)
}
pub(crate) fn graph()->(Vec<Op>,usize){let (c,e,_)=graph_with_prediction();(c,e)}
fn oracle(old:i64,new:i64,v:[i64;3])->(i64,i64){
    let [a,x,y]=v;
    let left=match old{1=>a,8=>a+x,_=>unreachable!()};
    let g=new/81;let t=(new%81)/9;let f=new%9;
    let (i,j)=[(0,1),(0,2),(1,2)][g as usize];
    let right=[a,x,y,a+x,a-x,a+y,a-y,i64::from(a<x),i64::from(x<a)][(if v[i]==v[j]{t}else{f}) as usize];
    (left,right)
}
fn expected(old:i64,new:i64,history:&[[i64;4]])->Vec<[i64;5]>{
    let mut out=vec![];
    for norm in 0..=9{for a in -3_i64..=3{for x in -3_i64..=3{for y in -3_i64..=3{
        if a.abs()+x.abs()+y.abs()!=norm||history.iter().any(|r|r[..3]==[a,x,y]){continue;}
        let (p,q)=oracle(old,new,[a,x,y]);
        if p!=q{out.push([a,x,y,p,q]);if out.len()==3{return out;}}
    }}}}
    out
}
struct Run{steps:u64,commit:Option<u64>,rows:Vec<[i64;5]>,calls:usize,cells:usize,units:usize}
fn run(code:&[Op],entry:usize,old:i64,new:i64,history:&[[i64;4]],budget:u64)->Run{
    let mut w=World::with_strict_capacity(208,640,848);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (key,value) in [(OLD,old),(NEW,new)]{w.intervene(Intervention::SetCell{key,value}).unwrap();}
    for (i,row) in history.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let mut r=Run{steps:0,commit:None,rows:vec![],calls:0,cells:0,units:0};
    let mut seen=std::collections::BTreeSet::new();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((A..=DONE).contains(key)||(OUTPUT..OUTPUT+15).contains(key));
            if *key==VALID&&*value==1{
                let v=[w.cell(A).unwrap(),w.cell(X).unwrap(),w.cell(Y).unwrap()];
                assert!(v.iter().all(|x|(-3..=3).contains(x)));
                assert_eq!(w.cell(NORM),Some(v.iter().map(|x|x.abs()).sum()));
                assert!(seen.insert(v));assert!(!history.iter().any(|h|h[..3]==v));
                let (p,q)=oracle(old,new,v);assert_eq!(w.cell(OPRED),Some(p));assert_eq!(w.cell(NPRED),Some(q));
                r.calls+=1;
            }
            if *key==COUNT&&*value>0{
                assert_eq!(*value,r.rows.len() as i64+1);
                let base=OUTPUT+5*(*value-1);
                let row:[i64;5]=std::array::from_fn(|i|w.cell(base+i as i64).unwrap());
                assert_ne!(row[3],row[4]);r.rows.push(row);
            }
            if *key==DONE&&*value==1{assert!(r.commit.replace(r.steps).is_none());}
        }
        if let EventKind::CellRead{key,..}=&ev.kind{
            assert!(!((BEGIN..END).contains(key)&&(*key-BEGIN)%4==3),"selector read historical label");
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in history.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    assert_eq!(w.cell(OLD),Some(old));assert_eq!(w.cell(NEW),Some(new));
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(r.commit.is_some()));
    if r.commit.is_none(){assert_eq!(r.steps,budget);}
    else{assert_eq!(r.steps,r.commit.unwrap()+1);}
    r
}
#[test]
fn u25fb_native_probe_selection(){
    let (code,entry)=graph();assert!(code.len()<=640);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let history=inputs.into_iter().map(|[a,x,y]|[a,x,y,0]).collect::<Vec<_>>();
    let mut peak=0;let mut cells=0;let mut units=0;let mut cases=0;
    for (name,old,new) in [("conditional",1,90),("alternate",8,195),("equivalent",1,9)]{
        let want=expected(old,new,&history);
        let r=run(&code,entry,old,new,&history,BUDGET);
        assert_eq!(r.rows,want);let commit=r.commit.unwrap();
        if name=="conditional"{assert_eq!(r.rows,vec![[0,-1,0,0,-1],[0,1,0,0,1],[-1,0,-1,-1,0]]);}
        if name=="equivalent"{assert_eq!(r.calls,330);assert!(r.rows.is_empty());}
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U25FB CASE name={name} rows={:?} calls={} steps={}",r.rows,r.calls,r.steps);
        if name=="conditional"{
            let cut=run(&code,entry,old,new,&history,commit-1);
            assert!(cut.commit.is_none());assert_eq!(cut.rows,want);cases+=1;
            println!("U25FB CUT budget={} done=0",cut.steps);
        }
    }
    println!("U25FB NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}
