//! U25f-C: endogenous census-to-probe handoff, one paid native process.
//! Only immutable history and grammar rules are injected by the fixture.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25e_dual_family.rs"]
mod census;
#[allow(dead_code)]
#[path="cl1b_c39_r24nu25fb_probe_selection.rs"]
mod selector;
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
    pub fn label(p:&[i64],v:[i64;3])->i64{target(p,v)}
    pub fn old(p:&[i64],v:[i64;3])->i64{eval(p,v)}
}
const OLD_ID:i64=103;const OLD_NEAR:i64=108;const OLD_EXACT:i64=109;
const OLD_LAST:i64=110;const OLD_BAD:i64=111;const OLD_DONE:i64=112;
const NEW_ID:i64=193;const NEW_COUNT:i64=195;const NEW_LAST:i64=196;
const NEW_DONE:i64=197;const PAIR_READY:i64=198;const BOTH_DONE:i64=199;
const OLD:i64=220;const NEW:i64=221;const A:i64=222;const X:i64=223;const Y:i64=224;
const OPRED:i64=231;const NPRED:i64=232;const VALID:i64=233;const NORM:i64=234;
const COUNT:i64=237;const DONE:i64=238;
const RULE:i64=140;const BEGIN:i64=2000;const END:i64=2108;const OUTPUT:i64=3000;
const BUDGET:u64=5_000_000;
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
fn equal(c:&mut Vec<Op>,key:i64,value:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:no,zero:yes});
    let d=emit(c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let v=emit(c,Op::Const{dst:1,value,next:d});read(c,key,0,v)
}
fn relocate(op:Op,base:usize)->Op{
    match op{
        Op::Halt=>Op::Halt,
        Op::Const{dst,value,next}=>Op::Const{dst,value:if dst==3&&(100..=119).contains(&value){value+120}else{value},next:next+base},
        Op::Read{dst,address,next}=>Op::Read{dst,address,next:next+base},
        Op::Write{address,value,next}=>Op::Write{address,value,next:next+base},
        Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:next+base},
        Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:next+base},
        Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:next+base},
        Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:nonzero+base,zero:zero+base},
        _=>panic!("unexpected selector opcode"),
    }
}
pub(crate) struct Graph{pub(crate) code:Vec<Op>,pub(crate) entry:usize,pub(crate) prediction_entry:usize,pub(crate) prediction_return:usize,oa:usize,na:usize,selector_base:usize,selector_end:usize,shared_core:Option<usize>,tier:bool}
pub(crate) fn graph()->Graph{graph_with_modes(false)}
pub(crate) fn graph_with_modes(modes:bool)->Graph{graph_with_shared(modes,false)}
pub(crate) fn graph_with_shared(modes:bool,shared:bool)->Graph{graph_with_scope(modes,shared,false)}
pub(crate) fn graph_with_scope(modes:bool,shared:bool,tier:bool)->Graph{
    let scope=if tier{200}else{BOTH_DONE};
    let (mut c,ce,oa,na,evaluate,label)=census::graph_with_scope(shared,tier);
    let exits=c.iter().enumerate().filter_map(|(i,op)|(matches!(op,Op::Halt)&&(!shared||i!=evaluate)).then_some(i)).collect::<Vec<_>>();
    assert_eq!(exits.len(),1);
    let base=c.len();
    let (s,se,pe,core)=selector::graph_with_core(modes);let end=base+s.len();
    c.extend(s.into_iter().map(|op|relocate(op,base)));
    let halt=emit(&mut c,Op::Halt);
    let w=write(&mut c,NEW,0,base+se);
    let n=read(&mut c,NEW_LAST,0,w);
    let w=write(&mut c,OLD,0,n);
    let o=read(&mut c,OLD_LAST,0,w);
    let ready=equal(&mut c,PAIR_READY,1,o,halt);
    let both=equal(&mut c,scope,1,ready,halt);
    c[exits[0]]=Op::Const{dst:3,value:0,next:both};
    let init=constant(&mut c,COUNT,0,ce);
    let entry=constant(&mut c,DONE,0,init);
    if shared{
        let original=c[base].clone();let original=emit(&mut c,original);
        let result=read(&mut c,NPRED,0,label);
        let valid=equal(&mut c,VALID,1,result,halt);
        let route=equal(&mut c,scope,1,original,valid);
        c[base]=Op::Const{dst:3,value:0,next:route};
        let mut next=constant(&mut c,VALID,0,base+core);
        for (offset,key) in [(0,A),(1,X),(2,Y)].into_iter().rev(){
            let w=write(&mut c,key,0,next);
            let r=emit(&mut c,Op::Read{dst:0,address:3,next:w});
            let a=emit(&mut c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
            let o=emit(&mut c,Op::Const{dst:2,value:offset,next:a});
            next=read(&mut c,194,3,o);
        }
        for (src,dst) in [(190,228),(191,229),(192,230)].into_iter().rev(){
            let w=write(&mut c,dst,0,next);next=read(&mut c,src,0,w);
        }
        assert!(matches!(&c[evaluate],Op::Halt));c[evaluate]=Op::Const{dst:3,value:0,next};
    }
    Graph{code:c,entry,prediction_entry:base+pe,prediction_return:base,oa,na,selector_base:base,selector_end:end,shared_core:shared.then_some(base+core),tier}
}
fn old_prediction(mut id:i64,v:[i64;3])->i64{
    let mut digits=vec![];
    while id>1{digits.push(id%8);id/=8;}
    assert_eq!(id,1);digits.reverse();fixture::old(&digits,v)
}
fn pair(old:i64,new:i64,v:[i64;3])->(i64,i64){
    (old_prediction(old,v),census::predict((new/81) as usize,((new%81)/9) as usize,(new%9) as usize,v))
}
fn expected(old:i64,new:i64,history:&[[i64;4]])->Vec<[i64;5]>{
    let mut out=vec![];
    for norm in 0..=9{for a in -3_i64..=3{for x in -3_i64..=3{for y in -3_i64..=3{
        if a.abs()+x.abs()+y.abs()!=norm||history.iter().any(|r|r[..3]==[a,x,y]){continue;}
        let (p,q)=pair(old,new,[a,x,y]);
        if p!=q{out.push([a,x,y,p,q]);if out.len()==3{return out;}}
    }}}}
    out
}
#[derive(Default)]
struct Run{
    steps:u64,cells:usize,units:usize,
    old_ids:Vec<i64>,new_ids:Vec<i64>,old_fits:Vec<(i64,i64)>,new_fits:Vec<i64>,
    old_done:Option<u64>,new_done:Option<u64>,ready:Option<u64>,both:Option<u64>,
    short:Option<u64>,tentative:Option<u64>,full_both:Option<u64>,
    old_copy:Option<u64>,new_copy:Option<u64>,first_prediction:Option<u64>,select_done:Option<u64>,
    calls:usize,rows:Vec<[i64;5]>,selector_entered:bool,census_calls:usize,
}
fn run(g:&Graph,records:&[[i64;4]],budget:u64)->Run{
    let mut w=World::with_strict_capacity(224,1200,1424);
    let mut p=Process::new(1,g.code.clone(),budget);p.pc=g.entry;w.load(p).unwrap();
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        let value=i64::from(table[row*8..row*8+6].contains(&(d as i64)));
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,value}).unwrap();
    }}
    assert!(w.cell(OLD).is_none()&&w.cell(NEW).is_none());
    let mut r=Run::default();let mut seen=std::collections::BTreeSet::new();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==g.oa{assert!(r.old_done.is_none());r.old_ids.push(w.cell(OLD_ID).unwrap());}
        if ev.pc==g.na{assert!((r.old_done.is_some()||r.tentative.is_some())&&r.new_done.is_none());r.new_ids.push(w.cell(NEW_ID).unwrap());}
        if g.shared_core.is_some()&&r.both.is_none(){
            assert_ne!(ev.pc,g.prediction_entry,"full decoder entered during census");
            if g.shared_core==Some(ev.pc){
                let p=w.cell(194).unwrap();let v=[A,X,Y].map(|k|w.cell(k).unwrap());
                assert_eq!(v,[w.cell(p).unwrap(),w.cell(p+1).unwrap(),w.cell(p+2).unwrap()]);
                assert_eq!([228,229,230].map(|k|w.cell(k)),[190,191,192].map(|k|w.cell(k)));
                assert_eq!(w.cell(VALID),Some(0));r.census_calls+=1;
            }
        }
        if (g.selector_base..g.selector_end).contains(&ev.pc)&&(g.shared_core.is_none()||r.both.is_some()){
            assert!(r.both.is_some()&&r.ready.is_some()&&r.old_copy.is_some()&&r.new_copy.is_some());
            r.selector_entered=true;
            if let EventKind::CellRead{key,..}=&ev.kind{
                assert!(!((BEGIN..END).contains(key)&&(*key-BEGIN)%4==3));
            }
        }
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((100..=112).contains(key)||(120..125).contains(key)||(190..=199).contains(key)
                ||(220..=238).contains(key)||(g.shared_core.is_some()&&*key==239)||(OUTPUT..OUTPUT+15).contains(key)
                ||(g.tier&&[113,114,200].contains(key)));
            match (*key,*value){
                (OLD_LAST,v) if v>=0=>r.old_fits.push((v,w.cell(OLD_BAD).unwrap())),
                (NEW_LAST,v) if v>=0=>r.new_fits.push(v),
                (OLD_DONE,1)=>{assert!(r.old_done.replace(r.steps).is_none());},
                (113,1) if g.tier=>{assert_eq!(r.old_ids.len(),35);assert!(r.short.replace(r.steps).is_none());},
                (114,1) if g.tier=>{
                    assert!(r.short.is_some()&&r.old_done.is_none());assert_eq!(w.cell(OLD_DONE),Some(0));
                    assert_eq!(w.cell(OLD_NEAR),Some(1));assert_eq!(w.cell(OLD_EXACT),Some(0));
                    assert!(r.tentative.replace(r.steps).is_none());
                },
                (NEW_DONE,1)=>{assert!(r.old_done.is_some()||r.tentative.is_some());assert!(r.new_done.replace(r.steps).is_none());},
                (PAIR_READY,1)=>{
                    assert!((r.old_done.is_some()||r.tentative.is_some())&&r.new_done.is_some());
                    assert_eq!(w.cell(OLD_EXACT),Some(0));assert_eq!(w.cell(OLD_NEAR),Some(1));assert_eq!(w.cell(NEW_COUNT),Some(1));
                    assert!(r.ready.replace(r.steps).is_none());
                },
                (BOTH_DONE,1)=>{
                    assert!(r.old_done.is_some()&&r.new_done.is_some());
                    assert!(r.full_both.replace(r.steps).is_none());
                    if !g.tier{assert!(r.both.replace(r.steps).is_none());}
                },
                (200,1) if g.tier=>{
                    assert!(r.new_done.is_some());assert_ne!(r.old_done.is_some(),r.tentative.is_some());
                    assert_eq!(r.full_both.is_some(),r.old_done.is_some());
                    assert!(r.both.replace(r.steps).is_none());
                },
                (OLD,v)=>{
                    assert!(r.both.is_some()&&r.ready.is_some());assert_eq!(w.cell(OLD_LAST),Some(v));
                    assert_eq!(r.old_fits.len(),1);assert_eq!(r.old_fits[0].0,v);
                    assert!(r.old_copy.replace(r.steps).is_none());
                },
                (NEW,v)=>{
                    assert!(r.old_copy.is_some());assert_eq!(w.cell(NEW_LAST),Some(v));
                    assert_eq!(r.new_fits,vec![v]);assert!(r.new_copy.replace(r.steps).is_none());
                },
                (VALID,1) if g.shared_core.is_some()&&r.both.is_none()=>{
                    let v=[A,X,Y].map(|k|w.cell(k).unwrap());
                    let [g,t,f]=[190,191,192].map(|k|w.cell(k).unwrap() as usize);
                    assert_eq!(w.cell(NPRED),Some(census::predict(g,t,f,v)));
                },
                (VALID,1)=>{
                    assert!(r.selector_entered);
                    if r.first_prediction.is_none(){r.first_prediction=Some(r.steps);}
                    let v=[w.cell(A).unwrap(),w.cell(X).unwrap(),w.cell(Y).unwrap()];
                    assert!(v.iter().all(|x|(-3..=3).contains(x)));
                    assert_eq!(w.cell(NORM),Some(v.iter().map(|x|x.abs()).sum()));
                    assert!(seen.insert(v));assert!(!records.iter().any(|h|h[..3]==v));
                    let (p,q)=pair(w.cell(OLD).unwrap(),w.cell(NEW).unwrap(),v);
                    assert_eq!(w.cell(OPRED),Some(p));assert_eq!(w.cell(NPRED),Some(q));r.calls+=1;
                },
                (COUNT,v) if v>0=>{
                    assert!(r.selector_entered);assert_eq!(v,r.rows.len() as i64+1);
                    let addr=OUTPUT+5*(v-1);
                    let row:[i64;5]=std::array::from_fn(|i|w.cell(addr+i as i64).unwrap());
                    assert_ne!(row[3],row[4]);r.rows.push(row);
                },
                (DONE,1)=>{assert!(r.selector_entered);assert!(r.select_done.replace(r.steps).is_none());},
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    for row in 0..7{for d in 0..6{
        assert_eq!(w.cell(RULE+(row*6+d) as i64),Some(i64::from(table[row*8..row*8+6].contains(&(d as i64)))));
    }}
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(r.select_done.is_some()));
    assert_eq!(w.cell(COUNT).unwrap_or(0),r.rows.len() as i64);
    if g.tier{
        assert_eq!(w.cell(200).unwrap_or(0),i64::from(r.both.is_some()));
        assert_eq!(w.cell(BOTH_DONE).unwrap_or(0),i64::from(r.full_both.is_some()));
        assert_eq!(w.cell(OLD_DONE).unwrap_or(0),i64::from(r.old_done.is_some()));
        if r.tentative.is_some(){assert!(r.old_done.is_none()&&r.full_both.is_none());assert_eq!(r.old_ids.len(),35);}
    }
    if r.old_done.is_some()||r.tentative.is_some(){
        assert_eq!(w.cell(OLD_NEAR),Some(r.old_fits.len() as i64));
        assert_eq!(w.cell(OLD_EXACT),Some(r.old_fits.iter().filter(|x|x.1==-1).count() as i64));
        assert_eq!(w.cell(OLD_LAST),Some(r.old_fits.last().map_or(-1,|x|x.0)));
        assert_eq!(w.cell(OLD_BAD),Some(r.old_fits.last().map_or(-1,|x|x.1)));
    }
    if r.new_done.is_some(){
        assert_eq!(w.cell(NEW_COUNT),Some(r.new_fits.len() as i64));
        assert_eq!(w.cell(NEW_LAST),Some(*r.new_fits.last().unwrap_or(&-1)));
    }
    r
}

#[test]
fn u25fc_endogenous_probe_handoff(){audit_handoff(false)}
#[test]
fn u28e_shared_endogenous_handoff(){audit_handoff(true)}
fn audit_handoff(shared:bool){
    let g=graph_with_shared(shared,shared);assert!(g.code.len()<=1200);
    let recipes=census::old_recipes();
    let old_ids=recipes.iter().map(|p|census::pack(p)).collect::<Vec<_>>();assert_eq!(old_ids.len(),3739);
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
            (bad.len()<=1).then(||(census::pack(p),*bad.first().unwrap_or(&-1)))
        }).collect::<Vec<_>>();
        let new_fits=family.iter().filter_map(|&(g,t,f)|{
            records.iter().all(|r|census::predict(g,t,f,[r[0],r[1],r[2]])==r[3]).then_some((g*81+t*9+f) as i64)
        }).collect::<Vec<_>>();
        let r=run(&g,&records,BUDGET);
        if shared{
            let want_calls=family.iter().map(|&(g,t,f)|records.iter().position(|v|census::predict(g,t,f,[v[0],v[1],v[2]])!=v[3]).map_or(records.len(),|i|i+1)).sum::<usize>();
            assert_eq!(r.census_calls,want_calls);
            let baseline=graph();let a=run(&baseline,&records,BUDGET);
            assert_eq!(a.old_ids,r.old_ids);assert_eq!(a.new_ids,r.new_ids);
            assert_eq!(a.old_fits,r.old_fits);assert_eq!(a.new_fits,r.new_fits);assert_eq!(a.rows,r.rows);
            println!("U28E CASE name={name} core_calls={} baseline_steps={} shared_steps={} baseline_nodes={} shared_nodes={} baseline_cells={} shared_cells={}",r.census_calls,a.steps,r.steps,baseline.code.len(),g.code.len(),a.cells,r.cells);
        }
        assert_eq!(r.old_ids,old_ids);assert_eq!(r.new_ids,new_ids);
        assert_eq!(r.old_fits,old_fits);assert_eq!(r.new_fits,new_fits);
        let eligible=old_fits.len()==1&&old_fits[0].1!=-1&&new_fits.len()==1;
        assert_eq!(r.ready.is_some(),eligible);assert_eq!(r.selector_entered,eligible);
        assert!(r.both.is_some());assert!(r.steps<BUDGET);
        assert_eq!(r.select_done.is_some(),eligible);
        let want=if eligible{expected(old_fits[0].0,new_fits[0],&records)}else{vec![]};
        assert_eq!(r.rows,want);
        if !eligible{assert!(r.old_copy.is_none()&&r.new_copy.is_none());assert_eq!(r.calls,0);}
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U25FC CASE name={name} old={} near={} new={} exact_new={} eligible={} rows={:?} calls={} steps={}",r.old_ids.len(),r.old_fits.len(),r.new_ids.len(),r.new_fits.len(),eligible as u8,r.rows,r.calls,r.steps);
        if eligible{
            assert_eq!(r.steps,r.select_done.unwrap()+1);
            assert_eq!(want.len(),3);
            for (name,budget) in [("both_commit",r.both.unwrap()-1),("handoff",r.old_copy.unwrap()-1),
                ("first_prediction",r.first_prediction.unwrap()-1),("select_commit",r.select_done.unwrap()-1)]{
                let cut=run(&g,&records,budget);
                assert_eq!(cut.steps,budget);assert!(cut.select_done.is_none());
                assert_eq!(cut.both.is_some(),name!="both_commit");
                if name=="both_commit"{assert!(cut.ready.is_some());}
                if name=="both_commit"||name=="handoff"{assert!(!cut.selector_entered&&cut.old_copy.is_none());}
                if name!="select_commit"{assert!(cut.rows.is_empty());assert_eq!(cut.calls,0);}
                assert!(old_ids.starts_with(&cut.old_ids)&&new_ids.starts_with(&cut.new_ids));
                assert!(old_fits.starts_with(&cut.old_fits)&&new_fits.starts_with(&cut.new_fits));
                assert!(want.starts_with(&cut.rows));
                println!("U25FC CUT name={name} budget={budget} rows={} done=0",cut.rows.len());cases+=1;
            }
        }
    }
    println!("U25FC NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",g.code.len());
    if shared{println!("U28E NATIVE cases={cases} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",g.code.len());}
}

#[test]
fn u30b_scoped_endogenous_handoff(){
    let g=graph_with_scope(true,true,true);let base=graph_with_shared(true,true);
    assert!(g.code.len()<=1200);
    let recipes=census::old_recipes();
    let old_ids=recipes.iter().map(|p|census::pack(p)).collect::<Vec<_>>();
    let shallow=recipes.iter().take_while(|p|p.len()<=2).count();assert_eq!(shallow,35);
    let mut family=vec![];
    for g in 0..3{for t in 0..9{for f in 0..9{if t!=f{family.push((g,t,f));}}}}
    let new_ids=family.iter().map(|&(g,t,f)|(g*81+t*9+f) as i64).collect::<Vec<_>>();
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let mut cases=0;let mut peak=0;let mut cells=0;let mut units=0;
    for (name,target) in [("clean_in_grammar",vec![5,0,0,4,4]),("single_bad_probe",vec![5,0,0,4,4]),
        ("clean_multiply",vec![6]),("clean_parity",vec![7]),("clean_product_minus",vec![8]),
        ("clean_conditional",vec![9]),("alternate_structure",vec![])]{
        let records=inputs.iter().enumerate().map(|(i,&v)|{
            let [a,x,y]=v;
            let label=if name=="alternate_structure"{if x==y{a+x}else{a-y}}
                else{fixture::label(&target,v)+i64::from(name=="single_bad_probe"&&i==26)};
            [a,x,y,label]
        }).collect::<Vec<_>>();
        let full_fits=recipes.iter().filter_map(|p|{
            let bad=records.iter().enumerate().filter(|(_,r)|fixture::old(p,[r[0],r[1],r[2]])!=r[3])
                .map(|(i,_)|BEGIN+4*i as i64).collect::<Vec<_>>();
            (bad.len()<=1).then(||(census::pack(p),*bad.first().unwrap_or(&-1)))
        }).collect::<Vec<_>>();
        let short_fits=full_fits.iter().copied().filter(|(id,_)|old_ids[..shallow].contains(id)).collect::<Vec<_>>();
        let early=short_fits.len()==1&&short_fits[0].1!=-1;
        let fits=if early{&short_fits}else{&full_fits};
        let new_fits=family.iter().filter_map(|&(g,t,f)|{
            records.iter().all(|r|census::predict(g,t,f,[r[0],r[1],r[2]])==r[3]).then_some((g*81+t*9+f) as i64)
        }).collect::<Vec<_>>();
        let r=run(&g,&records,BUDGET);let a=run(&base,&records,BUDGET);
        assert!(r.short.is_some()&&r.both.is_some());
        assert_eq!(r.old_done.is_some(),!early);assert_eq!(r.full_both.is_some(),!early);
        assert_eq!(r.tentative.is_some(),early);
        assert_eq!(r.old_ids,if early{&old_ids[..shallow]}else{&old_ids[..]});
        assert_eq!(&r.old_fits,fits);assert_eq!(r.new_ids,new_ids);assert_eq!(r.new_fits,new_fits);
        let eligible=fits.len()==1&&fits[0].1!=-1&&new_fits.len()==1;
        assert_eq!(r.ready.is_some(),eligible);assert_eq!(r.selector_entered,eligible);
        assert_eq!(r.select_done.is_some(),eligible);
        let want=if eligible{expected(fits[0].0,new_fits[0],&records)}else{vec![]};
        assert_eq!(r.rows,want);assert_eq!(r.rows,a.rows);
        let calls=family.iter().map(|&(g,t,f)|records.iter().position(|v|census::predict(g,t,f,[v[0],v[1],v[2]])!=v[3]).map_or(records.len(),|i|i+1)).sum::<usize>();
        assert_eq!(r.census_calls,calls);assert_eq!(r.calls,a.calls);
        if eligible{assert!(early);assert_eq!(r.calls,9);assert_eq!(r.rows.len(),3);}
        else{assert!(r.old_copy.is_none()&&r.new_copy.is_none());}
        peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);cases+=1;
        println!("U30B CASE name={name} shallow={early} old_admitted={} full_done={} rows={:?} baseline_steps={} scoped_steps={} nodes={} cells={} units={}",
            r.old_ids.len(),r.full_both.is_some(),r.rows,a.steps,r.steps,g.code.len(),r.cells,r.units);
        if eligible{
            for (label,budget) in [("scope",r.both.unwrap()-1),("handoff",r.old_copy.unwrap()-1),
                ("first_prediction",r.first_prediction.unwrap()-1),("select_commit",r.select_done.unwrap()-1)]{
                let cut=run(&g,&records,budget);
                assert_eq!(cut.steps,budget);assert!(cut.select_done.is_none());
                assert!(cut.tentative.is_some()&&cut.old_done.is_none()&&cut.full_both.is_none());
                assert_eq!(cut.both.is_some(),label!="scope");
                if label=="scope"||label=="handoff"{assert!(cut.old_copy.is_none()&&!cut.selector_entered);}
                if label!="select_commit"{assert!(cut.rows.is_empty());assert_eq!(cut.calls,0);}
                assert!(want.starts_with(&cut.rows));cases+=1;
                println!("U30B CUT name={label} budget={budget} scope={} full=false rows={}",cut.both.is_some(),cut.rows.len());
            }
        }
    }
    assert_eq!(cases,11);
    println!("U30B NATIVE cases={cases} baseline_nodes={} scoped_nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",base.code.len(),g.code.len());
}
