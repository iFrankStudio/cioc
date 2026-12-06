//! C38-R4: same-process compact specialization using existing PatchNext.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const START: i64 = 51;
const AMOUNT: i64 = 52;
const COUNT: i64 = 50;
const RESULT: i64 = 60;
const DONE: i64 = 61;
const FLAGS: i64 = 70;
const CREDIT: u64 = 20000;

fn arith(i: usize, sub: bool, next: usize) -> Op {
    let (lhs, rhs) = match i {
        0 => (0, 1),
        1 => (0, 2),
        2 => (1, 0),
        3 => (2, 0),
        _ => unreachable!(),
    };
    if sub {
        Op::Sub {
            dst: 0,
            lhs,
            rhs,
            next,
        }
    } else {
        Op::Add {
            dst: 0,
            lhs,
            rhs,
            next,
        }
    }
}
fn prefix(next: usize) -> Vec<Op> {
    vec![
        Op::Const {
            dst: 3,
            value: COUNT,
            next: 1,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 2,
        },
        Op::Const {
            dst: 3,
            value: START,
            next: 3,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 4,
        },
        Op::Const {
            dst: 3,
            value: AMOUNT,
            next: 5,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next,
        },
    ]
}
fn suffix(base: usize) -> Vec<Op> {
    vec![
        Op::Const {
            dst: 3,
            value: RESULT,
            next: base + 1,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: base + 2,
        },
        Op::Const {
            dst: 3,
            value: DONE,
            next: base + 3,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: base + 4,
        },
        Op::Write {
            address: 3,
            value: 1,
            next: base + 5,
        },
        Op::Halt,
    ]
}
#[allow(dead_code)] // Preserve unused historical protocol helper for audit.
fn specialist(mask: u32) -> Vec<Op> {
    let mut v = prefix(6);
    for i in 0..4 {
        v.push(arith(i, mask & (1 << i) != 0, 7 + i))
    }
    v.extend([
        Op::Const {
            dst: 3,
            value: 1,
            next: 11,
        },
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: 12,
        },
        Op::Branch {
            test: 2,
            nonzero: 6,
            zero: 13,
        },
    ]);
    v.extend(suffix(13));
    v
}
fn interpreter() -> Vec<Op> {
    let mut v = prefix(6);
    for i in 0..4 {
        let b = v.len();
        v.extend([
            Op::Const {
                dst: 3,
                value: FLAGS + i as i64,
                next: b + 1,
            },
            Op::Read {
                dst: 3,
                address: 3,
                next: b + 2,
            },
            Op::Branch {
                test: 3,
                nonzero: b + 4,
                zero: b + 3,
            },
            arith(i, false, b + 5),
            arith(i, true, b + 5),
        ]);
    }
    let b = v.len();
    v.extend([
        Op::Const {
            dst: 3,
            value: 1,
            next: b + 1,
        },
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: b + 2,
        },
        Op::Branch {
            test: 2,
            nonzero: 6,
            zero: b + 3,
        },
    ]);
    v.extend(suffix(b + 3));
    v
}
// Full pre-authored decision tree: paid flag observations once, then one of
// all 16 loop bodies. No target-specific host selection.
fn hoisted() -> Vec<Op> {
    let mut v = prefix(6);
    let leaf = 6 + 15 * 3;
    let tail = leaf + 16 * 7;
    for i in 0..15_usize {
        let depth = (usize::BITS - (i + 1).leading_zeros() - 1) as i64;
        let b = 6 + 3 * i;
        let target = |n: usize| {
            if n < 15 {
                6 + 3 * n
            } else {
                leaf + (n - 15) * 7
            }
        };
        v.extend([
            Op::Const {
                dst: 3,
                value: FLAGS + depth,
                next: b + 1,
            },
            Op::Read {
                dst: 3,
                address: 3,
                next: b + 2,
            },
            Op::Branch {
                test: 3,
                nonzero: target(2 * i + 2),
                zero: target(2 * i + 1),
            },
        ]);
    }
    for j in 0..16_u32 {
        let mask = j.reverse_bits() >> 28;
        let b = v.len();
        for i in 0..4 {
            v.push(arith(i, mask & (1 << i) != 0, b + i + 1))
        }
        v.extend([
            Op::Const {
                dst: 3,
                value: 1,
                next: b + 5,
            },
            Op::Sub {
                dst: 2,
                lhs: 2,
                rhs: 3,
                next: b + 6,
            },
            Op::Branch {
                test: 2,
                nonzero: b,
                zero: tail,
            },
        ]);
    }
    assert_eq!(v.len(), tail);
    v.extend(suffix(tail));
    v
}

fn c(v: &mut Vec<Op>, dst: usize, value: i64) {
    let next = v.len() + 1;
    v.push(Op::Const { dst, value, next })
}
fn in_place() -> Vec<Op> {
    let mut v = Vec::new();
    // Setup is 30 paid instructions. Each flag selects one of two existing
    // arithmetic nodes; update both predecessor variants for sites 1..3.
    let anchor = 36_usize;
    for i in 0..4 {
        c(&mut v, 0, FLAGS + i as i64);
        let next = v.len() + 1;
        v.push(Op::Read {
            dst: 1,
            address: 0,
            next,
        });
        c(&mut v, 2, (anchor + 1 + 2 * i) as i64);
        let next = v.len() + 1;
        v.push(Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 1,
            next,
        });
        let prev = if i == 0 {
            anchor
        } else {
            anchor + 1 + 2 * (i - 1)
        };
        c(&mut v, 0, prev as i64);
        let next = v.len() + 1;
        v.push(Op::PatchNext {
            node: 0,
            target: 2,
            next,
        });
        if i != 0 {
            c(&mut v, 0, (prev + 1) as i64);
            let next = v.len() + 1;
            v.push(Op::PatchNext {
                node: 0,
                target: 2,
                next,
            });
        }
    }
    assert_eq!(v.len(), 30);
    // Prefix identical to R3, relocated by thirty.
    v.extend([
        Op::Const {
            dst: 3,
            value: COUNT,
            next: 31,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 32,
        },
        Op::Const {
            dst: 3,
            value: START,
            next: 33,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 34,
        },
        Op::Const {
            dst: 3,
            value: AMOUNT,
            next: 35,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 36,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 37,
        },
    ]);
    for i in 0..4 {
        let next = if i == 3 { 45 } else { anchor + 1 + 2 * (i + 1) };
        v.push(arith(i, false, next));
        v.push(arith(i, true, next));
    }
    v.extend([
        Op::Const {
            dst: 3,
            value: 1,
            next: 46,
        },
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: 47,
        },
        Op::Branch {
            test: 2,
            nonzero: 36,
            zero: 48,
        },
    ]);
    v.extend(suffix(48));
    assert_eq!(v.len(), 54);
    v
}
fn expected(mask: u32, n: i64, seed: i64) -> i64 {
    let mut acc = seed;
    for k in (1..=n).rev() {
        for i in 0..4 {
            let (a, b) = match i {
                0 => (acc, 3),
                1 => (acc, k),
                2 => (3, acc),
                _ => (k, acc),
            };
            acc = if mask & (1 << i) != 0 { a - b } else { a + b };
        }
    }
    acc
}
#[derive(Debug)]
struct Row {
    steps: u64,
    peak: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    edits: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    attempts: usize,
    result: i64,
}
fn trial(mode: &str, mask: u32, n: i64, cap: usize) -> Option<Row> {
    let code = match mode {
        "interpreter" => interpreter(),
        "hoisted" => hoisted(),
        "in_place" | "off" => in_place(),
        _ => unreachable!(),
    };
    // Account for nine immutable/shared input/output cells before deciding
    // whether code fits. No paid attempt when initial environment cannot load.
    if code.len() + 10 > cap {
        return None;
    }
    let mut w = World::with_strict_capacity(16, 512, cap)
        .with_reclaim_halted_processes()
        .with_native_executable_edit_trace();
    if mode == "off" {
        w = w.with_native_patchnext_disabled();
    }
    w.load(Process::new(1, code, CREDIT)).unwrap();
    for (key, value) in [(COUNT, n), (START, 7), (AMOUNT, 3), (RESULT, 0), (DONE, 0)] {
        w.intervene(Intervention::SetCell { key, value }).unwrap();
    }
    for i in 0..4 {
        w.intervene(Intervention::SetCell {
            key: FLAGS + i,
            value: i64::from((mask >> i) & 1),
        })
        .unwrap();
    }
    let mut peak = w.occupied_units();
    let (mut steps, mut edits, mut attempts, mut formal) = (0, 0, 0, 0);
    loop {
        let patch = w
            .process(1)
            .is_some_and(|p| matches!(p.code.nodes.get(p.pc), Some(Op::PatchNext { .. })));
        if !w.step() {
            break;
        }
        steps += 1;
        assert!(steps < 15000);
        assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
        peak = peak.max(w.occupied_units());
        assert!(peak <= cap);
        let e = w.events().last().unwrap();
        assert!(!matches!(&e.kind, EventKind::Trapped(_)));
        if patch {
            attempts += 1;
        }
        match &e.kind {
            EventKind::ExecutableEdgePatched { before, after, .. } => {
                assert_ne!(before, after);
                edits += 1;
            }
            EventKind::CellWritten { key, value } if *key == DONE => {
                assert_eq!(*value, 1);
                formal += 1;
            }
            _ => {}
        }
    }
    let result = w.cell(RESULT).unwrap();
    assert_eq!(result, expected(if mode == "off" { 0 } else { mask }, n, 7));
    assert_eq!(formal, 1);
    assert_eq!(w.occupied_units(), 9);
    assert!(w.process(1).is_none());
    assert_eq!(w.available_compute_pool(), CREDIT - steps);
    assert_eq!(w.graph_count(), 0);
    if mode == "in_place" || mode == "off" {
        assert_eq!(attempts, 7);
        assert_eq!(steps, 42 + 8 * n as u64);
    } else {
        assert_eq!(attempts, 0);
        assert_eq!(edits, 0);
    }
    if mode == "off" {
        assert_eq!(edits, 0);
    }
    if mode == "in_place" {
        assert_eq!(
            edits,
            usize::from(mask & 1 != 0) + 2 * ((mask >> 1).count_ones() as usize)
        );
    }
    Some(Row {
        steps,
        peak,
        edits,
        attempts,
        result,
    })
}
#[test]
fn c38_r4_native_in_place_specialization() {
    let mut wrong_off = 0;
    for n in [1, 16, 128, 512] {
        for mask in 0..16 {
            let a = trial("interpreter", mask, n, 1024).unwrap();
            let b = trial("hoisted", mask, n, 1024).unwrap();
            let c = trial("in_place", mask, n, 1024).unwrap();
            let d = trial("off", mask, n, 1024).unwrap();
            assert_eq!(a.result, b.result);
            assert_eq!(a.result, c.result);
            assert_eq!(a.steps, 12 + 19 * n as u64);
            assert_eq!(b.steps, 24 + 7 * n as u64);
            assert_eq!((a.peak, b.peak, c.peak, d.peak), (45, 179, 64, 64));
            if d.result != a.result {
                wrong_off += 1;
            }
            println!("n={n} mask={mask} interpreter={a:?} hoisted={b:?} in_place={c:?} off={d:?}");
            let low = trial("in_place", mask, n, 64).unwrap();
            assert_eq!((low.steps, low.result), (c.steps, c.result));
            assert!(trial("hoisted", mask, n, 64).is_none());
            let low_a = trial("interpreter", mask, n, 64).unwrap();
            assert_eq!((low_a.steps, low_a.result), (a.steps, a.result));
        }
    }
    assert!(wrong_off > 0);
    println!("wrong_off={wrong_off}/64");
}
