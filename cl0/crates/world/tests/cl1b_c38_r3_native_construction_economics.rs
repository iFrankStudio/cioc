//! C38-R3 native construction economics. No new kernel operations.
//! Recipe flags are paid input data, not a discovered algorithm.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const START: i64 = 51;
const AMOUNT: i64 = 52;
const COUNT: i64 = 50;
const RESULT: i64 = 60;
const DONE: i64 = 61;
const FLAGS: i64 = 70;
const DESC: i64 = 100;
const CREDIT: u64 = 20000;
const CHILD_CREDIT: i64 = 6000;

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
fn write(v: &mut Vec<Op>, addr: i64, value: i64) {
    c(v, 1, addr);
    c(v, 2, value);
    let next = v.len() + 1;
    v.push(Op::Write {
        address: 1,
        value: 2,
        next,
    });
}
fn builder() -> Vec<Op> {
    let mut v = vec![Op::GraphNew { dst: 0, next: 1 }];
    let mut copies = Vec::new();
    for i in 0..19 {
        if (6..10).contains(&i) {
            // Guest reads flag, translates to Add/Sub descriptor tag, writes
            // all five words, then decodes. No initialized descriptor cells.
            c(&mut v, 1, FLAGS + (i - 6) as i64);
            let next = v.len() + 1;
            v.push(Op::Read {
                dst: 2,
                address: 1,
                next,
            });
            c(&mut v, 3, 1);
            let next = v.len() + 1;
            v.push(Op::Add {
                dst: 2,
                lhs: 2,
                rhs: 3,
                next,
            });
            c(&mut v, 1, DESC);
            let next = v.len() + 1;
            v.push(Op::Write {
                address: 1,
                value: 2,
                next,
            });
            let (lhs, rhs) = match i - 6 {
                0 => (0, 1),
                1 => (0, 2),
                2 => (1, 0),
                _ => (2, 0),
            };
            for (j, x) in [0, lhs, rhs, i + 1].into_iter().enumerate() {
                write(&mut v, DESC + 1 + j as i64, x as i64)
            }
            c(&mut v, 1, DESC);
            let next = v.len() + 1;
            v.push(Op::GraphEncode {
                graph: 0,
                address: 1,
                dst: 2,
                next,
            });
        } else {
            let at = v.len();
            c(&mut v, 1, 0);
            copies.push((at, i));
            let next = v.len() + 1;
            v.push(Op::GraphCopyNode {
                graph: 0,
                source: 1,
                dst: 2,
                next,
            });
        }
    }
    for i in 0..5 {
        c(&mut v, 1, DESC + i);
        let next = v.len() + 1;
        v.push(Op::Delete { address: 1, next })
    }
    c(&mut v, 1, CHILD_CREDIT);
    let next = v.len() + 1;
    v.push(Op::GraphLaunch {
        graph: 0,
        credits: 1,
        dst: 2,
        next,
    });
    c(&mut v, 1, DONE);
    let poll = v.len();
    v.push(Op::Read {
        dst: 2,
        address: 1,
        next: poll + 1,
    });
    v.push(Op::Branch {
        test: 2,
        nonzero: poll + 2,
        zero: poll,
    });
    v.push(Op::Halt);
    let template = v.len();
    for (at, i) in copies {
        if let Op::Const { value, .. } = &mut v[at] {
            *value = (template + i) as i64
        } else {
            unreachable!()
        }
    }
    // Inert template nodes have child-local absolute edge fields. Only
    // fixed nodes are copied; arithmetic slots are generated from data.
    v.extend(specialist(0));
    v
}
#[derive(Debug)]
struct Row {
    steps: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    peak: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    encoded: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    copied: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    launched: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    poll: u64,
    result: i64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    initial_code: usize,
}
fn trial(mode: &str, mask: u32, n: i64, seed: i64) -> Row {
    let code = match mode {
        "interpreter" => interpreter(),
        "hoisted" => hoisted(),
        "construct" => builder(),
        _ => unreachable!(),
    };
    let initial_code = code.len();
    let mut w = World::with_strict_capacity(16, 512, 1024).with_reclaim_halted_processes();
    w.load(Process::new(1, code, CREDIT)).unwrap();
    for (key, value) in [
        (COUNT, n),
        (START, seed),
        (AMOUNT, 3),
        (RESULT, 0),
        (DONE, 0),
    ] {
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
    let (mut steps, mut poll) = (0, 0);
    let (mut encoded, mut copied, mut launched) = (0, 0, 0);
    let mut formal = 0;
    while w.step() {
        steps += 1;
        assert!(steps < 15000);
        assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
        peak = peak.max(w.occupied_units());
        let e = w.events().last().unwrap();
        assert!(
            !matches!(&e.kind, EventKind::Trapped(_)),
            "{mode} {mask} {n}: {:?}",
            e.kind
        );
        match &e.kind {
            EventKind::GraphEncoded {
                new_node,
                descriptor,
                ..
            } => {
                let i = *new_node - 6;
                assert_eq!(*new_node, 6 + encoded);
                assert_eq!(descriptor[0], 1 + i64::from((mask >> i) & 1));
                encoded += 1;
            }
            EventKind::GraphNodeCopied { .. } => copied += 1,
            EventKind::GraphLaunched { moved_nodes, .. } => {
                assert_eq!(*moved_nodes, 19);
                launched += 1;
            }
            EventKind::CellWritten { key, value } if *key == DONE => {
                assert_eq!(*value, 1);
                formal += 1;
            }
            EventKind::CellRead { key, .. } if e.process == 1 && *key == DONE => poll += 1,
            _ => {}
        }
    }
    let mut expected = seed;
    for k in (1..=n).rev() {
        for i in 0..4 {
            let (a, b) = match i {
                0 => (expected, 3),
                1 => (expected, k),
                2 => (3, expected),
                _ => (k, expected),
            };
            expected = if mask & (1 << i) != 0 { a - b } else { a + b };
        }
    }
    assert_eq!(w.cell(RESULT), Some(expected));
    assert_eq!(w.cell(DONE), Some(1));
    assert_eq!(formal, 1);
    assert_eq!(w.occupied_units(), 9);
    assert_eq!(w.graph_count(), 0);
    assert!(w.process(1).is_none());
    assert_eq!(w.available_compute_pool(), CREDIT - steps);
    if mode == "construct" {
        assert_eq!((encoded, copied, launched), (4, 15, 1));
        assert!(w.process(2).is_none());
    } else {
        assert_eq!((encoded, copied, launched), (0, 0, 0))
    }
    Row {
        steps,
        peak,
        encoded,
        copied,
        launched,
        poll,
        result: expected,
        initial_code,
    }
}
#[test]
fn c38_r3_native_construction_economics() {
    for n in [1, 16, 128, 512] {
        for mask in 0..16 {
            let a = trial("interpreter", mask, n, 7);
            let b = trial("hoisted", mask, n, 7);
            let c = trial("construct", mask, n, 7);
            assert_eq!(a.result, b.result);
            assert_eq!(a.result, c.result);
            assert_eq!(a.steps, 12 + 19 * n as u64);
            assert_eq!(b.steps, 24 + 7 * n as u64);
            assert!(b.steps < c.steps);
            println!("n={n} mask={mask} interpreter={a:?} hoisted={b:?} construct={c:?}");
        }
    }
}
