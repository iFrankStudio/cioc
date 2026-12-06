//! C38-R1: frozen engineering gate for opt-in halt reclamation.
//! Not evidence of native execution until actually run by cargo.
use cl0_world::{EventKind, Op, Process, World};

fn parent() -> Vec<Op> {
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
            value: 2,
            next: 4,
        },
        Op::GraphLaunch {
            graph: 0,
            credits: 1,
            dst: 2,
            next: 0,
        },
        Op::Halt,
    ]
}

#[test]
fn c38_r1_bounded_repeated_launch_and_reclaim() {
    for reclaim in [false, true] {
        let mut w = World::with_strict_capacity(0, 16, 9);
        if reclaim {
            w = w.with_reclaim_halted_processes();
        }
        w.load(Process::new(1, parent(), 70)).unwrap();
        assert_eq!(w.occupied_units(), 7);
        let mut steps = 0_u64;
        let mut launched = 0;
        let mut halted = 0;
        let mut peak = w.occupied_units();
        while w.step() {
            steps += 1;
            assert!(steps <= 60);
            assert_eq!(w.total_compute_inventory(), Some(70 - steps));
            peak = peak.max(w.occupied_units());
            assert!(peak <= 9);
            let e = w.events().last().unwrap();
            match &e.kind {
                EventKind::GraphLaunched {
                    child_process,
                    transferred_credits,
                    moved_nodes,
                    ..
                } => {
                    launched += 1;
                    assert_eq!(*transferred_credits, 2);
                    assert_eq!(*moved_nodes, 1);
                    assert_eq!(*child_process, 1 + launched);
                    assert_eq!(w.occupied_units(), 9);
                }
                EventKind::Halted => {
                    halted += 1;
                    if reclaim {
                        assert!(w.process(e.process).is_none());
                        assert_eq!(w.occupied_units(), 7);
                        assert_eq!(e.credits_after, 0);
                        assert_eq!(w.available_compute_pool(), halted);
                    } else {
                        assert!(w.process(e.process).unwrap().stopped);
                        assert_eq!(e.credits_after, 1);
                        assert_eq!(w.occupied_units(), 9);
                    }
                }
                _ => {}
            }
        }
        assert_eq!(peak, 9);
        assert_eq!(w.graph_count(), 0);
        if reclaim {
            assert_eq!((steps, launched, halted), (60, 10, 10));
            assert_eq!(w.available_compute_pool(), 10);
            assert_eq!(w.process(1).unwrap().credits, 0);
            assert!(!w.process(1).unwrap().stopped);
            for id in 2..=11 {
                assert!(w.process(id).is_none());
            }
            assert!(w.load(Process::new(2, vec![Op::Halt], 1)).is_err());
            assert_eq!(w.total_compute_inventory(), Some(10));
        } else {
            assert_eq!((steps, launched, halted), (7, 1, 1));
            assert!(w.process(1).unwrap().stopped);
            assert!(w.process(2).unwrap().stopped);
            assert_eq!(w.available_compute_pool(), 0);
            assert!(matches!(
                &w.events().last().unwrap().kind,
                EventKind::Trapped(_)
            ));
        }
        println!("reclaim={reclaim} steps={steps} launches={launched} halted={halted} peak={peak}");
    }
}

#[test]
fn c38_r1_references_and_traps_are_not_reaped() {
    let mut w = World::with_strict_capacity(0, 16, 10).with_reclaim_halted_processes();
    w.load(Process::new(
        1,
        vec![Op::GraphNew { dst: 0, next: 1 }, Op::Halt],
        4,
    ))
    .unwrap();
    w.load(Process::new(
        2,
        vec![Op::Const {
            dst: 0,
            value: 0,
            next: 99,
        }],
        3,
    ))
    .unwrap();
    assert_eq!(w.run(10), 3);
    assert!(w.process(1).unwrap().stopped);
    assert!(w.process(2).unwrap().stopped);
    assert_eq!(w.graph_object(1).unwrap().owner, 1);
    assert_eq!(w.occupied_units(), 6);
    assert_eq!(w.available_compute_pool(), 0);
    assert_eq!(w.total_compute_inventory(), Some(4));
}

#[test]
fn c38_r1_reader_grant_and_snapshot_compatibility() {
    let mut w = World::with_strict_capacity(0, 16, 10).with_reclaim_halted_processes();
    w.load(Process::new(
        1,
        vec![
            Op::GraphNew { dst: 0, next: 1 },
            Op::Const {
                dst: 1,
                value: 2,
                next: 2,
            },
            Op::GraphGrantRead {
                graph: 0,
                reader: 1,
                next: 3,
            },
            Op::Halt,
        ],
        4,
    ))
    .unwrap();
    w.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
    assert_eq!(w.run(4), 4);
    assert!(w.process(1).unwrap().stopped);
    assert!(w.graph_object(1).unwrap().readers.contains(&2));
    w.intervene(cl0_world::Intervention::SetCredits {
        process: 2,
        credits: 2,
    })
    .unwrap();
    assert_eq!(w.run(1), 1);
    assert!(w.process(2).unwrap().stopped);
    assert_eq!(w.process(2).unwrap().credits, 1);
    assert_eq!(w.available_compute_pool(), 0);
    let json = serde_json::to_string(&w).unwrap();
    let restored: World = serde_json::from_str(&json).unwrap();
    assert_eq!(w, restored);
    assert!(restored.reclaim_halted_processes_enabled());
    let legacy = World::with_strict_capacity(0, 16, 10);
    let json = serde_json::to_string(&legacy).unwrap();
    assert!(!json.contains("reclaim_halted_processes"));
    let old: World = serde_json::from_str(&json).unwrap();
    assert!(!old.reclaim_halted_processes_enabled());
}
