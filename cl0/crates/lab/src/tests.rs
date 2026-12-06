use super::*;
use cl0_world::{Op, Process};

fn fixture() -> World {
    let mut world = World::new(1, 8);
    world
        .load(Process::new(
            1,
            vec![
                Op::Const {
                    dst: 0,
                    value: 5,
                    next: 1,
                },
                Op::Const {
                    dst: 1,
                    value: 91,
                    next: 2,
                },
                Op::Write {
                    address: 0,
                    value: 1,
                    next: 3,
                },
                Op::Halt,
            ],
            10,
        ))
        .unwrap();
    world
}

#[test]
fn exact_epoch_replay_preserves_external_graph_drop_and_put() {
    let mut world = World::with_strict_capacity(0, 8, 12);
    world
        .load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::GraphCopyNode {
                    graph: 0,
                    source: 0,
                    dst: 1,
                    next: 2,
                },
                Op::Halt,
            ],
            4,
        ))
        .unwrap();
    assert_eq!(world.run(2), 2);
    let saved = world.graph_object(1).unwrap().clone();
    let mut lab = Laboratory::in_memory().unwrap();
    let outcomes = lab
        .run_epochs(
            &world,
            &[
                EpochCondition {
                    label: "untreated".into(),
                    actions: vec![],
                },
                EpochCondition {
                    label: "external-graph-positive-control".into(),
                    actions: vec![
                        EpochAction {
                            epoch: 0,
                            action: Intervention::DropGraph { graph: 1 },
                        },
                        EpochAction {
                            epoch: 1,
                            action: Intervention::PutGraph {
                                graph: 1,
                                object: saved.clone(),
                            },
                        },
                    ],
                },
            ],
            3,
            1,
            "study19-calibration",
        )
        .unwrap();
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[1].world.graph_object(1), Some(&saved));
    assert_eq!(outcomes[0].initial_sha256, outcomes[1].initial_sha256);
    for outcome in outcomes {
        assert!(lab.verify_epoch_replay(outcome.id).unwrap());
    }
}

#[test]
fn external_epochs_arrive_even_after_world_becomes_inert() {
    let mut laboratory = Laboratory::in_memory().unwrap();
    let conditions = [
        EpochCondition {
            label: "untreated".into(),
            actions: vec![],
        },
        EpochCondition {
            label: "pulsed".into(),
            actions: vec![
                EpochAction {
                    epoch: 0,
                    action: Intervention::SetComputePool { credits: 3 },
                },
                EpochAction {
                    epoch: 2,
                    action: Intervention::SetComputePool { credits: 7 },
                },
            ],
        },
    ];
    let mut initial = fixture();
    initial
        .intervene(Intervention::SetCredits {
            process: 1,
            credits: 0,
        })
        .unwrap();
    let results = laboratory
        .run_epochs(&initial, &conditions, 4, 3, "epoch-test")
        .unwrap();
    assert_eq!(results[0].attempts_by_epoch, vec![0, 0, 0, 0]);
    assert_eq!(results[1].attempts_by_epoch, vec![0, 0, 0, 0]);
    assert_eq!(results[1].world.available_compute_pool(), 7);
    assert_eq!(
        results[1]
            .world
            .events()
            .iter()
            .filter(|event| {
                event.origin == cl0_world::Origin::External
                    && matches!(&event.kind, cl0_world::EventKind::Intervened(text)
                if text.contains("SetComputePool"))
            })
            .count(),
        2
    );
    for result in results {
        assert!(laboratory.verify_epoch_replay(result.id).unwrap());
    }
}

#[test]
fn epoch_plans_reject_unsorted_and_out_of_range_before_persisting() {
    let mut lab = Laboratory::in_memory().unwrap();
    let bad = [EpochCondition {
        label: "bad".into(),
        actions: vec![
            EpochAction {
                epoch: 2,
                action: Intervention::Disable { process: 1 },
            },
            EpochAction {
                epoch: 1,
                action: Intervention::Disable { process: 1 },
            },
        ],
    }];
    assert!(lab
        .run_epochs(&fixture(), &bad, 4, 2, "epoch-test")
        .is_err());
    let bad = [EpochCondition {
        label: "late".into(),
        actions: vec![EpochAction {
            epoch: 4,
            action: Intervention::Disable { process: 1 },
        }],
    }];
    assert!(lab
        .run_epochs(&fixture(), &bad, 4, 2, "epoch-test")
        .is_err());
    let existing: i64 = lab
        .conn
        .query_row("SELECT COUNT(*) FROM epoch_runs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(existing, 0);
}

#[test]
fn epoch_snapshot_and_final_state_tampering_is_detected() {
    let lab = Laboratory::in_memory().unwrap();
    let mut lab = lab;
    let results = lab
        .run_epochs(
            &fixture(),
            &[EpochCondition {
                label: "control".into(),
                actions: vec![],
            }],
            3,
            2,
            "epoch-test",
        )
        .unwrap();
    let id = results[0].id;
    assert!(lab.verify_epoch_replay(id).unwrap());
    lab.conn
        .execute(
            "UPDATE epoch_snapshots SET state_json='{}' WHERE run_id=?1 AND epoch=1",
            [id],
        )
        .unwrap();
    assert!(!lab.verify_epoch_replay(id).unwrap());
}

#[test]
fn matched_runs_share_initial_snapshot_and_have_causal_difference() {
    let mut lab = Laboratory::in_memory().unwrap();
    let outcomes = lab
        .run_matched(
            &fixture(),
            &[
                Condition {
                    label: "control".into(),
                    interventions: vec![],
                },
                Condition {
                    label: "disable".into(),
                    interventions: vec![Intervention::Disable { process: 1 }],
                },
            ],
            20,
            "test-revision",
        )
        .unwrap();
    assert_eq!(outcomes[0].initial_sha256, outcomes[1].initial_sha256);
    assert_eq!(outcomes[0].world.cell(5), Some(91));
    assert_eq!(outcomes[1].world.cell(5), None);
    assert_ne!(outcomes[0].final_sha256, outcomes[1].final_sha256);
    assert_eq!(lab.count().unwrap(), 2);
    for outcome in &outcomes {
        assert!(lab.verify_replay(outcome.id).unwrap());
    }
}

#[test]
fn rejected_intervention_replays_without_hidden_mutation() {
    let mut lab = Laboratory::in_memory().unwrap();
    let outcomes = lab
        .run_matched(
            &fixture(),
            &[Condition {
                label: "reject-capacity".into(),
                interventions: vec![
                    Intervention::SetCell { key: 2, value: 1 },
                    Intervention::SetCell { key: 3, value: 2 },
                ],
            }],
            0,
            "test-revision",
        )
        .unwrap();
    assert_eq!(outcomes[0].world.used_cells(), 1);
    assert!(lab.verify_replay(outcomes[0].id).unwrap());
}

#[test]
fn record_tampering_is_detected_on_replay() {
    let mut lab = Laboratory::in_memory().unwrap();
    let outcomes = lab
        .run_matched(
            &fixture(),
            &[Condition {
                label: "control".into(),
                interventions: vec![],
            }],
            10,
            "test-revision",
        )
        .unwrap();
    let id = outcomes[0].id;
    assert!(lab.verify_replay(id).unwrap());
    lab.conn
        .execute("UPDATE runs SET final_json='{}' WHERE id=?1", [id])
        .unwrap();
    assert!(!lab.verify_replay(id).unwrap());
}

#[test]
fn disk_database_reopens_and_replays() {
    let directory = tempfile::tempdir().unwrap();
    let db = directory.path().join("cl0.sqlite");
    let id;
    {
        let mut lab = Laboratory::open(&db).unwrap();
        let records = lab
            .run_matched(
                &fixture(),
                &[
                    Condition {
                        label: "unmodified".into(),
                        interventions: vec![],
                    },
                    Condition {
                        label: "zero-budget".into(),
                        interventions: vec![Intervention::SetCredits {
                            process: 1,
                            credits: 0,
                        }],
                    },
                ],
                20,
                "test-revision",
            )
            .unwrap();
        id = records[0].id;
        assert_eq!(records[1].attempts, 0);
        assert_eq!(records[1].world.cell(5), None);
    }
    let reopened = Laboratory::open(&db).unwrap();
    assert_eq!(reopened.count().unwrap(), 2);
    assert!(reopened.verify_replay(id).unwrap());
    assert!(reopened.verify_replay(id + 1).unwrap());
}

#[test]
fn replay_includes_resource_priced_code_allocation() {
    let mut world = World::with_total_capacity(0, 8, 4);
    world
        .load(Process::new(
            5,
            vec![
                Op::Const {
                    dst: 0,
                    value: 0,
                    next: 1,
                },
                Op::CloneNode {
                    dst: 1,
                    source: 0,
                    next: 2,
                },
                Op::Halt,
            ],
            5,
        ))
        .unwrap();
    let mut lab = Laboratory::in_memory().unwrap();
    let records = lab
        .run_matched(
            &world,
            &[
                Condition {
                    label: "allocation".into(),
                    interventions: vec![],
                },
                Condition {
                    label: "zero-compute".into(),
                    interventions: vec![Intervention::SetCredits {
                        process: 5,
                        credits: 0,
                    }],
                },
            ],
            8,
            "stage3-test",
        )
        .unwrap();
    assert_eq!(records[0].world.occupied_units(), 4);
    assert_eq!(records[1].world.occupied_units(), 3);
    assert_eq!(records[0].attempts, 3);
    assert_eq!(records[1].attempts, 0);
    assert!(records.iter().all(|run| lab.verify_replay(run.id).unwrap()));
}

#[test]
fn graph_object_launch_replays_with_zero_credit_control() {
    let mut initial = World::with_total_capacity(0, 16, 16);
    initial
        .load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::Const {
                    dst: 1,
                    value: 7,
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
                    next: 5,
                },
                Op::Halt,
                Op::Halt,
                Op::Halt,
            ],
            12,
        ))
        .unwrap();
    let mut lab = Laboratory::in_memory().unwrap();
    let runs = lab
        .run_matched(
            &initial,
            &[
                Condition {
                    label: "constructed-runner".into(),
                    interventions: vec![],
                },
                Condition {
                    label: "no-computation".into(),
                    interventions: vec![Intervention::SetCredits {
                        process: 1,
                        credits: 0,
                    }],
                },
            ],
            20,
            "stage-3.2-test",
        )
        .unwrap();
    assert_eq!(runs[0].world.graph_count(), 0);
    assert!(runs[0].world.process(2).is_some());
    assert!(runs[0].world.process(2).unwrap().stopped);
    assert_eq!(runs[0].world.occupied_units(), 9);
    assert_eq!(runs[1].world.graph_count(), 0);
    assert!(runs[1].world.process(2).is_none());
    assert_eq!(runs[1].world.occupied_units(), 8);
    for run in runs {
        assert!(lab.verify_replay(run.id).unwrap());
    }
}

#[test]
fn constructed_instruction_descriptor_replays_with_negative_control() {
    let mut initial = World::with_total_capacity(8, 16, 24);
    initial
        .load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::Const {
                    dst: 1,
                    value: 100,
                    next: 2,
                },
                Op::GraphEncode {
                    graph: 0,
                    address: 1,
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
                    next: 5,
                },
                Op::Halt,
            ],
            12,
        ))
        .unwrap();
    for (offset, value) in [19, 0, 0, 0, 0].into_iter().enumerate() {
        initial
            .intervene(Intervention::SetCell {
                key: 100 + offset as i64,
                value,
            })
            .unwrap();
    }
    let mut lab = Laboratory::in_memory().unwrap();
    let cases = [
        Condition {
            label: "described-program".into(),
            interventions: vec![],
        },
        Condition {
            label: "no-computation".into(),
            interventions: vec![Intervention::SetCredits {
                process: 1,
                credits: 0,
            }],
        },
    ];
    let outcomes = lab
        .run_matched(&initial, &cases, 32, "stage3.3-test")
        .unwrap();
    assert_eq!(outcomes[0].initial_sha256, outcomes[1].initial_sha256);
    assert!(outcomes[0].world.process(2).unwrap().stopped);
    assert_eq!(outcomes[1].world.process(2), None);
    assert_eq!(outcomes[0].world.remaining_credits(), 5);
    assert_eq!(outcomes[1].attempts, 0);
    for run in outcomes {
        assert!(lab.verify_replay(run.id).unwrap());
    }
}

#[test]
fn timed_intervention_changes_only_later_execution() {
    let initial = fixture();
    let mut lab = Laboratory::in_memory().unwrap();
    let matched = lab
        .run_scheduled(
            &initial,
            &[
                ScheduledCondition {
                    label: "control".into(),
                    actions: vec![],
                },
                ScheduledCondition {
                    label: "disable-before-write".into(),
                    actions: vec![ScheduledAction {
                        after_attempts: 2,
                        action: Intervention::Disable { process: 1 },
                    }],
                },
            ],
            8,
            "stage3.4-timing",
        )
        .unwrap();
    assert_eq!(matched[0].initial_sha256, matched[1].initial_sha256);
    assert_eq!(matched[0].world.cell(5), Some(91));
    assert_eq!(matched[1].world.cell(5), None);
    assert_eq!(matched[1].attempts, 2);
    assert!(matched
        .iter()
        .all(|r| lab.verify_scheduled_replay(r.id).unwrap()));
}

#[test]
fn missed_event_and_bad_schedule_do_not_apply_silently() {
    let mut lab = Laboratory::in_memory().unwrap();
    let initial = fixture();
    let missed = lab
        .run_scheduled(
            &initial,
            &[ScheduledCondition {
                label: "too-late".into(),
                actions: vec![ScheduledAction {
                    after_attempts: 6,
                    action: Intervention::SetCell { key: 99, value: 1 },
                }],
            }],
            8,
            "stage3.4-timing",
        )
        .unwrap();
    assert_eq!(missed[0].attempts, 4);
    assert_eq!(missed[0].world.cell(99), None);
    assert!(lab.verify_scheduled_replay(missed[0].id).unwrap());
    let result = lab.run_scheduled(
        &initial,
        &[ScheduledCondition {
            label: "bad-order".into(),
            actions: vec![
                ScheduledAction {
                    after_attempts: 3,
                    action: Intervention::Disable { process: 1 },
                },
                ScheduledAction {
                    after_attempts: 2,
                    action: Intervention::Disable { process: 1 },
                },
            ],
        }],
        8,
        "stage3.4-timing",
    );
    assert!(result.is_err());
    assert_eq!(lab.scheduled_count().unwrap(), 1);
}

#[test]
fn scheduled_run_reopens_and_detects_tampering() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("scheduled.sqlite");
    let id;
    {
        let mut lab = Laboratory::open(&path).unwrap();
        let outcomes = lab
            .run_scheduled(
                &fixture(),
                &[ScheduledCondition {
                    label: "set-data".into(),
                    actions: vec![ScheduledAction {
                        after_attempts: 1,
                        action: Intervention::SetCell { key: 5, value: 77 },
                    }],
                }],
                8,
                "stage3.4-timing",
            )
            .unwrap();
        id = outcomes[0].id;
        assert_eq!(outcomes[0].world.cell(5), Some(91));
    }
    let lab = Laboratory::open(&path).unwrap();
    assert!(lab.verify_scheduled_replay(id).unwrap());
    lab.conn
        .execute(
            "UPDATE scheduled_runs SET final_json='{}' WHERE id=?1",
            [id],
        )
        .unwrap();
    assert!(!lab.verify_scheduled_replay(id).unwrap());
}

#[test]
fn checkpoints_preserve_exact_pre_intervention_fork_and_detect_tampering() {
    let mut lab = Laboratory::in_memory().unwrap();
    let runs = lab
        .run_scheduled(
            &fixture(),
            &[ScheduledCondition {
                label: "snapshot".into(),
                actions: vec![ScheduledAction {
                    after_attempts: 2,
                    action: Intervention::Disable { process: 1 },
                }],
            }],
            8,
            "checkpoint-test",
        )
        .unwrap();
    let id = runs[0].id;
    let checkpoint = lab.load_scheduled_checkpoint(id, 0).unwrap();
    assert_eq!(checkpoint.process(1).unwrap().pc, 2);
    assert_eq!(checkpoint.process(1).unwrap().registers[1], 91);
    assert_eq!(checkpoint.cell(5), None);
    assert_eq!(checkpoint.events().len(), 3); // external load + two internal CIL steps
    assert!(lab.verify_scheduled_replay(id).unwrap());
    lab.conn
        .execute(
            "UPDATE scheduled_checkpoints SET state_sha256='corrupt' WHERE run_id=?1",
            [id],
        )
        .unwrap();
    assert!(!lab.verify_scheduled_replay(id).unwrap());
    assert!(lab.load_scheduled_checkpoint(id, 0).is_err());
}

#[test]
fn over_budget_experiment_is_rejected_before_sqlite_write() {
    let mut lab = Laboratory::in_memory().unwrap();
    let conditions = [ScheduledCondition {
        label: "bounded".into(),
        actions: vec![],
    }];
    let result = lab.run_scheduled(
        &fixture(),
        &conditions,
        MAX_EXPERIMENT_ATTEMPTS + 1,
        "safety-test",
    );
    assert!(result.is_err());
    assert_eq!(lab.scheduled_count().unwrap(), 0);
}

#[test]
fn world_snapshots_preserve_explicit_version() {
    let world = World::with_strict_capacity(2, 8, 10);
    let encoded = serde_json::to_string(&world).unwrap();
    let value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(value["format_version"], 1);
    let reconstructed: World = serde_json::from_str(&encoded).unwrap();
    assert_eq!(reconstructed, world);
    assert_eq!(reconstructed.format_version(), 1);
}

#[test]
fn empty_revision_and_conditions_are_rejected() {
    let mut lab = Laboratory::in_memory().unwrap();
    assert!(lab
        .run_matched(&fixture(), &[], 10, "test-revision")
        .is_err());
    assert!(lab
        .run_matched(
            &fixture(),
            &[Condition {
                label: "x".into(),
                interventions: vec![]
            }],
            10,
            ""
        )
        .is_err());
    assert_eq!(lab.count().unwrap(), 0);
}
