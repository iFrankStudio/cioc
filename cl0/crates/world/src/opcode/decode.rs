impl Op {
    /// Stable Stage-3.3 ABI: five integer data cells [tag, arg0, arg1, arg2, arg3].
    /// The descriptor is ordinary world data; no semantic goal oracle is involved.
    pub fn decode_instruction(words: [i64; 5]) -> Result<Op, String> {
        let slot = |index: usize| -> Result<usize, String> {
            usize::try_from(words[index])
                .map_err(|_| "negative or overflowing instruction operand".to_string())
        };
        match words[0] {
            0 => Ok(Op::Const {
                dst: slot(1)?,
                value: words[2],
                next: slot(3)?,
            }),
            1 => Ok(Op::Add {
                dst: slot(1)?,
                lhs: slot(2)?,
                rhs: slot(3)?,
                next: slot(4)?,
            }),
            2 => Ok(Op::Sub {
                dst: slot(1)?,
                lhs: slot(2)?,
                rhs: slot(3)?,
                next: slot(4)?,
            }),
            3 => Ok(Op::Read {
                dst: slot(1)?,
                address: slot(2)?,
                next: slot(3)?,
            }),
            4 => Ok(Op::Write {
                address: slot(1)?,
                value: slot(2)?,
                next: slot(3)?,
            }),
            5 => Ok(Op::Branch {
                test: slot(1)?,
                nonzero: slot(2)?,
                zero: slot(3)?,
            }),
            6 => Ok(Op::PatchNext {
                node: slot(1)?,
                target: slot(2)?,
                next: slot(3)?,
            }),
            7 => Ok(Op::ReadNext {
                dst: slot(1)?,
                node: slot(2)?,
                next: slot(3)?,
            }),
            8 => Ok(Op::CloneNode {
                dst: slot(1)?,
                source: slot(2)?,
                next: slot(3)?,
            }),
            9 => Ok(Op::PatchConst {
                node: slot(1)?,
                value: slot(2)?,
                next: slot(3)?,
            }),
            10 => Ok(Op::Delete {
                address: slot(1)?,
                next: slot(2)?,
            }),
            11 => Ok(Op::GraphNew {
                dst: slot(1)?,
                next: slot(2)?,
            }),
            12 => Ok(Op::GraphCopyNode {
                graph: slot(1)?,
                source: slot(2)?,
                dst: slot(3)?,
                next: slot(4)?,
            }),
            13 => Ok(Op::GraphSetNext {
                graph: slot(1)?,
                node: slot(2)?,
                target: slot(3)?,
                next: slot(4)?,
            }),
            14 => Ok(Op::GraphSetConst {
                graph: slot(1)?,
                node: slot(2)?,
                value: slot(3)?,
                next: slot(4)?,
            }),
            15 => Ok(Op::GraphReadNext {
                dst: slot(1)?,
                graph: slot(2)?,
                node: slot(3)?,
                next: slot(4)?,
            }),
            16 => Ok(Op::GraphDrop {
                graph: slot(1)?,
                next: slot(2)?,
            }),
            17 => Ok(Op::GraphLaunch {
                graph: slot(1)?,
                credits: slot(2)?,
                dst: slot(3)?,
                next: slot(4)?,
            }),
            18 => Ok(Op::GraphEncode {
                graph: slot(1)?,
                address: slot(2)?,
                dst: slot(3)?,
                next: slot(4)?,
            }),
            19 => Ok(Op::Halt),
            20 => Ok(Op::GraphGrantRead {
                graph: slot(1)?,
                reader: slot(2)?,
                next: slot(3)?,
            }),
            21 => Ok(Op::GraphRevokeRead {
                graph: slot(1)?,
                reader: slot(2)?,
                next: slot(3)?,
            }),
            22 => Ok(Op::GraphReadTag {
                dst: slot(1)?,
                graph: slot(2)?,
                node: slot(3)?,
                next: slot(4)?,
            }),
            23 => Ok(Op::DrawCompute {
                amount: slot(1)?,
                next: slot(2)?,
            }),
            24 => Ok(Op::ReturnCompute {
                amount: slot(1)?,
                next: slot(2)?,
            }),
            25 => Ok(Op::TransferCompute {
                recipient: slot(1)?,
                amount: slot(2)?,
                next: slot(3)?,
            }),
            26 => Ok(Op::GraphReadField {
                graph: slot(1)?,
                node: slot(2)?,
                field: slot(3)?,
                next: slot(4)?,
            }),
            27 => Ok(Op::GraphReplace {
                graph: slot(1)?,
                node: slot(2)?,
                address: slot(3)?,
                next: slot(4)?,
            }),
            28 => Ok(Op::GraphCopyFrom {
                target: slot(1)?,
                source: slot(2)?,
                node: slot(3)?,
                next: slot(4)?,
            }),
            29 => Ok(Op::GraphTransfer {
                graph: slot(1)?,
                recipient: slot(2)?,
                next: slot(3)?,
            }),
            30 => Ok(Op::GraphCopyNodeLocal {
                graph: slot(1)?,
                source: slot(2)?,
                dst: slot(3)?,
                next: slot(4)?,
            }),
            31 => Ok(Op::SenseComputePool {
                dst: slot(1)?,
                next: slot(2)?,
            }),
            32 => Ok(Op::TryDrawCompute {
                amount: slot(1)?,
                dst: slot(2)?,
                next: slot(3)?,
            }),
            33 => Ok(Op::ReadLastWriter {
                dst: slot(1)?,
                address: slot(2)?,
                next: slot(3)?,
            }),
            35 => Ok(Op::SenseOwnCredits {
                dst: slot(1)?,
                next: slot(2)?,
            }),
            36 => Ok(Op::LessThan { dst: slot(1)?, lhs: slot(2)?, rhs: slot(3)?, next: slot(4)? }),
            _ => Err("unknown opcode tag".into()),
        }
    }
}

