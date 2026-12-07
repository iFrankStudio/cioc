//! R24N-A: isolated paid continuation component, not a full search-resume claim.
//! Initial search cells are fixture data. The actor alone saves, clears,
//! checks evidence, re-queries and restores. No host restoration or credit refill.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const VALID: i64 = 3100;
const SLOT: i64 = 3200;
const TRAIN: i64 = 2000;
const QUERIES: i64 = 2096;
const QUERY_COUNT: i64 = 3;
const RESULT: i64 = 65;
const CREDIT: u64 = 20_000;

fn emit(code: &mut Vec<Op>, op: Op) -> usize {
    let pc = code.len();
    code.push(op);
    pc
}

// Build backwards from a known successor, using only native paid instructions.
fn write_const(code: &mut Vec<Op>, cell: i64, value: i64, next: usize) -> usize {
    let w = emit(code, Op::Write { address: 3, value: 0, next });
    let a = emit(code, Op::Const { dst: 3, value: cell, next: w });
    emit(code, Op::Const { dst: 0, value, next: a })
}

fn copy(code: &mut Vec<Op>, src: i64, dst: i64, next: usize) -> usize {
    let w = emit(code, Op::Write { address: 3, value: 0, next });
    let a = emit(code, Op::Const { dst: 3, value: dst, next: w });
    let r = emit(code, Op::Read { dst: 0, address: 3, next: a });
    emit(code, Op::Const { dst: 3, value: src, next: r })
}

fn compare(code: &mut Vec<Op>, lhs: i64, rhs: i64, yes: usize, no: usize) -> usize {
    let b = emit(code, Op::Branch { test: 2, nonzero: no, zero: yes });
    let sub = emit(code, Op::Sub { dst: 2, lhs: 0, rhs: 1, next: b });
    let r = emit(code, Op::Read { dst: 1, address: 3, next: sub });
    let a = emit(code, Op::Const { dst: 3, value: rhs, next: r });
    let r = emit(code, Op::Read { dst: 0, address: 3, next: a });
    emit(code, Op::Const { dst: 3, value: lhs, next: r })
}

fn search_keys() -> Vec<i64> {
    (99..=104).chain(300..=328).chain(399..=404).collect()
}
fn saved_pairs() -> Vec<(i64,i64)> {
    search_keys().into_iter().chain(TRAIN..TRAIN+96)
        .chain(QUERIES..QUERIES+4*QUERY_COUNT)
        .enumerate().map(|(i,k)|(k,SLOT+i as i64)).collect()
}
fn slot_for(pairs: &[(i64,i64)], key: i64) -> i64 {
    pairs.iter().find(|(k,_)|*k==key).unwrap().1
}

struct Component { code: Vec<Op>, entry: usize, finish: usize }

fn component(arm: u8) -> Component {
    assert!(arm<3);
    let pairs=saved_pairs();
    let mut code=vec![Op::Halt]; // PC0 is patched once during construction.
    let finish=emit(&mut code, Op::Halt);
    let restored=write_const(&mut code,RESULT,1,finish);
    let restart=write_const(&mut code,RESULT,2,finish);
    let training_mismatch=write_const(&mut code,RESULT,3,finish);
    let training_mismatch=write_const(&mut code,VALID,0,training_mismatch);
    let feedback_mismatch=write_const(&mut code,RESULT,4,finish);
    let feedback_mismatch=write_const(&mut code,VALID,0,feedback_mismatch);

    let mut next=restored;
    for k in search_keys().into_iter().rev() {
        next=copy(&mut code,slot_for(&pairs,k),k,next);
    }
    // Reproduce the existing query channel: input cells then key64 with
    // output address. Environment supplies a fresh response before next step.
    // Never copy a cached response into the active output cell.
    for q in (0..QUERY_COUNT).rev() {
        let b=QUERIES+4*q;
        next=compare(&mut code,b+3,slot_for(&pairs,b+3),next,feedback_mismatch);
        next=write_const(&mut code,64,b+3,next);
        for k in (b..b+3).rev() {
            next=copy(&mut code,slot_for(&pairs,k),k,next);
        }
    }
    for k in (TRAIN..TRAIN+96).rev() {
        next=compare(&mut code,k,slot_for(&pairs,k),next,training_mismatch);
    }
    let decide=emit(&mut code,Op::Branch { test:0,nonzero:next,zero:restart });
    // Same graph size in all arms: control ignores slot, ablation invalidates it.
    let read=emit(&mut code,if arm==0 {Op::Const {dst:0,value:0,next:decide}}
        else {Op::Read {dst:0,address:3,next:decide}});
    let addr=emit(&mut code,Op::Const {dst:3,value:VALID,next:read});
    let write=emit(&mut code,Op::Write {address:3,value:0,next:addr});
    let value=emit(&mut code,if arm==2 {Op::Const {dst:0,value:0,next:write}}
        else {Op::Read {dst:0,address:3,next:write}});
    let entry=emit(&mut code,Op::Const {dst:3,value:VALID,next:value});
    // Clear active search state after a valid paid save. Do not clear
    // training inputs; they belong to the environment.
    let mut next=entry;
    for k in search_keys().into_iter().chain(QUERIES..QUERIES+4*QUERY_COUNT).rev() {
        next=write_const(&mut code,k,0,next);
    }
    next=write_const(&mut code,VALID,1,next);
    for &(src,dst) in pairs.iter().rev() {
        next=copy(&mut code,src,dst,next);
    }
    next=write_const(&mut code,VALID,0,next);
    code[0]=Op::Const {dst:0,value:0,next};
    Component {code,entry,finish}
}

fn set(w:&mut World,key:i64,value:i64) {
    w.intervene(Intervention::SetCell{key,value}).unwrap();
}
fn fixture_value(key:i64)->i64 { key*3+7 }
fn feedback(x:[i64;3])->i64 { x[0]-x[1]+x[2] }

#[test]
fn c39_r24n_paid_continuation_component() {
    let pairs=saved_pairs();
    let search=search_keys();
    let mut graph_size=None;
    for arm in 0..3 {
        // 0 identical evidence; 1 changed training; 2 changed queried label.
        for context in 0..3 {
            let Component{code,entry,finish}=component(arm);
            assert_eq!(*graph_size.get_or_insert(code.len()),code.len());
            assert!(code.len()<4096);
            let mut w=World::with_strict_capacity(512,4096,4608);
            w.load(Process::new(1,code,CREDIT)).unwrap();
            for k in search.iter().copied().chain(TRAIN..TRAIN+96) {
                set(&mut w,k,fixture_value(k));
            }
            for q in 0..QUERY_COUNT {
                let b=QUERIES+4*q;
                let x=[q+1,q-2,q+4];
                for (i,v) in x.into_iter().chain([feedback(x)]).enumerate() {
                    set(&mut w,b+i as i64,v);
                }
            }
            for (k,v) in [(344,71),(345,400_000),(346,123),(699,4),(700,5),(RESULT,0)] {
                set(&mut w,k,v);
            }
            let initial=w.total_compute_inventory().unwrap();
            let mut steps=0_u64;
            let mut queries=0_i64;
            let mut entered=false;
            let mut writes=std::collections::BTreeSet::new();
            let mut restored_writes=0_usize;
            while w.process(1).unwrap().pc!=finish {
                if w.process(1).unwrap().pc==entry&&!entered {
                    entered=true;
                    assert_eq!(w.cell(VALID),Some(1));
                    assert_eq!(writes.len(),pairs.len());
                    assert!(search.iter().all(|&k|w.cell(k)==Some(0)));
                    // Environment changes evidence only, not actor state.
                    if context==1 {set(&mut w,TRAIN+95,fixture_value(TRAIN+95)+1);}
                }
                assert!(steps<CREDIT);
                assert!(w.step());steps+=1;
                assert_eq!(w.total_compute_inventory().unwrap(),initial-steps);
                let ev=w.events().last().unwrap().clone();
                assert_eq!(ev.process,1);
                assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
                if let EventKind::CellWritten{key,value}=ev.kind {
                    if (SLOT..SLOT+pairs.len() as i64).contains(&key) {
                        assert!(!entered&&writes.insert(key));
                    }
                    if entered&&search.contains(&key) {restored_writes+=1;}
                    if key==64 {
                        assert!(entered&&arm==1&&context!=1);
                        assert_eq!(value,QUERIES+4*queries+3);
                        let x=[w.cell(value-3).unwrap(),w.cell(value-2).unwrap(),w.cell(value-1).unwrap()];
                        let response=feedback(x)+i64::from(context==2&&queries==1);
                        set(&mut w,value,response);
                        queries+=1;
                    }
                }
            }
            let expected=if arm!=1 {2} else if context==0 {1} else if context==1 {3} else {4};
            assert!(entered);
            assert_eq!(w.cell(RESULT),Some(expected));
            assert_eq!(queries,if arm!=1||context==1 {0} else if context==0 {3} else {2});
            assert_eq!(restored_writes,if expected==1 {search.len()}else{0});
            for &k in &search {assert_eq!(w.cell(k),Some(if expected==1 {fixture_value(k)}else{0}));}
            for (k,v) in [(344,71),(345,400_000),(346,123),(699,4),(700,5)] {assert_eq!(w.cell(k),Some(v));}
            assert_eq!(w.cell(VALID),Some(i64::from(expected==1||arm==0)));
            assert_eq!(w.process(1).unwrap().credits,CREDIT-steps);
            println!("R24NA arm={arm} context={context} result={expected} queries={queries} restored={restored_writes} slot_cells={} graph_nodes={} steps={steps} closing={}",pairs.len(),graph_size.unwrap(),w.process(1).unwrap().credits);
        }
    }
}
