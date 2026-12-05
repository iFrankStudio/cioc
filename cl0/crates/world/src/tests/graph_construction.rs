    #[test]
    fn constructed_graph_launch_transfers_nodes_and_credits_without_creation() {
        let mut world = World::with_total_capacity(2, 32, 20);
        world
            .load(Process::new(
                1,
                vec![
                    Op::GraphNew { dst: 0, next: 1 },
                    Op::Const {
                        dst: 1,
                        value: 8,
                        next: 2,
                    },
                    Op::Const {
                        dst: 2,
                        value: 2,
                        next: 3,
                    },
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 2,
                        dst: 3,
                        next: 4,
                    },
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 2,
                        dst: 3,
                        next: 5,
                    },
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 2,
                        dst: 3,
                        next: 6,
                    },
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 2,
                        dst: 3,
                        next: 7,
                    },
                    Op::GraphLaunch {
                        graph: 0,
                        credits: 1,
                        dst: 3,
                        next: 8,
                    },
                    Op::Halt,
                ],
                20,
            ))
            .unwrap();
        let initial = world.occupied_units();
        assert_eq!(world.run(7), 7);
        assert_eq!(world.graph_count(), 1);
        assert_eq!(world.occupied_units(), initial + 5);
        let object = world.graph_object(1).unwrap();
        assert_eq!(object.owner, 1);
        assert_eq!(object.nodes.len(), 4);
        assert_eq!(world.run(1), 1);
        assert_eq!(world.graph_count(), 0);
        assert_eq!(world.occupied_units(), initial + 4);
        assert_eq!(world.process(2).unwrap().credits, 8);
        assert_eq!(world.process(1).unwrap().credits, 4);
        assert_eq!(world.remaining_credits(), 12);
        assert!(world.events().iter().any(|e| matches!(
            e.kind,
            EventKind::GraphLaunched {
                source_graph: 1,
                parent_process: 1,
                child_process: 2,
                transferred_credits: 8,
                moved_nodes: 4
            }
        )));
    }

    #[test]
    fn graph_object_access_denied_without_mutating_target() {
        let mut world = World::with_total_capacity(1, 20, 20);
        world
            .load(Process::new(
                1,
                vec![Op::GraphNew { dst: 0, next: 1 }, Op::Halt],
                5,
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
                    Op::GraphDrop { graph: 0, next: 2 },
                    Op::Halt,
                ],
                5,
            ))
            .unwrap();
        assert_eq!(world.run(4), 4);
        assert!(world.graph_object(1).is_some());
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn empty_graph_capacity_and_invalid_handle_are_atomic() {
        let mut world = World::with_total_capacity(0, 8, 2);
        world
            .load(Process::new(
                1,
                vec![Op::GraphNew { dst: 0, next: 1 }, Op::Halt],
                2,
            ))
            .unwrap();
        assert_eq!(world.run(1), 1);
        assert_eq!(world.graph_count(), 0);
        assert_eq!(world.occupied_units(), 2);
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn graph_drop_reclaims_header_and_nodes() {
        let mut world = World::with_total_capacity(0, 12, 10);
        world
            .load(Process::new(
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
                    Op::GraphDrop { graph: 0, next: 4 },
                    Op::Halt,
                ],
                10,
            ))
            .unwrap();
        let baseline = world.occupied_units();
        world.run(3);
        assert_eq!(world.occupied_units(), baseline + 2);
        world.run(1);
        assert_eq!(world.occupied_units(), baseline);
    }

    #[test]
    fn invalid_graph_edges_and_literals_are_not_written() {
        let mut world = World::with_total_capacity(0, 16, 20);
        world
            .load(Process::new(
                1,
                vec![
                    Op::GraphNew { dst: 0, next: 1 },
                    Op::Const {
                        dst: 1,
                        value: 1,
                        next: 2,
                    },
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 1,
                        dst: 2,
                        next: 3,
                    },
                    Op::GraphSetNext {
                        graph: 0,
                        node: 2,
                        target: 1,
                        next: 4,
                    },
                    Op::Halt,
                ],
                9,
            ))
            .unwrap();
        world.run(4);
        assert_eq!(
            world.graph_object(1).unwrap().nodes[0],
            Op::Const {
                dst: 1,
                value: 1,
                next: 2
            }
        );
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn graph_encode_constructs_new_opcode_from_world_data() {
        let mut w = World::with_total_capacity(8, 16, 24);
        w.load(Process::new(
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
        // The descriptor is investigator-supplied data, NOT spontaneous discovery.
        for (offset, value) in [19, 0, 0, 0, 0].into_iter().enumerate() {
            w.intervene(Intervention::SetCell {
                key: 100 + offset as i64,
                value,
            })
            .unwrap();
        }
        assert_eq!(w.run(3), 3);
        assert_eq!(w.graph_object(1).unwrap().nodes, vec![Op::Halt]);
        assert_eq!(w.run(4), 4);
        assert!(w.process(2).unwrap().stopped);
        assert_eq!(w.graph_count(), 0);
        assert_eq!(w.occupied_units(), 12);
        assert_eq!(w.remaining_credits(), 5);
    }

    #[test]
    fn malformed_descriptor_does_not_allocate_and_is_charged() {
        let mut w = World::with_total_capacity(8, 12, 20);
        w.load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::Const {
                    dst: 1,
                    value: 30,
                    next: 2,
                },
                Op::GraphEncode {
                    graph: 0,
                    address: 1,
                    dst: 2,
                    next: 3,
                },
                Op::Halt,
            ],
            8,
        ))
        .unwrap();
        for (offset, value) in [200, 0, 0, 0, 0].into_iter().enumerate() {
            w.intervene(Intervention::SetCell {
                key: 30 + offset as i64,
                value,
            })
            .unwrap();
        }
        let before = w.occupied_units();
        assert_eq!(w.run(3), 3);
        assert_eq!(w.occupied_units(), before + 1);
        assert!(w.graph_object(1).unwrap().nodes.is_empty());
        assert_eq!(w.remaining_credits(), 5);
        assert!(matches!(
            w.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn internal_cil_writes_descriptor_and_constructs_opcode() {
        let mut w = World::with_total_capacity(5, 24, 30);
        w.load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::Const {
                    dst: 1,
                    value: 100,
                    next: 2,
                },
                Op::Const {
                    dst: 2,
                    value: 19,
                    next: 3,
                },
                Op::Write {
                    address: 1,
                    value: 2,
                    next: 4,
                },
                Op::Const {
                    dst: 2,
                    value: 0,
                    next: 5,
                },
                Op::Const {
                    dst: 1,
                    value: 101,
                    next: 6,
                },
                Op::Write {
                    address: 1,
                    value: 2,
                    next: 7,
                },
                Op::Const {
                    dst: 1,
                    value: 102,
                    next: 8,
                },
                Op::Write {
                    address: 1,
                    value: 2,
                    next: 9,
                },
                Op::Const {
                    dst: 1,
                    value: 103,
                    next: 10,
                },
                Op::Write {
                    address: 1,
                    value: 2,
                    next: 11,
                },
                Op::Const {
                    dst: 1,
                    value: 104,
                    next: 12,
                },
                Op::Write {
                    address: 1,
                    value: 2,
                    next: 13,
                },
                Op::Const {
                    dst: 1,
                    value: 100,
                    next: 14,
                },
                Op::GraphEncode {
                    graph: 0,
                    address: 1,
                    dst: 3,
                    next: 15,
                },
                Op::Halt,
            ],
            20,
        ))
        .unwrap();
        assert_eq!(w.used_cells(), 0);
        assert_eq!(w.run(16), 16);
        assert_eq!(w.graph_object(1).unwrap().nodes, vec![Op::Halt]);
        assert_eq!(w.used_cells(), 5);
        assert_eq!(w.occupied_units(), 23);
        assert_eq!(w.remaining_credits(), 4);
        assert!(w.events().iter().any(|e| matches!(
            e.kind,
            EventKind::GraphEncoded {
                graph: 1,
                owner: 1,
                new_node: 0,
                descriptor_base: 100,
                descriptor: [19, 0, 0, 0, 0]
            }
        )));
        assert!(w
            .events()
            .iter()
            .all(|e| e.origin != Origin::External || matches!(e.kind, EventKind::Loaded)));
    }

