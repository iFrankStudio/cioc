//! R24N-B: variable evidence length and compact native range-copy loops.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[path="c39_multislot/r24n_continuation.rs"]
mod continuation;
use continuation::*;
const CREDIT:u64=30_000;
fn set(w:&mut World,k:i64,v:i64){w.intervene(Intervention::SetCell{key:k,value:v}).unwrap();}
fn feedback(x:[i64;3])->i64{x[0]-x[1]+x[2]}
fn search_keys()->Vec<i64>{(99..=104).chain(300..=328).chain(399..=404).collect()}
fn saved(k:i64,end:i64)->i64{if k==QUERY_END{end}else{k*3+7}}

#[test]
fn c39_r24nb_variable_evidence_component(){
    let search=search_keys();
    let mut graph_size=None;
    let mut worlds=0;
    for arm in 0..3 {
        for n in [0_i64,1,3,16] {
            for context in 0..3 {
                if n==0&&context==2{continue;}
                let end=QUERIES+4*n;
                let mut code=vec![Op::Halt];
                let finish=emit(&mut code,Op::Halt);
                let success=write_const(&mut code,65,1,finish);
                let restart=write_const(&mut code,65,2,finish);
                let training_bad=write_const(&mut code,65,3,finish);
                let feedback_bad=write_const(&mut code,65,4,finish);
                let entry=append_restore(&mut code,arm,success,restart,training_bad,feedback_bad);
                let mut clear=entry;
                for k in search.iter().copied().chain(QUERIES..QUERIES+64).rev(){
                    clear=write_const(&mut code,k,0,clear);
                }
                let save=append_save(&mut code,clear);
                code[0]=Op::Const{dst:0,value:0,next:save};
                assert_eq!(*graph_size.get_or_insert(code.len()),code.len());
                assert!(code.len()<1590,"component must be smaller than fixed three-query predecessor");
                let mut w=World::with_strict_capacity(512,4096,4608);
                w.load(Process::new(1,code,CREDIT)).unwrap();
                for k in search.iter().copied().chain(TRAIN..TRAIN+96){set(&mut w,k,saved(k,end));}
                // Inactive query cells intentionally contain stale values.
                for q in 0..MAX_QUERIES {
                    let b=QUERIES+4*q;let x=[q+1,q-2,q+4];
                    for (i,v) in x.into_iter().chain([feedback(x)]).enumerate(){set(&mut w,b+i as i64,v);}
                }
                for (k,v) in [(344,71),(345,400_000),(346,123),(699,4),(700,5),(65,0)]{set(&mut w,k,v);}
                let initial=w.total_compute_inventory().unwrap();
                let mut entered=false;let mut steps=0_u64;let mut queries=0_i64;
                let mut saves=std::collections::BTreeSet::new();let mut restores=0;
                while w.process(1).unwrap().pc!=finish {
                    if !entered&&w.process(1).unwrap().pc==entry{
                        entered=true;
                        assert_eq!(w.cell(VALID),Some(1));
                        assert_eq!(saves.len(),SLOT_CELLS as usize);
                        assert!(search.iter().all(|&k|w.cell(k)==Some(0)));
                        if context==1{set(&mut w,TRAIN+95,saved(TRAIN+95,end)+1);}
                    }
                    assert!(steps<CREDIT);
                    assert!(w.step());steps+=1;
                    assert_eq!(w.total_compute_inventory().unwrap(),initial-steps);
                    let ev=w.events().last().unwrap().clone();
                    assert_eq!(ev.process,1);
                    assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
                    if let EventKind::CellWritten{key,value}=ev.kind{
                        if (SLOT..SLOT+SLOT_CELLS).contains(&key){assert!(!entered&&saves.insert(key));}
                        if entered&&search.contains(&key){restores+=1;}
                        if key==64{
                            assert!(entered&&arm==1&&context!=1&&queries<n);
                            assert_eq!(value,QUERIES+4*queries+3);
                            let x=[w.cell(value-3).unwrap(),w.cell(value-2).unwrap(),w.cell(value-1).unwrap()];
                            set(&mut w,value,feedback(x)+i64::from(context==2&&queries==n-1));
                            queries+=1;
                        }
                    }
                }
                let expected=if arm!=1{2}else if context==0{1}else if context==1{3}else{4};
                assert!(entered);assert_eq!(w.cell(65),Some(expected));
                assert_eq!(queries,if arm!=1||context==1{0}else{n});
                assert_eq!(restores,if expected==1{search.len()}else{0});
                for &k in &search{assert_eq!(w.cell(k),Some(if expected==1{saved(k,end)}else{0}));}
                for (k,v) in [(344,71),(345,400_000),(346,123),(699,4),(700,5)]{assert_eq!(w.cell(k),Some(v));}
                assert_eq!(w.cell(VALID),Some(i64::from(expected==1||arm==0)));
                assert_eq!(w.process(1).unwrap().credits,CREDIT-steps);
                println!("R24NB arm={arm} count={n} context={context} result={expected} queries={queries} restored={restores} graph_nodes={} slot_cells={SLOT_CELLS} steps={steps}",graph_size.unwrap());
                worlds+=1;
            }
        }
    }
    assert_eq!(worlds,33);
}

#[test]
fn c39_r24nb_malformed_pointer_cannot_publish_slot(){
    for end in [QUERIES-4,QUERIES+1,QUERIES+68]{
        let mut code=vec![Op::Halt];let finish=emit(&mut code,Op::Halt);
        let save=append_save(&mut code,finish);
        code[0]=Op::Const{dst:0,value:0,next:save};
        let mut w=World::with_strict_capacity(512,4096,4608);
        w.load(Process::new(1,code,CREDIT)).unwrap();
        set(&mut w,VALID,1);set(&mut w,QUERY_END,end);
        let mut steps=0;
        while w.process(1).unwrap().pc!=finish{
            assert!(steps<CREDIT);assert!(w.step());steps+=1;
            assert!(!matches!(&w.events().last().unwrap().kind,EventKind::Trapped(_)));
        }
        assert_eq!(w.cell(VALID),Some(0));
        assert!((SLOT..SLOT+SLOT_CELLS).all(|k|w.cell(k).is_none()));
        assert_eq!(w.process(1).unwrap().credits,CREDIT-steps);
        println!("R24NB INVALID end={end} steps={steps}");
    }
}
