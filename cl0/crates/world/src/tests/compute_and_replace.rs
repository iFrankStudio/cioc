    #[test]
    fn compute_pool_draw_and_return_preserve_inventory_except_execution_cost() {
        let mut w = World::with_strict_capacity(0, 10, 8);
        w.load(Process::new(
            1,
            vec![
                Op::Const {
                    dst: 0,
                    value: 3,
                    next: 1,
                },
                Op::DrawCompute { amount: 0, next: 2 },
                Op::ReturnCompute { amount: 0, next: 3 },
                Op::Halt,
            ],
            5,
        ))
        .unwrap();
        w.intervene(Intervention::SetComputePool { credits: 10 })
            .unwrap();
        assert_eq!(w.total_compute_inventory(), Some(15));
        assert_eq!(w.run(4), 4);
        assert_eq!(w.total_compute_inventory(), Some(11));
        assert_eq!(w.available_compute_pool(), 10);
        assert_eq!(w.remaining_credits(), 1);
    }

    #[test]
    fn internal_credit_transfer_cannot_mint_credits() {
        let mut w = World::with_strict_capacity(0, 12, 10);
        w.load(Process::new(
            1,
            vec![
                Op::Const {
                    dst: 0,
                    value: 2,
                    next: 1,
                },
                Op::Const {
                    dst: 1,
                    value: 4,
                    next: 2,
                },
                Op::TransferCompute {
                    recipient: 0,
                    amount: 1,
                    next: 3,
                },
                Op::Halt,
            ],
            10,
        ))
        .unwrap();
        w.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
        assert_eq!(w.run(3), 3);
        assert_eq!(w.process(1).unwrap().credits, 3);
        assert_eq!(w.process(2).unwrap().credits, 4);
        assert_eq!(w.total_compute_inventory(), Some(7));
    }

    #[test]
    fn compute_pool_rejection_is_atomic_and_charged() {
        let mut w = World::with_strict_capacity(0, 10, 10);
        w.load(Process::new(
            1,
            vec![
                Op::Const {
                    dst: 0,
                    value: 6,
                    next: 1,
                },
                Op::DrawCompute { amount: 0, next: 2 },
                Op::Halt,
            ],
            4,
        ))
        .unwrap();
        w.intervene(Intervention::SetComputePool { credits: 2 })
            .unwrap();
        w.run(2);
        assert_eq!(w.available_compute_pool(), 2);
        assert_eq!(w.remaining_credits(), 2);
        assert!(matches!(
            w.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn external_credit_overflow_is_rejected_without_mutating_balances() {
        let mut w = World::with_strict_capacity(0, 10, 4);
        w.load(Process::new(1, vec![Op::Halt], 1)).unwrap();
        w.intervene(Intervention::SetComputePool {
            credits: u64::MAX - 1,
        })
        .unwrap();
        assert!(w
            .intervene(Intervention::SetCredits {
                process: 1,
                credits: 2
            })
            .is_err());
        assert_eq!(w.process(1).unwrap().credits, 1);
        assert_eq!(w.total_compute_inventory(), Some(u64::MAX));
        assert!(w.load(Process::new(2, vec![Op::Halt], 1)).is_err());
        assert!(w.process(2).is_none());
    }

    #[test]
    fn instruction_descriptor_is_round_trip_for_all_opcodes() {
        let examples = [
            Op::Const {
                dst: 0,
                value: -17,
                next: 1,
            },
            Op::Branch {
                test: 0,
                nonzero: 2,
                zero: 3,
            },
            Op::GraphGrantRead {
                graph: 0,
                reader: 1,
                next: 2,
            },
            Op::DrawCompute { amount: 0, next: 1 },
            Op::GraphReadField {
                graph: 0,
                node: 1,
                field: 2,
                next: 3,
            },
            Op::GraphReplace {
                graph: 0,
                node: 1,
                address: 2,
                next: 3,
            },
            Op::Halt,
        ];
        for op in examples {
            assert_eq!(
                Op::decode_instruction(op.encode_instruction().unwrap()).unwrap(),
                op
            );
        }
    }

    #[test]
    fn graph_replace_can_edit_branch_structure_without_special_semantics() {
        let mut w = World::with_strict_capacity(5, 14, 25);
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
                    value: 2,
                    next: 3,
                },
                Op::GraphCopyNode {
                    graph: 0,
                    source: 2,
                    dst: 3,
                    next: 4,
                },
                Op::Const {
                    dst: 2,
                    value: 0,
                    next: 5,
                },
                Op::GraphReplace {
                    graph: 0,
                    node: 2,
                    address: 1,
                    next: 6,
                },
                Op::Halt,
            ],
            12,
        ))
        .unwrap();
        for (offset, word) in [5, 0, 0, 0, 0].into_iter().enumerate() {
            w.intervene(Intervention::SetCell {
                key: 100 + offset as i64,
                value: word,
            })
            .unwrap();
        }
        assert_eq!(w.run(6), 6);
        assert_eq!(
            w.graph_object(1).unwrap().nodes[0],
            Op::Branch {
                test: 0,
                nonzero: 0,
                zero: 0
            }
        );
        // Replacement overwrites exactly one node and does not allocate any extra node.
        assert_eq!(w.graph_object(1).unwrap().nodes.len(), 1);
        assert!(w.events().iter().any(|e| matches!(
            e.kind,
            EventKind::GraphReplaced {
                graph: 1,
                owner: 1,
                node: 0,
                descriptor_base: 100,
                descriptor: [5, 0, 0, 0, 0]
            }
        )));
    }

    #[test]
    fn external_graph_ablation_is_logged_and_refunds_strict_storage() {
        let mut w = World::with_strict_capacity(0, 12, 16);
        w.load(Process::new(
            1,
            vec![Op::GraphNew { dst: 0, next: 1 }, Op::Halt],
            3,
        ))
        .unwrap();
        assert_eq!(w.occupied_units(), 3);
        assert_eq!(w.run(1), 1);
        assert_eq!(w.occupied_units(), 4);
        assert_eq!(w.graph_count(), 1);
        let credits = w.remaining_credits();
        w.intervene(Intervention::DropGraph { graph: 1 }).unwrap();
        assert_eq!(w.occupied_units(), 3);
        assert_eq!(w.graph_count(), 0);
        assert_eq!(w.remaining_credits(), credits);
        assert_eq!(w.events().last().unwrap().origin, Origin::External);
        let prior = w.occupied_units();
        assert!(w.intervene(Intervention::DropGraph { graph: 1 }).is_err());
        assert_eq!(w.occupied_units(), prior);
        assert!(matches!(
            &w.events().last().unwrap().kind,
            EventKind::InterventionRejected(_)
        ));
    }

