//! U25e: compose verified native censuses in one process; no diagnosis yet.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25d_old_family.rs"]
mod old;
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25c_structural_family.rs"]
mod structural;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
    pub fn label(p:&[i64],v:[i64;3])->i64{target(p,v)}
    pub fn old(p:&[i64],v:[i64;3])->i64{eval(p,v)}
}
const OLD_NEAR:i64=108;const OLD_EXACT:i64=109;const OLD_LAST:i64=110;
const OLD_BAD:i64=111;const OLD_DONE:i64=112;const OLD_ID:i64=103;
const NEW_COUNT:i64=195;const NEW_LAST:i64=196;const NEW_DONE:i64=197;const NEW_ID:i64=193;
const PAIR_READY:i64=198;const BOTH_DONE:i64=199;
const BEGIN:i64=2000;const RULE:i64=140;const BUDGET:u64=5_000_000;

fn emit(c:&mut Vec<Op>,op:Op)->usize{let i=c.len();c.push(op);i}
fn read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});emit(c,Op::Const{dst:3,value:key,next:r})
}
fn constant(c:&mut Vec<Op>,key:i64,value:i64,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value:0,next});
    let a=emit(c,Op::Const{dst:3,value:key,next:w});emit(c,Op::Const{dst:0,value,next:a})
}
fn equal(c:&mut Vec<Op>,key:i64,value:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,v)
}
// The source builders use only these primitive operations. Unsupported
// future operations fail construction rather than being silently remapped.
fn relocate(op:Op,base:usize)->Op{
    match op{
        Op::Halt=>Op::Halt,
        Op::Const{dst,value,next}=>Op::Const{dst,value:if dst==3&&(100..=107).contains(&value){value+90}else{value},next:next+base},
        Op::Read{dst,address,next}=>Op::Read{dst,address,next:next+base},
        Op::Write{address,value,next}=>Op::Write{address,value,next:next+base},
        Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:next+base},
        Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:next+base},
        Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:next+base},
        Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:nonzero+base,zero:zero+base},
        _=>panic!("unexpected structural opcode"),
    }
}
pub(crate) fn graph()->(Vec<Op>,usize,usize,usize){let (c,e,o,n,_,_)=graph_with_external(false);(c,e,o,n)}
pub(crate) fn graph_with_external(external:bool)->(Vec<Op>,usize,usize,usize,usize,usize){graph_with_scope(external,false)}
pub(crate) fn graph_with_scope(external:bool,tier:bool)->(Vec<Op>,usize,usize,usize,usize,usize){
    let (mut c,old_entry,old_admit,_,_)=old::graph_tier(tier);
    let (new,new_entry,new_admit,evaluate,label)=structural::graph_with_external(external);
    let base=c.len();
    c.extend(new.into_iter().map(|op|relocate(op,base)));
    assert!(matches!(&c[0],Op::Halt)&&matches!(&c[base],Op::Halt));
    c[0]=Op::Const{dst:3,value:0,next:base+new_entry};
    let halt=emit(&mut c,Op::Halt);
    let done=if tier{
        let scope=constant(&mut c,200,1,halt);
        let full=constant(&mut c,BOTH_DONE,1,scope);
        equal(&mut c,OLD_DONE,1,full,scope)
    }else{constant(&mut c,BOTH_DONE,1,halt)};
    let ready=constant(&mut c,PAIR_READY,1,done);
    let count=equal(&mut c,NEW_COUNT,1,ready,done);
    let near=equal(&mut c,OLD_NEAR,1,count,done);
    let exact=equal(&mut c,OLD_EXACT,0,near,done);
    // If either census is incomplete, do not commit BOTH_DONE at all.
    let new_done=equal(&mut c,NEW_DONE,1,exact,halt);
    let fallback=if tier{
        let tentative=equal(&mut c,114,1,new_done,halt);
        equal(&mut c,113,1,tentative,halt)
    }else{halt};
    let old_done=equal(&mut c,OLD_DONE,1,new_done,fallback);
    c[base]=Op::Const{dst:3,value:0,next:old_done};
    let init=constant(&mut c,PAIR_READY,0,old_entry);
    let mut entry=constant(&mut c,BOTH_DONE,0,init);
    if tier{entry=constant(&mut c,200,0,entry);}
    (c,entry,old_admit,base+new_admit,base+evaluate,base+label)
}
pub(crate) fn old_recipes()->Vec<Vec<i64>>{
    let table=fixture::table();let mut out=vec![vec![]];let mut level=vec![vec![]];
    for _ in 0..5{
        let mut next=vec![];
        for p in &level{
            let row=p.last().map_or(0,|d|1+*d as usize);
            for d in 0..6_i64{if table[row*8..row*8+6].contains(&d){
                let mut q=p.clone();q.push(d);next.push(q);
            }}
        }
        out.extend(next.iter().cloned());level=next;
    }
    out
}
pub(crate) fn pack(p:&[i64])->i64{p.iter().fold(1,|a,d|8*a+d)}
fn atom(d:usize,[a,x,y]:[i64;3])->i64{
    [a,x,y,a+x,a-x,a+y,a-y,i64::from(a<x),i64::from(x<a)][d]
}
pub(crate) fn predict(g:usize,t:usize,f:usize,v:[i64;3])->i64{
    let (i,j)=[(0,1),(0,2),(1,2)][g];atom(if v[i]==v[j]{t}else{f},v)
}
#[derive(Default)]
struct Run{
    steps:u64,cells:usize,units:usize,
    old_ids:Vec<i64>,new_ids:Vec<i64>,old_fits:Vec<(i64,i64)>,new_fits:Vec<i64>,
    old_done:Option<u64>,new_done:Option<u64>,ready:Option<u64>,both:Option<u64>,
}
fn run(code:&[Op],entry:usize,old_admit:usize,new_admit:usize,records:&[[i64;4]],budget:u64)->Run{
    let mut w=World::with_strict_capacity(208,640,848);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        let value=i64::from(table[row*8..row*8+6].contains(&(d as i64)));
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,value}).unwrap();
    }}
    let mut r=Run::default();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==old_admit{assert!(r.old_done.is_none());r.old_ids.push(w.cell(OLD_ID).unwrap());}
        if ev.pc==new_admit{assert!(r.old_done.is_some()&&r.new_done.is_none());r.new_ids.push(w.cell(NEW_ID).unwrap());}
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((100..=112).contains(key)||(120..125).contains(key)||(190..=199).contains(key));
            match (*key,*value){
                (OLD_LAST,v) if v>=0=>r.old_fits.push((v,w.cell(OLD_BAD).unwrap())),
                (NEW_LAST,v) if v>=0=>r.new_fits.push(v),
                (OLD_DONE,1)=>{assert!(r.old_done.replace(r.steps).is_none());},
                (NEW_DONE,1)=>{assert!(r.old_done.is_some());assert!(r.new_done.replace(r.steps).is_none());},
                (PAIR_READY,1)=>{
                    assert!(r.old_done.is_some()&&r.new_done.is_some());
                    assert_eq!(w.cell(OLD_EXACT),Some(0));assert_eq!(w.cell(OLD_NEAR),Some(1));
                    assert_eq!(w.cell(NEW_COUNT),Some(1));
                    assert!(r.ready.replace(r.steps).is_none());
                },
                (BOTH_DONE,1)=>{
                    assert!(r.old_done.is_some()&&r.new_done.is_some());
                    assert!(r.both.replace(r.steps).is_none());
                },
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    assert_eq!(w.cell(PAIR_READY).unwrap_or(0),i64::from(r.ready.is_some()));
    assert_eq!(w.cell(BOTH_DONE).unwrap_or(0),i64::from(r.both.is_some()));
    if r.old_done.is_some(){
        assert_eq!(w.cell(OLD_NEAR),Some(r.old_fits.len() as i64));
        assert_eq!(w.cell(OLD_EXACT),Some(r.old_fits.iter().filter(|x|x.1==-1).count() as i64));
        assert_eq!(w.cell(OLD_LAST),Some(r.old_fits.last().map_or(-1,|x|x.0)));
        assert_eq!(w.cell(OLD_BAD),Some(r.old_fits.last().map_or(-1,|x|x.1)));
    }
    if r.new_done.is_some(){
        assert_eq!(w.cell(NEW_COUNT),Some(r.new_fits.len() as i64));
        assert_eq!(w.cell(NEW_LAST),Some(*r.new_fits.last().unwrap_or(&-1)));
    }
    if r.both.is_none(){assert_eq!(r.steps,budget);}
    r
}
#[test]
fn u25e_native_dual_family_handoff(){
    let (code,entry,oa,na)=graph();assert!(code.len()<=640);
    let recipes=old_recipes();let old_ids=recipes.iter().map(|p|pack(p)).collect::<Vec<_>>();
    assert_eq!(old_ids.len(),3739);
    let mut family=vec![];
    for g in 0..3{for t in 0..9{for f in 0..9{if t!=f{family.push((g,t,f));}}}}
    let new_ids=family.iter().map(|&(g,t,f)|(g*81+t*9+f) as i64).collect::<Vec<_>>();
    assert_eq!(new_ids.len(),216);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let mut peak=0;let mut cells=0;let mut units=0;let mut cases=0;
    for (name,target) in [("clean_in_grammar",vec![5,0,0,4,4]),("single_bad_probe",vec![5,0,0,4,4]),
        ("clean_multiply",vec![6]),("clean_parity",vec![7]),("clean_product_minus",vec![8]),
        ("clean_conditional",vec![9]),("alternate_structure",vec![])]{
        let records=inputs.iter().enumerate().map(|(i,&v)|{
            let [a,x,y]=v;
            let label=if name=="alternate_structure"{if x==y{a+x}else{a-y}}
                else{fixture::label(&target,v)+i64::from(name=="single_bad_probe"&&i==26)};
            [a,x,y,label]
        }).collect::<Vec<_>>();
        let old_fits=recipes.iter().filter_map(|p|{
            let bad=records.iter().enumerate().filter(|(_,r)|fixture::old(p,[r[0],r[1],r[2]])!=r[3])
                .map(|(i,_)|BEGIN+4*i as i64).collect::<Vec<_>>();
            (bad.len()<=1).then(||(pack(p),*bad.first().unwrap_or(&-1)))
        }).collect::<Vec<_>>();
        let new_fits=family.iter().filter_map(|&(g,t,f)|{
            records.iter().all(|r|predict(g,t,f,[r[0],r[1],r[2]])==r[3]).then_some((g*81+t*9+f) as i64)
        }).collect::<Vec<_>>();
        let r=run(&code,entry,oa,na,&records,BUDGET);
        assert_eq!(r.old_ids,old_ids);assert_eq!(r.new_ids,new_ids);
        assert_eq!(r.old_fits,old_fits);assert_eq!(r.new_fits,new_fits);
        let ready=old_fits.len()==1&&old_fits[0].1!=-1&&new_fits.len()==1;
        assert_eq!(r.ready.is_some(),ready);assert_eq!(ready,name=="clean_conditional");
        let both=r.both.unwrap();assert_eq!(r.steps,both+1);
        assert!(r.old_done.unwrap()<r.new_done.unwrap()&&r.new_done.unwrap()<both);
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U25E CASE name={name} old={} near={} new={} exact_new={} ready={} steps={}",r.old_ids.len(),r.old_fits.len(),r.new_ids.len(),r.new_fits.len(),ready as u8,r.steps);
        if ready{
            assert_eq!(r.old_fits,vec![(1,2100)]);assert_eq!(r.new_fits,vec![90]);
            for (name,budget) in [("old_commit",r.old_done.unwrap()-1),("new_commit",r.new_done.unwrap()-1),("pair_ready",r.ready.unwrap()-1),("both_commit",both-1)]{
                let cut=run(&code,entry,oa,na,&records,budget);
                assert!(cut.both.is_none());assert_eq!(cut.ready.is_some(),name=="both_commit");
                assert_eq!(cut.old_done.is_some(),name!="old_commit");
                assert_eq!(cut.new_done.is_some(),name=="pair_ready"||name=="both_commit");
                assert!(old_ids.starts_with(&cut.old_ids)&&new_ids.starts_with(&cut.new_ids));
                assert!(old_fits.starts_with(&cut.old_fits)&&new_fits.starts_with(&cut.new_fits));
                println!("U25E CUT name={name} budget={budget} ready={} both=0",cut.ready.is_some() as u8);
                cases+=1;
            }
        }
    }
    println!("U25E NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}
