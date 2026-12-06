//! C38-R6: compact static affine composition at matched capacity.
use cl0_world::{EventKind, Intervention, Op, Process, World};

const START: i64 = 51;
const AMOUNT: i64 = 52;
const COUNT: i64 = 50;
const RESULT: i64 = 60;
const DONE: i64 = 61;
const FLAGS: i64 = 70;
const CREDIT: u64 = 100000;
const RECIPE: i64 = 74;
const LAST: i64 = 75;
const OFFSET: i64 = 76;
const SLOPE: i64 = 77;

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

fn persistent(mut v: Vec<Op>) -> Vec<Op> {
    let n = v.len();
    match &mut v[n - 2] {
        Op::Write { next, .. } => *next = 0,
        _ => panic!("receipt"),
    }
    v.pop();
    v
}
fn specialized(cached: bool) -> Vec<Op> {
    let mut v = Vec::new();
    let gate = if cached { 7 } else { 0 };
    let anchor = gate + 36;
    if cached {
        v.extend([
            Op::Const {
                dst: 0,
                value: RECIPE,
                next: 1,
            },
            Op::Read {
                dst: 1,
                address: 0,
                next: 2,
            },
            Op::Const {
                dst: 0,
                value: LAST,
                next: 3,
            },
            Op::Read {
                dst: 2,
                address: 0,
                next: 4,
            },
            Op::Sub {
                dst: 3,
                lhs: 1,
                rhs: 2,
                next: 5,
            },
            Op::Branch {
                test: 3,
                nonzero: 6,
                zero: gate + 30,
            },
            Op::Write {
                address: 0,
                value: 1,
                next: 7,
            },
        ]);
    }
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
    assert_eq!(v.len(), gate + 30);
    c(&mut v, 3, COUNT);
    let next = v.len() + 1;
    v.push(Op::Read {
        dst: 2,
        address: 3,
        next,
    });
    c(&mut v, 3, START);
    let next = v.len() + 1;
    v.push(Op::Read {
        dst: 0,
        address: 3,
        next,
    });
    c(&mut v, 3, AMOUNT);
    let next = v.len() + 1;
    v.push(Op::Read {
        dst: 1,
        address: 3,
        next,
    });
    c(&mut v, 3, 0);
    for i in 0..4 {
        let next = if i == 3 {
            anchor + 9
        } else {
            anchor + 1 + 2 * (i + 1)
        };
        v.push(arith(i, false, next));
        v.push(arith(i, true, next));
    }
    c(&mut v, 3, 1);
    let next = v.len() + 1;
    v.push(Op::Sub {
        dst: 2,
        lhs: 2,
        rhs: 3,
        next,
    });
    let b = v.len();
    v.push(Op::Branch {
        test: 2,
        nonzero: anchor,
        zero: b + 1,
    });
    let b = v.len();
    v.extend(suffix(b));
    persistent(v)
}
fn read(v: &mut Vec<Op>, dst: usize, key: i64) {
    c(v, 3, key);
    let next = v.len() + 1;
    v.push(Op::Read {
        dst,
        address: 3,
        next,
    });
}
fn write(v: &mut Vec<Op>, reg: usize, key: i64) {
    c(v, 3, key);
    let next = v.len() + 1;
    v.push(Op::Write {
        address: 3,
        value: reg,
        next,
    });
}
fn evaluate(v: &mut Vec<Op>) {
    // Evaluate supplied four-op expression once, with current r0/r1/r2.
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
}
fn affine() -> Vec<Op> {
    let mut v = Vec::new();
    // For this authored expression family f(a,m,k)=s*a+A*m+B*k,
    // s in {-1,+1}. Three paid evaluations recover d=A*m+B*n, B, s.
    c(&mut v, 0, 0);
    read(&mut v, 1, AMOUNT);
    read(&mut v, 2, COUNT);
    evaluate(&mut v);
    write(&mut v, 0, OFFSET);
    c(&mut v, 0, 0);
    c(&mut v, 1, 0);
    c(&mut v, 2, 1);
    evaluate(&mut v);
    write(&mut v, 0, SLOPE);
    c(&mut v, 0, 1);
    c(&mut v, 1, 0);
    c(&mut v, 2, 0);
    evaluate(&mut v);
    c(&mut v, 3, 1);
    let next = v.len() + 1;
    v.push(Op::Add {
        dst: 3,
        lhs: 0,
        rhs: 3,
        next,
    });
    let branch = v.len();
    v.push(Op::Branch {
        test: 3,
        nonzero: 0,
        zero: 0,
    });
    let mut starts = Vec::new();
    let mut exits = Vec::new();
    for neg in [false, true] {
        starts.push(v.len());
        read(&mut v, 0, START);
        read(&mut v, 1, OFFSET);
        read(&mut v, 2, COUNT);
        let b = v.len();
        v.push(if neg {
            Op::Sub {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: b + 1,
            }
        } else {
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: b + 1,
            }
        });
        read(&mut v, 3, SLOPE);
        let next = v.len() + 1;
        v.push(Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next,
        });
        c(&mut v, 3, 1);
        let next = v.len() + 1;
        v.push(Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next,
        });
        exits.push(v.len());
        v.push(Op::Branch {
            test: 2,
            nonzero: b,
            zero: 0,
        });
    }
    v[branch] = Op::Branch {
        test: 3,
        nonzero: starts[0],
        zero: starts[1],
    };
    let tail = v.len();
    for e in exits {
        if let Op::Branch { zero, .. } = &mut v[e] {
            *zero = tail;
        }
    }
    v.extend(suffix(tail));
    persistent(v)
}

fn compact_affine() -> Vec<Op> {
    let mut v = Vec::new();
    // f(a,m,k)=s*a+A*m+B*k, s=(-1)^(flag2+flag3).
    // The last operation contributes +k; hence B=1+s*(1-2*flag1).
    // Evaluate d=f(0,m,n) once, retaining it in r0. No OFFSET cell.
    c(&mut v, 0, 0);
    read(&mut v, 1, AMOUNT);
    read(&mut v, 2, COUNT);
    evaluate(&mut v);
    read(&mut v, 1, FLAGS + 2);
    read(&mut v, 2, FLAGS + 3);
    let next = v.len() + 1;
    v.push(Op::Sub {
        dst: 2,
        lhs: 1,
        rhs: 2,
        next,
    });
    // r2==0 iff s=+1. r1=2*flag1. B is r1 if s=-1, else 2-r1.
    read(&mut v, 1, FLAGS + 1);
    let next = v.len() + 1;
    v.push(Op::Add {
        dst: 1,
        lhs: 1,
        rhs: 1,
        next,
    });
    c(&mut v, 3, 2);
    let b = v.len();
    v.push(Op::Branch {
        test: 2,
        nonzero: b + 2,
        zero: b + 1,
    });
    let next = v.len() + 1;
    v.push(Op::Sub {
        dst: 1,
        lhs: 3,
        rhs: 1,
        next,
    });
    write(&mut v, 1, SLOPE);
    // r0=d, r2=sign selector. Move d into r1 and load actual seed.
    c(&mut v, 3, 0);
    let next = v.len() + 1;
    v.push(Op::Add {
        dst: 1,
        lhs: 0,
        rhs: 3,
        next,
    });
    read(&mut v, 0, START);
    let branch = v.len();
    v.push(Op::Branch {
        test: 2,
        nonzero: 0,
        zero: 0,
    });
    let mut starts = Vec::new();
    let mut exits = Vec::new();
    for neg in [false, true] {
        starts.push(v.len());
        read(&mut v, 2, COUNT);
        let b = v.len();
        v.push(if neg {
            Op::Sub {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: b + 1,
            }
        } else {
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: b + 1,
            }
        });
        read(&mut v, 3, SLOPE);
        let next = v.len() + 1;
        v.push(Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next,
        });
        c(&mut v, 3, 1);
        let next = v.len() + 1;
        v.push(Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next,
        });
        exits.push(v.len());
        v.push(Op::Branch {
            test: 2,
            nonzero: b,
            zero: 0,
        });
    }
    v[branch] = Op::Branch {
        test: 2,
        nonzero: starts[1],
        zero: starts[0],
    };
    let tail = v.len();
    for e in exits {
        if let Op::Branch { zero, .. } = &mut v[e] {
            *zero = tail;
        }
    }
    v.extend(suffix(tail));
    persistent(v)
}

fn expected(mask: u32, n: i64, seed: i64, amount: i64) -> i64 {
    let mut acc = seed;
    for k in (1..=n).rev() {
        for i in 0..4 {
            let (a, b) = match i {
                0 => (acc, amount),
                1 => (acc, k),
                2 => (amount, acc),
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
    attempts: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    edits: usize,
    correct: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    changed: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    credit: u64,
}
fn trial(mode: &str, masks: &[u32], n: i64, cap: usize) -> Option<Row> {
    let code = match mode {
        "interpreter" => persistent(interpreter()),
        "hoisted" => persistent(hoisted()),
        "always" => specialized(false),
        "cached" | "off" => specialized(true),
        "affine" => affine(),
        "compact" => compact_affine(),
        _ => unreachable!(),
    };
    let extras = if ["cached", "off", "compact"].contains(&mode) {
        1
    } else if mode == "affine" {
        2
    } else {
        0
    };
    if code.len() + 11 + extras > cap {
        return None;
    }
    let mut w = World::with_strict_capacity(16, 512, cap).with_native_executable_edit_trace();
    if mode == "off" {
        w = w.with_native_patchnext_disabled();
    }
    let original = code.clone();
    w.load(Process::new(1, code, CREDIT)).unwrap();
    if mode == "cached" || mode == "off" {
        w.intervene(Intervention::SetCell {
            key: LAST,
            value: -1,
        })
        .unwrap();
    }
    if mode == "compact" {
        w.intervene(Intervention::SetCell {
            key: SLOPE,
            value: 0,
        })
        .unwrap();
    }
    if extras == 2 {
        for key in [OFFSET, SLOPE] {
            w.intervene(Intervention::SetCell { key, value: 0 })
                .unwrap();
        }
    }
    let mut steps = 0_u64;
    let (mut peak, mut attempts, mut edits, mut correct, mut changed) = (0, 0, 0, 0, 0);
    for (epoch, &mask) in masks.iter().enumerate() {
        if epoch == 0 || mask != masks[epoch - 1] {
            changed += 1
        }
        let seed = 7 + epoch as i64;
        let amount = 3 + (epoch % 5) as i64;
        for (key, value) in [
            (COUNT, n),
            (START, seed),
            (AMOUNT, amount),
            (RESULT, 0),
            (DONE, 0),
            (RECIPE, i64::from(mask)),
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
        peak = peak.max(w.occupied_units());
        let before = steps;
        loop {
            let patch = matches!(
                w.process(1)
                    .unwrap()
                    .code
                    .nodes
                    .get(w.process(1).unwrap().pc),
                Some(Op::PatchNext { .. })
            );
            assert!(w.step());
            steps += 1;
            assert!(steps < CREDIT);
            assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
            assert_eq!(w.available_compute_pool(), 0);
            let e = w.events().last().unwrap();
            assert!(!matches!(&e.kind, EventKind::Trapped(_)));
            if patch {
                attempts += 1;
            }
            if matches!(&e.kind, EventKind::ExecutableEdgePatched { .. }) {
                edits += 1;
            }
            if matches!(&e.kind,EventKind::CellWritten{key,value} if *key==DONE&&*value==1) {
                break;
            }
        }
        let p = w.process(1).unwrap();
        assert!(!p.stopped);
        assert_eq!(p.pc, 0);
        assert_eq!(w.occupied_units(), peak);
        assert!(peak <= cap);
        let actual = w.cell(RESULT).unwrap();
        let target = expected(mask, n, seed, amount);
        if actual == target {
            correct += 1;
        }
        if mode == "off" {
            assert_eq!(actual, expected(0, n, seed, amount));
        } else {
            assert_eq!(actual, target);
        }
        if ["interpreter", "hoisted", "affine", "compact", "off"].contains(&mode) {
            assert_eq!(p.code.nodes, original);
        }
        let cost = steps - before;
        match mode {
            "interpreter" => assert_eq!(cost, 11 + 19 * n as u64),
            "hoisted" => assert_eq!(cost, 23 + 7 * n as u64),
            "always" => assert_eq!(cost, 41 + 8 * n as u64),
            "cached" | "off" => assert_eq!(
                cost,
                if epoch == 0 || mask != masks[epoch - 1] {
                    48 + 8 * n as u64
                } else {
                    17 + 8 * n as u64
                }
            ),
            "compact" => assert_eq!(
                cost,
                if ((mask >> 2) ^ (mask >> 3)) & 1 == 0 {
                    46 + 7 * n as u64
                } else {
                    45 + 7 * n as u64
                }
            ),
            _ => {}
        }
    }
    if mode == "always" {
        assert_eq!(attempts, 7 * masks.len());
    }
    if mode == "cached" || mode == "off" {
        assert_eq!(attempts, 7 * changed);
    }
    if ["interpreter", "hoisted", "affine", "compact", "off"].contains(&mode) {
        assert_eq!(edits, 0);
    }
    assert_eq!(w.graph_count(), 0);
    assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
    Some(Row {
        steps,
        peak,
        attempts,
        edits,
        correct,
        changed,
        credit: CREDIT - steps,
    })
}
#[test]
fn c38_r6_compact_affine() {
    let schedules = [
        ("stable", vec![11; 16]),
        ("blocks", (0..16).map(|i| [0, 15, 6, 0][i / 4]).collect()),
        (
            "alternate",
            (0..16).map(|i| if i % 2 == 0 { 3 } else { 12 }).collect(),
        ),
        ("all", (0..16).collect()),
        (
            "return",
            (0..16)
                .map(|i| if !(6..10).contains(&i) { 5 } else { 10 })
                .collect(),
        ),
    ];
    for n in [1, 16, 128] {
        for (name, masks) in &schedules {
            for mode in [
                "interpreter",
                "hoisted",
                "always",
                "cached",
                "off",
                "affine",
                "compact",
            ] {
                let row = trial(mode, masks, n, 256).unwrap();
                if mode != "off" {
                    assert_eq!(row.correct, 16);
                }
                println!("n={n} schedule={name} mode={mode} {row:?}");
                if mode == "compact" {
                    assert_eq!(row.peak, 78);
                }
                let tight = trial(mode, masks, n, 80);
                if let Some(t) = tight {
                    assert_eq!(
                        (t.steps, t.correct, t.peak),
                        (row.steps, row.correct, row.peak)
                    );
                } else {
                    assert!(row.peak > 80);
                }
                if mode == "compact" {
                    assert!(row.peak <= 80);
                    assert!(row.peak > 64);
                }
            }
        }
    }
}
