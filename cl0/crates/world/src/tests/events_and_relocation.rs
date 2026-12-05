    #[test]
    fn cell_io_events_are_success_only_and_do_not_mint_resources() {
        let mut world = World::with_strict_capacity(1, 8, 12);
        world
            .load(Process::new(
                1,
                vec![
                    Op::Const {
                        dst: 0,
                        value: 7,
                        next: 1,
                    },
                    Op::Read {
                        dst: 1,
                        address: 0,
                        next: 2,
                    },
                    Op::Write {
                        address: 0,
                        value: 1,
                        next: 3,
                    },
                    Op::Read {
                        dst: 2,
                        address: 0,
                        next: 4,
                    },
                    Op::Const {
                        dst: 0,
                        value: 8,
                        next: 5,
                    },
                    Op::Write {
                        address: 0,
                        value: 1,
                        next: 6,
                    },
                    Op::Halt,
                ],
                7,
            ))
            .unwrap();
        let initial_inventory = world.total_compute_inventory().unwrap();
        assert_eq!(world.run(6), 6);
        assert!(matches!(
            world.events()[2].kind,
            EventKind::CellRead { key: 7, value: 0 }
        ));
        assert!(matches!(
            world.events()[3].kind,
            EventKind::CellWritten { key: 7, value: 0 }
        ));
        assert!(matches!(
            world.events()[4].kind,
            EventKind::CellRead { key: 7, value: 0 }
        ));
        assert!(matches!(world.events()[6].kind, EventKind::Trapped(_)));
        assert_eq!(
            world
                .events()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::CellWritten { .. }))
                .count(),
            1
        );
        assert_eq!(world.remaining_credits(), initial_inventory - 6);
        assert_eq!(world.cell(7), Some(0));
        assert_eq!(world.cell(8), None);
    }

    #[test]
    fn external_graph_injection_restores_exact_object_without_compute_mint() {
        let mut world = World::with_strict_capacity(0, 10, 30);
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
                    Op::GraphCopyNode {
                        graph: 0,
                        source: 2,
                        dst: 2,
                        next: 4,
                    },
                    Op::Halt,
                ],
                7,
            ))
            .unwrap();
        world.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
        assert_eq!(world.run(4), 4);
        let before = world.graph_object(1).unwrap().clone();
        assert_eq!(before.readers.len(), 1);
        let occupancy = world.occupied_units();
        let credits = world.total_compute_inventory().unwrap();
        world
            .intervene(Intervention::DropGraph { graph: 1 })
            .unwrap();
        assert!(world.graph_object(1).is_none());
        world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: before.clone(),
            })
            .unwrap();
        assert_eq!(world.graph_object(1), Some(&before));
        assert_eq!(world.occupied_units(), occupancy);
        assert_eq!(world.total_compute_inventory(), Some(credits));
        assert_eq!(world.events().last().unwrap().origin, Origin::External);
        assert!(matches!(
            &world.events().last().unwrap().kind,
            EventKind::Intervened(text) if text.contains("PutGraph")
        ));
    }

    #[test]
    fn external_graph_injection_invalid_cases_are_atomic() {
        let mut world = World::with_strict_capacity(1, 8, 6);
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
        // An occupied handle cannot be injected over, and no data changes.
        let occupied = world.occupied_units();
        assert!(world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: saved.clone(),
            })
            .is_err());
        assert_eq!(world.occupied_units(), occupied);
        world
            .intervene(Intervention::DropGraph { graph: 1 })
            .unwrap();
        for graph in [0, 2] {
            assert!(world
                .intervene(Intervention::PutGraph {
                    graph,
                    object: saved.clone(),
                })
                .is_err());
        }
        let mut invalid_owner = saved.clone();
        invalid_owner.owner = 99;
        assert!(world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: invalid_owner,
            })
            .is_err());
        let mut invalid_reader = saved.clone();
        invalid_reader.readers.insert(99);
        assert!(world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: invalid_reader,
            })
            .is_err());
        let mut empty = saved.clone();
        empty.nodes.clear();
        assert!(world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: empty,
            })
            .is_err());
        let mut oversized = saved.clone();
        oversized.nodes = vec![Op::Halt; 9];
        assert!(world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: oversized,
            })
            .is_err());
        // Storage refunded by DropGraph is now partially occupied by a cell.
        world
            .intervene(Intervention::SetCell { key: 8, value: 1 })
            .unwrap();
        let before_rejection = world.occupied_units();
        assert!(world
            .intervene(Intervention::PutGraph {
                graph: 1,
                object: saved,
            })
            .is_err());
        assert_eq!(world.occupied_units(), before_rejection);
        assert!(world.graph_object(1).is_none());
    }

    #[test]
    fn stable_round_robin_by_id() {
        let mut world = World::new(0, 2);
        world
            .load(Process::new(
                8,
                vec![
                    Op::Const {
                        dst: 0,
                        value: 1,
                        next: 1,
                    },
                    Op::Halt,
                ],
                2,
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
                    Op::Halt,
                ],
                2,
            ))
            .unwrap();
        assert_eq!(world.run(4), 4);
        let ids: Vec<_> = world
            .events()
            .iter()
            .filter(|e| e.origin != Origin::External)
            .map(|e| e.process)
            .collect();
        assert_eq!(ids, vec![2, 8, 2, 8]);
    }
    #[test]
    fn graph_copy_node_local_transports_all_edges_without_changing_absolute_copy() {
        for local in [false, true] {
            let copy = if local {
                Op::GraphCopyNodeLocal {
                    graph: 0,
                    source: 1,
                    dst: 2,
                    next: 3,
                }
            } else {
                Op::GraphCopyNode {
                    graph: 0,
                    source: 1,
                    dst: 2,
                    next: 3,
                }
            };
            let mut world = World::with_strict_capacity(2, 16, 64);
            world
                .load(Process::new(
                    1,
                    vec![
                        Op::GraphNew { dst: 0, next: 1 },
                        Op::Const {
                            dst: 1,
                            value: 4,
                            next: 2,
                        },
                        copy,
                        Op::Halt,
                        Op::Write {
                            address: 0,
                            value: 2,
                            next: 5,
                        },
                        Op::Halt,
                    ],
                    5,
                ))
                .unwrap();
            assert_eq!(world.run(3), 3);
            assert_eq!(
                world.graph_object(1).unwrap().nodes[0],
                Op::Write {
                    address: 0,
                    value: 2,
                    next: if local { 0 } else { 5 },
                }
            );
            assert!(
                matches!(
                    world.events().last().unwrap().kind,
                    EventKind::GraphNodeCopiedLocal { .. }
                ) == local
            );
            assert_eq!(world.total_compute_inventory(), Some(2));
        }
    }

    #[test]
    fn generic_graph_local_copy_relates_both_branch_edges_and_preserves_opcode_abi() {
        let mut graph_branch = Op::Branch {
            test: 1,
            nonzero: 4,
            zero: 9,
        };
        graph_branch.relocate_edges(7, 1);
        assert_eq!(
            graph_branch,
            Op::Branch {
                test: 1,
                nonzero: 0,
                zero: 1,
            }
        );
        let local = Op::GraphCopyNodeLocal {
            graph: 3,
            source: 2,
            dst: 0,
            next: 17,
        };
        let descriptor = local.encode_instruction().unwrap();
        assert_eq!(descriptor[0], 30);
        assert_eq!(Op::decode_instruction(descriptor).unwrap(), local);
        assert_eq!(
            Op::GraphCopyNode {
                graph: 3,
                source: 2,
                dst: 0,
                next: 17,
            }
            .encode_instruction()
            .unwrap()[0],
            12
        );
    }

