
// B31: generic CIL code ABI/persistence guard. Verify the new environmental
// sensing primitive is append-only (tag31), charge is handled by the native
// scheduler, and ordinary source graph code can persist with serde intact.
#[cfg(test)]
mod b31_sensor_abi_tests {
    use super::Op;

    #[test]
    fn b31_pool_sensor_abi_and_serde_roundtrip() {
        let sensor = Op::SenseComputePool { dst: 2, next: 7 };
        let expected = [31, 2, 7, 0, 0];
        assert_eq!(sensor.encode_instruction().unwrap(), expected);
        assert_eq!(Op::decode_instruction(expected).unwrap(), sensor);
        let json = serde_json::to_string(&sensor).unwrap();
        assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), sensor);

        // Existing on-disk / graph ABI slots cannot be renumbered.
        let draw = Op::DrawCompute { amount: 0, next: 4 };
        assert_eq!(draw.encode_instruction().unwrap(), [23, 0, 4, 0, 0]);
        assert_eq!(Op::decode_instruction([23, 0, 4, 0, 0]).unwrap(), draw);
        assert!(Op::decode_instruction([34, 0, 1, 0, 0]).is_err());
        assert!(Op::decode_instruction([31, -1, 1, 0, 0]).is_err());
    }

    #[test]
    fn b31_pool_sensor_edge_is_structurally_relocatable() {
        let mut sensor = Op::SenseComputePool { dst: 0, next: 7 };
        sensor.relocate_edges(6, 2);
        assert_eq!(sensor, Op::SenseComputePool { dst: 0, next: 0 });
    }
}


// B34: append-only generic CIL opcode ABI, serialization and control-flow
// relocation verification. Does not define fitness or a special life primitive.
#[cfg(test)]
mod b34_trydraw_abi_tests {
    use super::Op;

    #[test]
    fn b34_numerical_tag32_and_serde_are_stable() {
        let native = Op::TryDrawCompute { amount: 0, dst: 2, next: 3 };
        assert_eq!(native.encode_instruction().unwrap(), [32, 0, 2, 3, 0]);
        assert_eq!(Op::decode_instruction([32, 0, 2, 3, 0]).unwrap(), native);
        let json = serde_json::to_string(&native).unwrap();
        assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), native);
        // Existing numeric source encodings MUST NOT be renumbered.
        let old = Op::SenseComputePool { dst: 0, next: 1 };
        assert_eq!(old.encode_instruction().unwrap(), [31, 0, 1, 0, 0]);
        assert!(Op::decode_instruction([34, 0, 0, 0, 0]).is_err());
        assert!(Op::decode_instruction([32, -1, 2, 3, 0]).is_err());
        assert!(Op::decode_instruction([32, 0, -1, 3, 0]).is_err());
    }

    #[test]
    fn b34_trydraw_control_edge_can_be_relocated() {
        let mut op = Op::TryDrawCompute { amount: 1, dst: 2, next: 7 };
        op.relocate_edges(6, 2);
        assert_eq!(op, Op::TryDrawCompute { amount: 1, dst: 2, next: 0 });
    }
}


// C26: Neutral, charged private-resource metrology is a *world affordance*,
// not a fitness oracle, free counterfactual, or demonstration of life.
// Intentionally just two contract tests: paid post-debit observation and stable
// ABI / relocatable control edge. Existing thirty-four tags are unchanged.
#[cfg(test)]
mod c26_private_compute_sensor_contract {
    use super::{EventKind, Op, Process, World};

    #[test]
    fn original_private_credits_sensor_reports_only_own_post_charged_balance() {
        let nodes = vec![
            Op::SenseOwnCredits { dst: 0, next: 1 },
            Op::Const { dst: 1, value: 7, next: 2 },
            Op::SenseOwnCredits { dst: 2, next: 3 },
            Op::Sub { dst: 3, lhs: 0, rhs: 2, next: 4 },
            Op::Halt,
        ];
        let mut world = World::new(0, 8);
        world.load(Process::new(1, nodes, 10)).unwrap();
        assert!(world.step());
        assert_eq!(world.process(1).unwrap().registers[0], 9);
        assert_eq!(world.process(1).unwrap().credits, 9);
        assert!(world.step());
        assert!(world.step());
        assert_eq!(world.process(1).unwrap().registers[2], 7);
        assert!(world.step());
        assert_eq!(world.process(1).unwrap().registers[3], 2);
        assert_eq!(world.process(1).unwrap().credits, 6);
        assert_eq!(world.run(2), 1);
        assert_eq!(world.process(1).unwrap().credits, 5);
        assert!(matches!(world.events().last().unwrap().kind, EventKind::Halted));
    }

    #[test]
    fn source_abi_tag_35_is_append_only_and_sensor_edge_relocates() {
        let mut op = Op::SenseOwnCredits { dst: 2, next: 7 };
        assert_eq!(op.encode_instruction().unwrap(), [35, 2, 7, 0, 0]);
        assert_eq!(Op::decode_instruction([35, 2, 7, 0, 0]).unwrap(), op);
        let json = serde_json::to_string(&op).unwrap();
        assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), op);
        assert!(Op::decode_instruction([34, 0, 0, 0, 0]).is_err());
        assert!(Op::decode_instruction([35, -1, 1, 0, 0]).is_err());
        op.relocate_edges(6, 2);
        assert_eq!(op, Op::SenseOwnCredits { dst: 2, next: 0 });
    }
}
