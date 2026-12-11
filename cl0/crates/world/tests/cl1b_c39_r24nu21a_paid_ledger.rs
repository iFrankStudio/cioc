//! U21a: paid append to a preallocated bounded ledger, isolated component.
//! Fixture values are not the U19 residual list. No production integration.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const CAP: i64 = 96;
const BASE: i64 = 4032;
const COUNT: i64 = 4020;
const OVERFLOW: i64 = 4021;
const INPUT_ID: i64 = 3990;
const INPUT_VERSION: i64 = 3991;

fn emit(c: &mut Vec<Op>, op: Op) -> usize {
    let i = c.len();
    c.push(op);
    i
}

// r0 count; r1 entry address; r2 value/test; r3 scratch.
// Valid-input contract: unique candidate within a scan, valid ID and
// evidence version, preallocated entries and 0 <= count <= CAP.
fn append_code() -> (Vec<Op>, usize) {
    let mut c = vec![Op::Halt];
    let write_count = emit(&mut c, Op::Write { address: 3, value: 0, next: 0 });
    let count_addr = emit(&mut c, Op::Const { dst: 3, value: COUNT, next: write_count });
    let inc_count = emit(&mut c, Op::Add { dst: 0, lhs: 0, rhs: 3, next: count_addr });
    let one_count = emit(&mut c, Op::Const { dst: 3, value: 1, next: inc_count });
    let write_version = emit(&mut c, Op::Write { address: 1, value: 2, next: one_count });
    let read_version = emit(&mut c, Op::Read { dst: 2, address: 3, next: write_version });
    let version_addr = emit(&mut c, Op::Const { dst: 3, value: INPUT_VERSION, next: read_version });
    let inc_addr = emit(&mut c, Op::Add { dst: 1, lhs: 1, rhs: 3, next: version_addr });
    let one_addr = emit(&mut c, Op::Const { dst: 3, value: 1, next: inc_addr });
    let write_id = emit(&mut c, Op::Write { address: 1, value: 2, next: one_addr });
    let read_id = emit(&mut c, Op::Read { dst: 2, address: 3, next: write_id });
    let id_addr = emit(&mut c, Op::Const { dst: 3, value: INPUT_ID, next: read_id });
    let offset = emit(&mut c, Op::Add { dst: 1, lhs: 1, rhs: 3, next: id_addr });
    let base = emit(&mut c, Op::Const { dst: 3, value: BASE, next: offset });
    let append = emit(&mut c, Op::Add { dst: 1, lhs: 0, rhs: 0, next: base });

    let write_overflow = emit(&mut c, Op::Write { address: 3, value: 2, next: 0 });
    let overflow_addr = emit(&mut c, Op::Const { dst: 3, value: OVERFLOW, next: write_overflow });
    let full = emit(&mut c, Op::Const { dst: 2, value: 1, next: overflow_addr });
    let branch = emit(&mut c, Op::Branch { test: 2, nonzero: append, zero: full });
    let cmp = emit(&mut c, Op::LessThan { dst: 2, lhs: 0, rhs: 1, next: branch });
    let capacity = emit(&mut c, Op::Const { dst: 1, value: CAP, next: cmp });
    let read_count = emit(&mut c, Op::Read { dst: 0, address: 3, next: capacity });
    let entry = emit(&mut c, Op::Const { dst: 3, value: COUNT, next: read_count });
    (c, entry)
}

// Construct distinct valid length-three packed recipes for the fixture prefix.
fn fixture_id(i: i64) -> i64 {
    512 + (i / 36) * 64 + ((i / 6) % 6) * 8 + i % 6
}

#[test]
fn u21a_paid_ledger_append() {
    let (code, entry) = append_code();
    assert!(code.len() <= 700 - 241);
    let mut peak_steps = 0_u64;
    for (count, sticky) in [(0, 0), (95, 0), (96, 0), (95, 1), (96, 1)] {
        let mut w = World::with_strict_capacity(1024, 4096, 5120);
        let mut p = Process::new(1, code.clone(), 128);
        p.pc = entry;
        w.load(p).unwrap();
        for (key, value) in [(COUNT, count), (OVERFLOW, sticky), (INPUT_ID, 1), (INPUT_VERSION, 7)] {
            w.intervene(Intervention::SetCell { key, value }).unwrap();
        }
        for i in 0..CAP {
            let (id, ver) = if i < count { (fixture_id(i), 3) } else { (0, 0) };
            w.intervene(Intervention::SetCell { key: BASE + 2*i, value: id }).unwrap();
            w.intervene(Intervention::SetCell { key: BASE + 2*i+1, value: ver }).unwrap();
        }
        let cells = w.used_cells();
        assert_eq!(cells, 196);
        let mut steps = 0_u64;
        loop {
            assert!(steps < 128 && w.step());
            steps += 1;
            assert_eq!(w.total_compute_inventory(), Some(128 - steps));
            assert_eq!(w.used_cells(), cells);
            let ev = w.events().last().unwrap();
            assert!(!matches!(&ev.kind, EventKind::Trapped(_)));
            if matches!(&ev.kind, EventKind::Halted) { break; }
        }
        let appended = count < CAP;
        assert_eq!(w.cell(COUNT), Some(if appended { count + 1 } else { count }));
        assert_eq!(w.cell(OVERFLOW), Some(if appended { sticky } else { 1 }));
        for i in 0..CAP {
            let expected = if i < count { (fixture_id(i), 3) }
                else if appended && i == count { (1, 7) } else { (0, 0) };
            assert_eq!(w.cell(BASE + 2*i), Some(expected.0));
            assert_eq!(w.cell(BASE + 2*i+1), Some(expected.1));
        }
        assert_eq!(w.cell(INPUT_ID), Some(1));
        assert_eq!(w.cell(INPUT_VERSION), Some(7));
        peak_steps = peak_steps.max(steps);
        println!("U21A APPEND count={count} sticky={sticky} appended={appended} paid_steps={steps} cells={cells}");
    }
    println!("U21A LEDGER cases=5 capacity={CAP} nodes={} peak_paid_steps={peak_steps}", code.len());
}
