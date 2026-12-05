    fn writer(credits: u64) -> Process {
        Process::new(
            1,
            vec![
                Op::Const {
                    dst: 0,
                    value: 7,
                    next: 1,
                },
                Op::Const {
                    dst: 1,
                    value: 42,
                    next: 2,
                },
                Op::Write {
                    address: 0,
                    value: 1,
                    next: 3,
                },
                Op::Halt,
            ],
            credits,
        )
    }

    #[test]
    fn deterministic_trace_and_state() {
        let mut a = World::new(2, 16);
        a.load(writer(10)).unwrap();
        let mut b = a.clone();
        assert_eq!(a.run(100), 4);
        assert_eq!(b.run(100), 4);
        assert_eq!(a, b);
        assert_eq!(a.cell(7), Some(42));
        assert_eq!(a.remaining_credits(), 6);
    }

    #[test]
    fn zero_credit_and_inert_negative_controls() {
        let mut zero = World::new(1, 16);
        zero.load(writer(0)).unwrap();
        assert_eq!(zero.run(100), 0);
        assert_eq!(zero.used_cells(), 0);
        let mut inert = World::new(1, 16);
        inert.load(Process::new(5, vec![Op::Halt], 2)).unwrap();
        assert_eq!(inert.run(100), 1);
        assert_eq!(inert.used_cells(), 0);
        assert_eq!(inert.remaining_credits(), 1);
    }

    #[test]
    fn out_of_capacity_traps_without_write() {
        let mut world = World::new(0, 16);
        world.load(writer(10)).unwrap();
        assert_eq!(world.run(100), 3);
        assert_eq!(world.used_cells(), 0);
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
        assert_eq!(world.remaining_credits(), 7);
    }

    #[test]
    fn invalid_edge_is_charged_and_stops() {
        let mut world = World::new(1, 16);
        world
            .load(Process::new(
                3,
                vec![Op::Const {
                    dst: 0,
                    value: 3,
                    next: 9,
                }],
                2,
            ))
            .unwrap();
        assert_eq!(world.run(100), 1);
        assert_eq!(world.process(3).unwrap().registers[0], 0);
        assert_eq!(world.remaining_credits(), 1);
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn generic_graph_mutation_changes_control_flow() {
        let mut world = World::new(1, 16);
        world
            .load(Process::new(
                1,
                vec![
                    Op::Const {
                        dst: 0,
                        value: 3,
                        next: 1,
                    }, // node to patch
                    Op::Const {
                        dst: 1,
                        value: 5,
                        next: 2,
                    }, // new edge
                    Op::PatchNext {
                        node: 0,
                        target: 1,
                        next: 3,
                    },
                    Op::Const {
                        dst: 2,
                        value: 99,
                        next: 4,
                    }, // old edge
                    Op::Halt,
                    Op::Const {
                        dst: 2,
                        value: 17,
                        next: 4,
                    }, // new edge
                ],
                10,
            ))
            .unwrap();
        assert_eq!(world.run(10), 6);
        assert_eq!(world.process(1).unwrap().registers[2], 17);
        assert!(matches!(
            world.process(1).unwrap().code.nodes[3],
            Op::Const { next: 5, .. }
        ));
    }

    #[test]
    fn matched_external_intervention_is_attributed_and_causal() {
        let mut base = World::new(2, 16);
        base.load(writer(8)).unwrap();
        let mut normal = base.clone();
        let mut disabled = base;
        disabled
            .intervene(Intervention::Disable { process: 1 })
            .unwrap();
        normal.run(20);
        disabled.run(20);
        assert_eq!(normal.cell(7), Some(42));
        assert_eq!(disabled.cell(7), None);
        assert!(disabled
            .events()
            .iter()
            .any(|e| e.origin == Origin::External && matches!(e.kind, EventKind::Intervened(_))));
    }

    #[test]
    fn rejected_intervention_is_atomic_and_logged() {
        let mut world = World::new(0, 16);
        world.load(writer(8)).unwrap();
        assert!(world
            .intervene(Intervention::SetCell { key: 3, value: 9 })
            .is_err());
        assert_eq!(world.cell(3), None);
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::InterventionRejected(_)
        ));
    }

    #[test]
    fn total_capacity_accounts_for_code_and_data_without_side_effects() {
        let mut world = World::with_total_capacity(4, 16, 4);
        world.load(writer(10)).unwrap();
        assert_eq!(world.occupied_units(), 4);
        assert_eq!(world.run(10), 3);
        assert_eq!(world.occupied_units(), 4);
        assert_eq!(world.cell(7), None);
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
        assert!(world.load(Process::new(2, vec![Op::Halt], 1)).is_err());
    }

    #[test]
    fn clone_node_is_generic_and_resource_priced() {
        let mut world = World::with_total_capacity(2, 12, 8);
        world
            .load(Process::new(
                1,
                vec![
                    Op::Const {
                        dst: 0,
                        value: 1,
                        next: 1,
                    },
                    Op::CloneNode {
                        dst: 1,
                        source: 0,
                        next: 2,
                    },
                    Op::ReadNext {
                        dst: 2,
                        node: 1,
                        next: 3,
                    },
                    Op::Halt,
                ],
                8,
            ))
            .unwrap();
        assert_eq!(world.occupied_units(), 4);
        assert_eq!(world.run(10), 4);
        assert_eq!(world.occupied_units(), 5);
        assert_eq!(world.process(1).unwrap().registers[1], 4);
        assert_eq!(world.process(1).unwrap().registers[2], 2);
        assert_eq!(
            world.process(1).unwrap().code.nodes[4],
            world.process(1).unwrap().code.nodes[1]
        );
        assert_eq!(world.remaining_credits(), 4);
    }

    #[test]
    fn no_allocation_space_blocks_clone_and_still_charges_instruction() {
        let mut world = World::with_total_capacity(2, 12, 3);
        world
            .load(Process::new(
                1,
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
        assert_eq!(world.run(10), 2);
        assert_eq!(world.occupied_units(), 3);
        assert_eq!(world.process(1).unwrap().code.nodes.len(), 3);
        assert_eq!(world.remaining_credits(), 3);
        assert!(matches!(
            world.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn delete_reclaims_cell_allocation() {
        let mut world = World::with_total_capacity(2, 12, 7);
        world
            .load(Process::new(
                1,
                vec![
                    Op::Const {
                        dst: 0,
                        value: 9,
                        next: 1,
                    },
                    Op::Const {
                        dst: 1,
                        value: 3,
                        next: 2,
                    },
                    Op::Write {
                        address: 0,
                        value: 1,
                        next: 3,
                    },
                    Op::Delete {
                        address: 0,
                        next: 4,
                    },
                    Op::Halt,
                ],
                6,
            ))
            .unwrap();
        assert_eq!(world.occupied_units(), 5);
        assert_eq!(world.run(3), 3);
        assert_eq!(world.occupied_units(), 6);
        assert_eq!(world.run(3), 2);
        assert_eq!(world.occupied_units(), 5);
        assert_eq!(world.cell(9), None);
    }

    #[test]
    fn external_cell_intervention_respects_total_capacity() {
        let mut world = World::with_total_capacity(5, 10, 1);
        world.load(Process::new(1, vec![Op::Halt], 1)).unwrap();
        assert!(world
            .intervene(Intervention::SetCell { key: 1, value: 2 })
            .is_err());
        assert_eq!(world.occupied_units(), 1);
    }

