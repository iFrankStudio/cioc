    #[test]
    fn decoding_supports_branches_and_self_reference_without_templates() {
        assert_eq!(
            Op::decode_instruction([5, 0, 2, 3, 0]).unwrap(),
            Op::Branch {
                test: 0,
                nonzero: 2,
                zero: 3
            }
        );
        assert_eq!(
            Op::decode_instruction([18, 0, 1, 2, 3]).unwrap(),
            Op::GraphEncode {
                graph: 0,
                address: 1,
                dst: 2,
                next: 3
            }
        );
        assert!(Op::decode_instruction([0, -1, 12, 0, 0]).is_err());
        assert!(Op::decode_instruction([999, 0, 0, 0, 0]).is_err());
    }

    #[test]
    fn graph_read_authorization_and_revocation_follow_scheduler() {
        let mut w = World::with_total_capacity(0, 16, 20);
        w.load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::Const {
                    dst: 1,
                    value: 3,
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
                Op::GraphGrantRead {
                    graph: 0,
                    reader: 1,
                    next: 5,
                },
                Op::GraphRevokeRead {
                    graph: 0,
                    reader: 1,
                    next: 6,
                },
                Op::Halt,
            ],
            12,
        ))
        .unwrap();
        w.load(Process::new(
            2,
            vec![
                Op::Const {
                    dst: 0,
                    value: 1,
                    next: 1,
                },
                Op::Const {
                    dst: 1,
                    value: 0,
                    next: 2,
                },
                Op::GraphReadTag {
                    dst: 2,
                    graph: 0,
                    node: 1,
                    next: 3,
                },
                Op::Halt,
            ],
            0,
        ))
        .unwrap();
        // Owner creates and explicitly grants read-only access; receiver has no compute yet.
        assert_eq!(w.run(5), 5);
        assert!(w.graph_object(1).unwrap().readers.contains(&2));
        w.intervene(Intervention::SetCredits {
            process: 1,
            credits: 0,
        })
        .unwrap();
        w.intervene(Intervention::SetCredits {
            process: 2,
            credits: 3,
        })
        .unwrap();
        assert_eq!(w.run(3), 3);
        assert!(matches!(
            w.events().last().unwrap().kind,
            EventKind::GraphTagRead {
                graph: 1,
                owner: 1,
                node: 0,
                tag: 0
            }
        ));
        assert_eq!(w.events().last().unwrap().origin, Origin::Internal(2));
        assert_eq!(w.process(2).unwrap().registers[2], 0);
        w.intervene(Intervention::SetCredits {
            process: 1,
            credits: 1,
        })
        .unwrap();
        assert_eq!(w.run(1), 1);
        assert!(w.graph_object(1).unwrap().readers.is_empty());
    }

    #[test]
    fn graph_field_read_records_exact_source_owner_and_word() {
        let mut world = World::with_total_capacity(0, 16, 40);
        world
            .load(Process::new(
                1,
                vec![
                    Op::GraphNew { dst: 0, next: 1 },
                    Op::Const {
                        dst: 2,
                        value: 3,
                        next: 2,
                    },
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 2,
                        dst: 3,
                        next: 3,
                    },
                    Op::Const {
                        dst: 1,
                        value: 42,
                        next: 4,
                    },
                    Op::Const {
                        dst: 1,
                        value: 2,
                        next: 5,
                    },
                    Op::GraphGrantRead {
                        graph: 0,
                        reader: 1,
                        next: 6,
                    },
                    Op::Halt,
                ],
                6,
            ))
            .unwrap();
        world
            .load(Process::new(
                2,
                vec![
                    Op::Const {
                        dst: 0,
                        value: 1,
                        next: 1,
                    },
                    Op::Const {
                        dst: 1,
                        value: 0,
                        next: 2,
                    },
                    Op::Const {
                        dst: 2,
                        value: 2,
                        next: 3,
                    },
                    Op::GraphReadField {
                        graph: 0,
                        node: 1,
                        field: 2,
                        next: 4,
                    },
                    Op::Halt,
                ],
                0,
            ))
            .unwrap();
        assert_eq!(world.run(6), 6);
        world
            .intervene(Intervention::SetCredits {
                process: 2,
                credits: 4,
            })
            .unwrap();
        assert_eq!(world.run(4), 4);
        let event = world.events().last().unwrap();
        assert_eq!(event.origin, Origin::Internal(2));
        assert_eq!(event.process, 2);
        assert_eq!(event.pc, 3);
        assert!(matches!(
            event.kind,
            EventKind::GraphFieldRead {
                graph: 1,
                owner: 1,
                node: 0,
                field: 2,
                word: 42
            }
        ));
        assert_eq!(world.process(2).unwrap().registers[2], 42);
        assert_eq!(world.remaining_credits(), 0);
    }

    #[test]
    fn guessed_graph_handle_cannot_read_without_grant() {
        let mut w = World::with_total_capacity(0, 10, 14);
        w.load(Process::new(
            1,
            vec![Op::GraphNew { dst: 0, next: 1 }, Op::Halt],
            3,
        ))
        .unwrap();
        w.load(Process::new(
            2,
            vec![
                Op::Const {
                    dst: 0,
                    value: 1,
                    next: 1,
                },
                Op::Const {
                    dst: 1,
                    value: 0,
                    next: 2,
                },
                Op::GraphReadTag {
                    dst: 2,
                    graph: 0,
                    node: 1,
                    next: 3,
                },
                Op::Halt,
            ],
            5,
        ))
        .unwrap();
        w.run(7);
        assert_eq!(w.process(2).unwrap().registers[2], 0);
        assert!(matches!(
            w.events()
                .iter()
                .rev()
                .find(|e| e.process == 2 && e.origin == Origin::Internal(2))
                .unwrap()
                .kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn strict_capacity_prices_process_headers_and_read_grants() {
        let mut world = World::with_strict_capacity(0, 16, 10);
        world
            .load(Process::new(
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
                    Op::GraphRevokeRead {
                        graph: 0,
                        reader: 1,
                        next: 4,
                    },
                    Op::Halt,
                ],
                8,
            ))
            .unwrap();
        world.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
        assert!(world.strict_accounting());
        assert_eq!(world.occupied_units(), 8);
        assert_eq!(world.run(1), 1);
        assert_eq!(world.occupied_units(), 9);
        assert_eq!(world.run(2), 2);
        assert_eq!(world.occupied_units(), 10);
        assert!(world.graph_object(1).unwrap().readers.contains(&2));
        assert_eq!(world.run(1), 1);
        assert_eq!(world.occupied_units(), 9);
        assert!(!world.graph_object(1).unwrap().readers.contains(&2));
    }

    #[test]
    fn strict_capacity_rejects_grant_without_leaking_storage() {
        let mut world = World::with_strict_capacity(0, 16, 9);
        world
            .load(Process::new(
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
                6,
            ))
            .unwrap();
        world.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
        assert_eq!(world.occupied_units(), 7);
        world.run(2);
        assert_eq!(world.occupied_units(), 8);
        // One free slot allows a grant, proving that it is actually charged.
        assert_eq!(world.run(1), 1);
        assert_eq!(world.occupied_units(), 9);
        assert!(world.graph_object(1).unwrap().readers.contains(&2));
        let mut smaller = World::with_strict_capacity(0, 16, 8);
        smaller
            .load(Process::new(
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
                6,
            ))
            .unwrap();
        smaller.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
        smaller.run(3);
        assert!(smaller.graph_object(1).unwrap().readers.is_empty());
        assert_eq!(smaller.occupied_units(), 8);
        assert!(matches!(
            smaller.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

