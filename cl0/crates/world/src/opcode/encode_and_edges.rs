impl Op {
    /// Numeric description of an existing instruction, preserving signed literals.
    /// Five cells match the GraphEncode descriptor contract.
    fn encode_instruction(&self) -> Result<[i64; 5], String> {
        match self {
            Op::Const { dst, value, next } => Ok([
                0,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                *value,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::Add {
                dst,
                lhs,
                rhs,
                next,
            } => Ok([
                1,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*lhs).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*rhs).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::Sub {
                dst,
                lhs,
                rhs,
                next,
            } => Ok([
                2,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*lhs).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*rhs).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::LessThan {
                dst,
                lhs,
                rhs,
                next,
            } => Ok([
                36,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*lhs).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*rhs).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::Read { dst, address, next } => Ok([
                3,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*address).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::ReadLastWriter { dst, address, next } => Ok([
                33,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*address).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::Write {
                address,
                value,
                next,
            } => Ok([
                4,
                i64::try_from(*address).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*value).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::Branch {
                test,
                nonzero,
                zero,
            } => Ok([
                5,
                i64::try_from(*test).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*nonzero).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*zero).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::PatchNext { node, target, next } => Ok([
                6,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*target).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::ReadNext { dst, node, next } => Ok([
                7,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::CloneNode { dst, source, next } => Ok([
                8,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*source).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::PatchConst { node, value, next } => Ok([
                9,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*value).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::Delete { address, next } => Ok([
                10,
                i64::try_from(*address).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::GraphNew { dst, next } => Ok([
                11,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::GraphCopyNode {
                graph,
                source,
                dst,
                next,
            } => Ok([
                12,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*source).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphSetNext {
                graph,
                node,
                target,
                next,
            } => Ok([
                13,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*target).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphSetConst {
                graph,
                node,
                value,
                next,
            } => Ok([
                14,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*value).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphReadNext {
                dst,
                graph,
                node,
                next,
            } => Ok([
                15,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphDrop { graph, next } => Ok([
                16,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::GraphLaunch {
                graph,
                credits,
                dst,
                next,
            } => Ok([
                17,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*credits).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphEncode {
                graph,
                address,
                dst,
                next,
            } => Ok([
                18,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*address).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::Halt => Ok([19, 0, 0, 0, 0]),
            Op::GraphGrantRead {
                graph,
                reader,
                next,
            } => Ok([
                20,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*reader).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::GraphRevokeRead {
                graph,
                reader,
                next,
            } => Ok([
                21,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*reader).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::GraphReadTag {
                dst,
                graph,
                node,
                next,
            } => Ok([
                22,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::DrawCompute { amount, next } => Ok([
                23,
                i64::try_from(*amount).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::ReturnCompute { amount, next } => Ok([
                24,
                i64::try_from(*amount).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::TransferCompute {
                recipient,
                amount,
                next,
            } => Ok([
                25,
                i64::try_from(*recipient).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*amount).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::GraphReadField {
                graph,
                node,
                field,
                next,
            } => Ok([
                26,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*field).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphReplace {
                graph,
                node,
                address,
                next,
            } => Ok([
                27,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*address).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphCopyFrom {
                target,
                source,
                node,
                next,
            } => Ok([
                28,
                i64::try_from(*target).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*source).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*node).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::GraphTransfer {
                graph,
                recipient,
                next,
            } => Ok([
                29,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*recipient).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
            Op::GraphCopyNodeLocal {
                graph,
                source,
                dst,
                next,
            } => Ok([
                30,
                i64::try_from(*graph).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*source).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
            ]),
            Op::SenseComputePool { dst, next } => Ok([
                31,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::SenseOwnCredits { dst, next } => Ok([
                35,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
                0,
            ]),
            Op::TryDrawCompute { amount, dst, next } => Ok([
                32,
                i64::try_from(*amount).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*dst).map_err(|_| "operand exceeds i64".to_string())?,
                i64::try_from(*next).map_err(|_| "operand exceeds i64".to_string())?,
                0,
            ]),
        }
    }

    fn opcode_tag(&self) -> i64 {
        match self {
            Op::Const { .. } => 0,
            Op::Add { .. } => 1,
            Op::Sub { .. } => 2,
            Op::LessThan { .. } => 36,
            Op::Read { .. } => 3,
            Op::ReadLastWriter { .. } => 33,
            Op::Write { .. } => 4,
            Op::Branch { .. } => 5,
            Op::PatchNext { .. } => 6,
            Op::ReadNext { .. } => 7,
            Op::CloneNode { .. } => 8,
            Op::PatchConst { .. } => 9,
            Op::Delete { .. } => 10,
            Op::GraphNew { .. } => 11,
            Op::GraphCopyNode { .. } => 12,
            Op::GraphSetNext { .. } => 13,
            Op::GraphSetConst { .. } => 14,
            Op::GraphReadNext { .. } => 15,
            Op::GraphDrop { .. } => 16,
            Op::GraphLaunch { .. } => 17,
            Op::GraphEncode { .. } => 18,
            Op::Halt => 19,
            Op::GraphGrantRead { .. } => 20,
            Op::GraphRevokeRead { .. } => 21,
            Op::GraphReadTag { .. } => 22,
            Op::DrawCompute { .. } => 23,
            Op::ReturnCompute { .. } => 24,
            Op::TransferCompute { .. } => 25,
            Op::GraphReadField { .. } => 26,
            Op::GraphReplace { .. } => 27,
            Op::GraphCopyFrom { .. } => 28,
            Op::GraphTransfer { .. } => 29,
            Op::GraphCopyNodeLocal { .. } => 30,
            Op::SenseComputePool { .. } => 31,
            Op::SenseOwnCredits { .. } => 35,
            Op::TryDrawCompute { .. } => 32,
        }
    }

    fn next_mut(&mut self) -> Option<&mut usize> {
        match self {
            Op::Const { next, .. }
            | Op::Add { next, .. }
            | Op::Sub { next, .. }
            | Op::LessThan { next, .. }
            | Op::Read { next, .. }
            | Op::ReadLastWriter { next, .. }
            | Op::Write { next, .. }
            | Op::PatchNext { next, .. }
            | Op::ReadNext { next, .. }
            | Op::CloneNode { next, .. }
            | Op::PatchConst { next, .. }
            | Op::Delete { next, .. }
            | Op::GraphNew { next, .. }
            | Op::GraphCopyNode { next, .. }
            | Op::GraphCopyNodeLocal { next, .. }
            | Op::GraphSetNext { next, .. }
            | Op::GraphSetConst { next, .. }
            | Op::GraphReadNext { next, .. }
            | Op::GraphDrop { next, .. }
            | Op::GraphLaunch { next, .. }
            | Op::GraphEncode { next, .. }
            | Op::GraphGrantRead { next, .. }
            | Op::GraphRevokeRead { next, .. }
            | Op::GraphReadTag { next, .. }
            | Op::DrawCompute { next, .. }
            | Op::SenseComputePool { next, .. }
            | Op::SenseOwnCredits { next, .. }
            | Op::TryDrawCompute { next, .. }
            | Op::ReturnCompute { next, .. }
            | Op::TransferCompute { next, .. }
            | Op::GraphReadField { next, .. }
            | Op::GraphReplace { next, .. }
            | Op::GraphCopyFrom { next, .. }
            | Op::GraphTransfer { next, .. } => Some(next),
            Op::Branch { .. } | Op::Halt => None,
        }
    }

    /// Explicit, generic destination-graph edge addressing for the opt-in
    /// GraphCopyNodeLocal language primitive. Closing every edge here is a
    /// *VM-supplied affordance*, never evidence of autonomous node repair.
    fn relocate_edges(&mut self, source: usize, destination: usize) {
        let modulus = i128::try_from(destination + 1).expect("bounded graph index");
        let move_edge = |edge: &mut usize| {
            let relative = i128::try_from(*edge).expect("bounded source edge")
                - i128::try_from(source).expect("bounded source node");
            let new_edge = (i128::try_from(destination).expect("bounded graph index") + relative)
                .rem_euclid(modulus);
            *edge = usize::try_from(new_edge).expect("positive bounded edge");
        };
        match self {
            Op::Branch { nonzero, zero, .. } => {
                move_edge(nonzero);
                move_edge(zero);
            }
            _ => {
                if let Some(edge) = self.next_mut() {
                    move_edge(edge);
                }
            }
        }
    }
}

