//! U21b: native fresh ledger allocation, not a production lifecycle.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const READY: i64 = 4022;
const COUNT: i64 = 4020;
const OVERFLOW: i64 = 4021;
const BASE: i64 = 4032;
const WORDS: i64 = 192;

fn emit(c: &mut Vec<Op>, op: Op) -> usize {
    let i = c.len();
    c.push(op);
    i
}

fn write_const(c: &mut Vec<Op>, key: i64, value: i64, next: usize) -> usize {
    let w = emit(c, Op::Write { address: 3, value: 0, next });
    let a = emit(c, Op::Const { dst: 3, value: key, next: w });
    emit(c, Op::Const { dst: 0, value, next: a })
}

fn initialize() -> (Vec<Op>, usize) {
    let mut c = vec![Op::Halt];
    let commit = write_const(&mut c, READY, 1, 0);
    let head = emit(&mut c, Op::Halt);
    let branch = emit(&mut c, Op::Branch { test: 2, nonzero: head, zero: commit });
    let cmp = emit(&mut c, Op::LessThan { dst: 2, lhs: 1, rhs: 3, next: branch });
    let end = emit(&mut c, Op::Const { dst: 3, value: BASE + WORDS, next: cmp });
    let inc = emit(&mut c, Op::Add { dst: 1, lhs: 1, rhs: 3, next: end });
    let one = emit(&mut c, Op::Const { dst: 3, value: 1, next: inc });
    c[head] = Op::Write { address: 1, value: 0, next: one };
    let ptr = emit(&mut c, Op::Const { dst: 1, value: BASE, next: head });
    let zero = emit(&mut c, Op::Const { dst: 0, value: 0, next: ptr });
    let overflow = write_const(&mut c, OVERFLOW, 0, zero);
    let count = write_const(&mut c, COUNT, 0, overflow);
    let entry = write_const(&mut c, READY, 0, count);
    (c, entry)
}

// Synthetic occupancy: no production seller behavior, no free actor headroom oracle.
fn case(name: &str, baseline: usize, seller_nodes: usize, buyer_nodes: usize,
        budget: u64, expect_ready: bool, expect_trap: bool) -> u64 {
    let (mut code, entry) = initialize();
    let incremental = code.len();
    assert!(seller_nodes >= incremental);
    code.resize(seller_nodes, Op::Halt);
    let mut w = World::with_strict_capacity(1024, 4096, 5120);
    let mut p = Process::new(1, code, budget);
    p.pc = entry;
    w.load(p).unwrap();
    w.load(Process::new(2, vec![Op::Halt; buyer_nodes], 0)).unwrap();
    for i in 0..baseline {
        w.intervene(Intervention::SetCell { key: 10000+i as i64, value: i as i64+1 }).unwrap();
    }
    assert_eq!(w.used_cells(), baseline);
    assert!(w.cell(READY).is_none());
    let mut steps = 0_u64;
    let mut trapped = false;
    let mut halted = false;
    while w.step() {
        steps += 1;
        assert!(steps <= budget && steps < 2000);
        assert_eq!(w.total_compute_inventory(), Some(budget - steps));
        assert!(w.used_cells() <= 1024);
        assert!(w.used_cells() + seller_nodes + buyer_nodes + 2 <= 5120);
        let ev = w.events().last().unwrap();
        assert_eq!(ev.process, 1);
        if matches!(&ev.kind, EventKind::Trapped(_)) { trapped = true; break; }
        if matches!(&ev.kind, EventKind::Halted) { halted = true; break; }
    }
    assert_eq!(trapped, expect_trap);
    assert_eq!(w.cell(READY) == Some(1), expect_ready);
    if expect_ready {
        assert!(halted);
        assert_eq!(w.used_cells(), baseline + WORDS as usize + 3);
        assert_eq!(w.cell(COUNT), Some(0));
        assert_eq!(w.cell(OVERFLOW), Some(0));
        for i in 0..WORDS { assert_eq!(w.cell(BASE+i), Some(0)); }
    } else if !expect_trap {
        assert!(!halted);
        assert_eq!(steps, budget);
    }
    for i in 0..baseline {
        assert_eq!(w.cell(10000+i as i64), Some(i as i64+1));
    }
    let cells = w.used_cells();
    println!("U21B INIT case={name} ready={expect_ready} trapped={trapped} steps={steps} new_cells={} total_cells={cells} shared_units={} init_nodes={incremental}", cells-baseline, cells+seller_nodes+buyer_nodes+2);
    steps
}

#[test]
fn u21b_paid_fresh_allocation() {
    let n = initialize().0.len();
    let nodes = 3165+n;
    let done = case("nominal", 725, nodes, 189, 2000, true, false);
    case("zero_credit", 725, nodes, 189, 0, false, false);
    case("mid_allocation", 725, nodes, 189, 100, false, false);
    // Last two instructions on success are READY write and Halt.
    case("before_ready", 725, nodes, 189, done-2, false, false);
    case("data_cap", 900, nodes, 189, 2000, false, true);
    case("shared_cap", 725, 3800, 400, 2000, false, true);
}
