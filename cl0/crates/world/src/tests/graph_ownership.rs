    #[test]
    fn cross_owner_copy_requires_explicit_grant_and_transfer_changes_owner() {
        let mut w = World::with_strict_capacity(0, 24, 32);
        w.load(Process::new(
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
                Op::Halt,
            ],
            10,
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
                Op::GraphNew { dst: 1, next: 2 },
                Op::Const {
                    dst: 2,
                    value: 0,
                    next: 3,
                },
                Op::GraphCopyFrom {
                    target: 1,
                    source: 0,
                    node: 2,
                    next: 4,
                },
                Op::Const {
                    dst: 3,
                    value: 1,
                    next: 5,
                },
                Op::GraphTransfer {
                    graph: 1,
                    recipient: 3,
                    next: 6,
                },
                Op::Halt,
            ],
            0,
        ))
        .unwrap();
        // Freeze the recipient while the original owner creates and grants source access.
        assert_eq!(w.run(5), 5);
        assert_eq!(w.graph_object(1).unwrap().nodes.len(), 1);
        assert!(w.graph_object(1).unwrap().readers.contains(&2));
        w.intervene(Intervention::SetCredits {
            process: 1,
            credits: 0,
        })
        .unwrap();
        w.intervene(Intervention::SetCredits {
            process: 2,
            credits: 8,
        })
        .unwrap();
        assert_eq!(w.run(6), 6);
        let assembled = w.graph_object(2).unwrap();
        assert_eq!(assembled.owner, 1);
        assert_eq!(
            assembled.nodes,
            vec![Op::Const {
                dst: 1,
                value: 1,
                next: 2
            }]
        );
        assert_eq!(w.process(2).unwrap().registers[2], 0);
        assert_eq!(w.occupied_units(), 20);
        assert!(w.events().iter().any(|e| matches!(
            &e.kind,
            EventKind::GraphCopied {
                source_graph: 1,
                source_owner: 1,
                source_node: 0,
                target_graph: 2,
                target_owner: 2,
                new_node: 0
            }
        )));
        assert!(w.events().iter().any(|e| matches!(
            &e.kind,
            EventKind::GraphTransferred {
                graph: 2,
                former_owner: 2,
                new_owner: 1
            }
        )));
    }

    #[test]
    fn ownership_transfer_is_not_a_grant_or_a_code_clone() {
        let mut w = World::with_strict_capacity(0, 12, 22);
        w.load(Process::new(
            1,
            vec![
                Op::GraphNew { dst: 0, next: 1 },
                Op::Const {
                    dst: 1,
                    value: 2,
                    next: 2,
                },
                Op::GraphTransfer {
                    graph: 0,
                    recipient: 1,
                    next: 3,
                },
                Op::GraphDrop { graph: 0, next: 4 },
                Op::Halt,
            ],
            6,
        ))
        .unwrap();
        w.load(Process::new(2, vec![Op::Halt], 0)).unwrap();
        assert_eq!(w.run(3), 3);
        assert_eq!(w.graph_object(1).unwrap().owner, 2);
        assert_eq!(w.run(1), 1);
        assert!(w.process(1).unwrap().stopped);
        assert_eq!(w.graph_object(1).unwrap().owner, 2);
        assert!(matches!(
            w.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn graph_copy_from_inaccessible_source_traps_without_allocation() {
        let mut w = World::with_strict_capacity(0, 12, 24);
        w.load(Process::new(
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
        w.load(Process::new(
            2,
            vec![
                Op::Const {
                    dst: 0,
                    value: 1,
                    next: 1,
                },
                Op::GraphNew { dst: 1, next: 2 },
                Op::Const {
                    dst: 2,
                    value: 0,
                    next: 3,
                },
                Op::GraphCopyFrom {
                    target: 1,
                    source: 0,
                    node: 2,
                    next: 4,
                },
                Op::Halt,
            ],
            0,
        ))
        .unwrap();
        assert_eq!(w.run(2), 2);
        w.intervene(Intervention::SetCredits {
            process: 1,
            credits: 0,
        })
        .unwrap();
        w.intervene(Intervention::SetCredits {
            process: 2,
            credits: 5,
        })
        .unwrap();
        assert_eq!(w.run(4), 4);
        assert!(w.graph_object(2).unwrap().nodes.is_empty());
        assert!(!w
            .events()
            .iter()
            .any(|e| matches!(e.kind, EventKind::GraphCopied { .. })));
        assert!(matches!(
            &w.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
    }

    #[test]
    fn new_graph_instruction_tags_roundtrip() {
        for op in [
            Op::GraphCopyFrom {
                target: 1,
                source: 2,
                node: 3,
                next: 4,
            },
            Op::GraphTransfer {
                graph: 0,
                recipient: 3,
                next: 2,
            },
        ] {
            assert_eq!(
                Op::decode_instruction(op.encode_instruction().unwrap()).unwrap(),
                op
            );
        }
    }

    #[test]
    fn structured_internal_graph_lineage_is_charged_and_exact() {
        let mut w = World::with_strict_capacity(0, 16, 28);
        w.load(Process::new(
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
                    dst: 1,
                    next: 3,
                },
                Op::Const {
                    dst: 2,
                    value: 0,
                    next: 4,
                },
                Op::GraphSetConst {
                    graph: 0,
                    node: 2,
                    value: 2,
                    next: 5,
                },
                Op::GraphSetNext {
                    graph: 0,
                    node: 2,
                    target: 2,
                    next: 6,
                },
                Op::Halt,
            ],
            8,
        ))
        .unwrap();
        assert_eq!(w.run(6), 6);
        assert!(matches!(
            &w.events()[1].kind,
            EventKind::GraphCreated { graph: 1, owner: 1 }
        ));
        assert!(matches!(
            &w.events()[3].kind,
            EventKind::GraphNodeCopied {
                graph: 1,
                owner: 1,
                source_process: 1,
                source_node: 3,
                new_node: 0
            }
        ));
        // Both edits succeed on the copied Const node at index 0.
        assert!(matches!(&w.events()[5].kind, EventKind::GraphNodeEdited {
            graph: 1, owner: 1, node: 0, edit
        } if edit == "const"));
        assert!(matches!(&w.events()[6].kind, EventKind::GraphNodeEdited {
            graph: 1, owner: 1, node: 0, edit
        } if edit == "next"));
        assert_eq!(w.remaining_credits(), 2);
        assert_eq!(
            w.events()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::GraphCreated { .. }))
                .count(),
            1
        );
        assert_eq!(w.graph_object(1).unwrap().nodes.len(), 1);
    }

