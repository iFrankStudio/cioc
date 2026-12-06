//! C38-R0: native reusable knowledge slot and graph-lifetime preflight.
//! Expected results are frozen hypotheses until cargo test actually executes.
use cl0_world::{EventKind, Intervention, Op, Process, World};
fn producer(mode: &str) -> Vec<Op> {
    let mut g = vec![
        Op::Const {
            dst: 0,
            value: 10,
            next: 1,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 2,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 3,
        },
        Op::Const {
            dst: 3,
            value: 6,
            next: 4,
        },
        Op::TransferCompute {
            recipient: 2,
            amount: 3,
            next: 5,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 6,
        },
        Op::Read {
            dst: 1,
            address: 0,
            next: 7,
        },
        Op::Branch {
            test: 1,
            nonzero: 6,
            zero: 8,
        },
        Op::Const {
            dst: 0,
            value: 11,
            next: 9,
        },
        Op::Read {
            dst: 1,
            address: 0,
            next: 10,
        },
        Op::Const {
            dst: 0,
            value: 15,
            next: 11,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 12,
        },
        Op::Const {
            dst: 0,
            value: 15,
            next: 13,
        },
        Op::Read {
            dst: 1,
            address: 0,
            next: 14,
        },
        Op::Const {
            dst: 0,
            value: 51,
            next: 15,
        },
        Op::Read {
            dst: 2,
            address: 0,
            next: 16,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 17,
        },
        Op::Const {
            dst: 0,
            value: 12,
            next: 18,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 19,
        },
        Op::Const {
            dst: 0,
            value: 10,
            next: 20,
        },
        Op::Const {
            dst: 1,
            value: 2,
            next: 21,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 22,
        },
        Op::Read {
            dst: 1,
            address: 0,
            next: 23,
        },
        Op::Branch {
            test: 1,
            nonzero: 22,
            zero: 24,
        },
        Op::Const {
            dst: 0,
            value: 11,
            next: 25,
        },
        Op::Read {
            dst: 1,
            address: 0,
            next: 26,
        },
        Op::Branch {
            test: 1,
            nonzero: 27,
            zero: 0,
        },
        Op::Const {
            dst: 0,
            value: 12,
            next: 28,
        },
        Op::Read {
            dst: 1,
            address: 0,
            next: 29,
        },
        Op::Const {
            dst: 0,
            value: 13,
            next: 30,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 31,
        },
        Op::Const {
            dst: 0,
            value: 14,
            next: 32,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 33,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 12,
        },
        Op::Const {
            dst: 0,
            value: 14,
            next: 35,
        },
        Op::Const {
            dst: 1,
            value: 0,
            next: 36,
        },
        Op::Write {
            address: 0,
            value: 1,
            next: 12,
        },
    ];
    if mode != "cache" {
        g[33] = Op::Write {
            address: 0,
            value: 1,
            next: 0,
        };
    }
    if mode == "adaptive" || mode == "edit_off" {
        g[11] = Op::Read {
            dst: 2,
            address: 0,
            next: 37,
        };
        g.extend([
            Op::Write {
                address: 0,
                value: 1,
                next: 38,
            },
            Op::Sub {
                dst: 3,
                lhs: 1,
                rhs: 2,
                next: 39,
            },
            Op::Branch {
                test: 3,
                nonzero: 40,
                zero: 41,
            },
            Op::Const {
                dst: 1,
                value: 0,
                next: 42,
            },
            Op::Const {
                dst: 1,
                value: 12,
                next: 42,
            },
            Op::Const {
                dst: 0,
                value: 33,
                next: 43,
            },
            Op::ReadNext {
                dst: 2,
                node: 0,
                next: 44,
            },
            Op::Sub {
                dst: 3,
                lhs: 2,
                rhs: 1,
                next: 45,
            },
            Op::Branch {
                test: 3,
                nonzero: 46,
                zero: 12,
            },
            Op::PatchNext {
                node: 0,
                target: 1,
                next: 12,
            },
        ]);
    }
    g
}
fn buyer(reward: i64) -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: 10,
            next: 1,
        }, // 0
        Op::Read {
            dst: 1,
            address: 0,
            next: 2,
        }, // 1
        Op::Branch {
            test: 1,
            nonzero: 3,
            zero: 1,
        }, // 2
        Op::Const {
            dst: 2,
            value: 1,
            next: 4,
        }, // 3
        Op::Sub {
            dst: 2,
            lhs: 1,
            rhs: 2,
            next: 5,
        }, // 4
        Op::Branch {
            test: 2,
            nonzero: 10,
            zero: 6,
        }, // 5
        Op::Const {
            dst: 0,
            value: 50,
            next: 7,
        }, // 6
        Op::Read {
            dst: 1,
            address: 0,
            next: 8,
        }, // 7
        Op::Const {
            dst: 0,
            value: 11,
            next: 9,
        }, // 8
        Op::Write {
            address: 0,
            value: 1,
            next: 26,
        }, // 9
        Op::Const {
            dst: 0,
            value: 51,
            next: 11,
        }, // 10
        Op::Read {
            dst: 1,
            address: 0,
            next: 12,
        }, // 11
        Op::Const {
            dst: 0,
            value: 50,
            next: 13,
        }, // 12
        Op::Read {
            dst: 2,
            address: 0,
            next: 14,
        }, // 13
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 15,
        }, // 14
        Op::Const {
            dst: 0,
            value: 12,
            next: 16,
        }, // 15
        Op::Read {
            dst: 2,
            address: 0,
            next: 17,
        }, // 16
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 18,
        }, // 17
        Op::Branch {
            test: 1,
            nonzero: 19,
            zero: 22,
        }, // 18
        Op::Const {
            dst: 1,
            value: 0,
            next: 20,
        }, // 19
        Op::Const {
            dst: 0,
            value: 11,
            next: 21,
        }, // 20
        Op::Write {
            address: 0,
            value: 1,
            next: 26,
        }, // 21
        Op::Const {
            dst: 2,
            value: 1,
            next: 23,
        }, // 22
        Op::Const {
            dst: 3,
            value: reward,
            next: 24,
        }, // 23
        Op::TransferCompute {
            recipient: 2,
            amount: 3,
            next: 25,
        }, // 24
        Op::Const {
            dst: 1,
            value: 1,
            next: 20,
        }, // 25
        Op::Const {
            dst: 0,
            value: 10,
            next: 27,
        }, // 26
        Op::Const {
            dst: 1,
            value: 0,
            next: 28,
        }, // 27
        Op::Write {
            address: 0,
            value: 1,
            next: 1,
        }, // 28
    ]
}

fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}

fn slot_program(mode: &str) -> Vec<Op> {
    let mut p = producer("cache");
    match mode {
        "cell" => {}
        "literal" | "literal_off" => {
            p[10] = Op::Const {
                dst: 0,
                value: 13,
                next: 11,
            };
            p[11] = Op::PatchConst {
                node: 0,
                value: 1,
                next: 12,
            };
            p[13] = Op::Const {
                dst: 1,
                value: 0,
                next: 14,
            };
        }
        "register" => {
            p[10] = Op::Const {
                dst: 0,
                value: 0,
                next: 11,
            };
            p[11] = Op::Add {
                dst: 3,
                lhs: 1,
                rhs: 0,
                next: 12,
            };
            p[12] = Op::Const {
                dst: 0,
                value: 0,
                next: 13,
            };
            p[13] = Op::Add {
                dst: 1,
                lhs: 3,
                rhs: 0,
                next: 14,
            };
        }
        _ => panic!("unknown mode"),
    }
    p
}
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    done: usize,
    steps: u64,
    probes: u64,
    sales: u64,
    rejected: usize,
    installs: usize,
    credit: u64,
}
fn trial(mode: &str, offers: &[(i64, i64)]) -> Outcome {
    let mut w = World::with_strict_capacity(8, 64, 76);
    if mode == "literal_off" {
        w = w.with_native_patchconst_suppression(1, 11, 13);
    }
    w.load(Process::new(1, slot_program(mode), 220)).unwrap();
    w.load(Process::new(2, buyer(100), 15000)).unwrap();
    for key in [10, 11, 12, 13, 14, 15, 50, 51] {
        set(&mut w, key, 0);
    }
    set(&mut w, 50, offers[0].0);
    set(&mut w, 51, offers[0].1);
    let (mut done, mut rejected, mut installs) = (0, 0, 0);
    let (mut steps, mut probes, mut sales) = (0, 0, 0);
    while done < offers.len() && w.process(1).unwrap().credits > 0 {
        let pre_p = w.process(1).unwrap().clone();
        let pre_b = w.process(2).unwrap().clone();
        assert!(w.step());
        steps += 1;
        assert!(steps < 30000);
        let p = w.process(1).unwrap();
        let b = w.process(2).unwrap();
        assert!(!p.stopped && !b.stopped);
        assert_eq!(w.total_compute_inventory(), Some(15220 - steps));
        assert_eq!(w.occupied_units(), 76);
        if pre_p.pc == 4 && p.pc == 5 {
            probes += 1;
            assert_eq!(pre_p.credits - p.credits, 7);
            assert_eq!(b.credits - pre_b.credits, 6);
        }
        if pre_b.pc == 24 && b.pc == 25 {
            sales += 1;
            assert_eq!(pre_b.credits - b.credits, 101);
            assert_eq!(p.credits - pre_p.credits, 100);
        }
        if pre_b.pc == 18 && b.pc == 19 {
            rejected += 1;
        }
        if pre_p.pc == 11 && p.pc == 12 {
            installs += 1;
            assert_eq!(pre_p.credits - p.credits, 1);
            let observed = pre_p.registers[1];
            assert_eq!(observed, offers[done].0);
            match mode {
                "literal" => {
                    assert!(matches!(&p.code.nodes[13],Op::Const{value,..} if *value==observed))
                }
                "literal_off" => assert!(matches!(&p.code.nodes[13], Op::Const { value: 0, .. })),
                "register" => assert_eq!(p.registers[3], observed),
                "cell" => assert_eq!(w.cell(15), Some(observed)),
                _ => unreachable!(),
            }
        } else {
            assert_eq!(pre_p.code.nodes, p.code.nodes);
        }
        if pre_p.pc == 30 && p.pc == 31 {
            assert_eq!(w.cell(11), Some(1));
            assert_eq!(w.cell(13), Some(offers[done].0 + offers[done].1));
        }
        if pre_p.pc == 33 && p.pc != 33 {
            assert_eq!(w.cell(14), Some(1));
            done += 1;
            if done < offers.len() {
                set(&mut w, 50, offers[done].0);
                set(&mut w, 51, offers[done].1);
            }
        }
    }
    Outcome {
        done,
        steps,
        probes,
        sales,
        rejected,
        installs,
        credit: w.process(1).unwrap().credits,
    }
}
#[test]
fn c38_r0_reuse_and_rollback() {
    let offers: Vec<_> = (0..24)
        .map(|i| (if (8..16).contains(&i) { 7 } else { 3 }, i as i64 + 1))
        .collect();
    let a = trial("cell", &offers);
    let b = trial("literal", &offers);
    let c = trial("register", &offers);
    let off = trial("literal_off", &offers);
    println!("cell={a:?} literal={b:?} register={c:?} suppressed={off:?}");
    // Independent subset instruction-model predictions, not native observations.
    assert_eq!(a.steps, 2443);
    assert_eq!(a.credit, 1380);
    assert_eq!(off.steps, 391);
    assert_eq!(off.probes, 4);
    assert_eq!(off.rejected, 3);
    assert_eq!(off.installs, 3);
    assert_eq!(a.done, 24);
    assert_eq!(a.sales, 24);
    assert_eq!(a.probes, 3);
    assert_eq!(a.installs, 3);
    assert_eq!(a.rejected, 2);
    assert!(a.credit > 220);
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(off.done, 0);
    assert_eq!(off.sales, 0);
    assert_eq!(off.credit, 0);
}
#[test]
fn c38_r0_unlaunched_graph_reclamation() {
    let mut w = World::with_strict_capacity(0, 16, 8);
    w.load(Process::new(
        1,
        vec![
            Op::GraphNew { dst: 0, next: 1 },
            Op::Const {
                dst: 1,
                value: 4,
                next: 2,
            },
            Op::GraphCopyNode {
                graph: 0,
                source: 1,
                dst: 2,
                next: 3,
            },
            Op::GraphDrop { graph: 0, next: 0 },
            Op::Halt,
        ],
        16,
    ))
    .unwrap();
    for i in 0..4 {
        assert_eq!(w.run(3), 3);
        assert_eq!(w.occupied_units(), 8);
        assert_eq!(w.graph_count(), 1);
        assert_eq!(w.run(1), 1);
        assert_eq!(w.occupied_units(), 6);
        assert_eq!(w.graph_count(), 0);
        assert_eq!(w.total_compute_inventory(), Some(16 - 4 * (i + 1)));
    }
    assert!(!w.step());
}
#[test]
fn c38_r0_launched_halt_retains_storage() {
    let mut w = World::with_strict_capacity(0, 16, 13);
    w.load(Process::new(
        1,
        vec![
            Op::GraphNew { dst: 0, next: 1 },
            Op::Const {
                dst: 1,
                value: 5,
                next: 2,
            },
            Op::GraphCopyNode {
                graph: 0,
                source: 1,
                dst: 2,
                next: 3,
            },
            Op::Const {
                dst: 1,
                value: 1,
                next: 4,
            },
            Op::GraphLaunch {
                graph: 0,
                credits: 1,
                dst: 2,
                next: 0,
            },
            Op::Halt,
        ],
        100,
    ))
    .unwrap();
    let steps = w.run(100);
    assert!(steps < 100);
    assert_eq!(w.graph_count(), 0);
    assert_eq!(w.occupied_units(), 13);
    assert_eq!(w.total_compute_inventory(), Some(100 - steps as u64));
    assert!(w.process(1).unwrap().stopped);
    for id in 2..=4 {
        assert!(w.process(id).unwrap().stopped);
    }
    assert!(w.process(5).is_none());
    assert!(matches!(
        &w.events().last().unwrap().kind,
        EventKind::Trapped(_)
    ));
    println!("halted child storage retained; paid attempts={steps}");
}
