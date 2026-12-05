#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Const {
        dst: usize,
        value: i64,
        next: usize,
    },
    Add {
        dst: usize,
        lhs: usize,
        rhs: usize,
        next: usize,
    },
    Sub {
        dst: usize,
        lhs: usize,
        rhs: usize,
        next: usize,
    },
    /// Generic paid signed comparison: dst=1 iff lhs<rhs, else 0.
    LessThan { dst: usize, lhs: usize, rhs: usize, next: usize },
    Read {
        dst: usize,
        address: usize,
        next: usize,
    },
    /// Generic paid observation of the last writer of an arbitrary data cell.
    /// 0 = environment, positive = process id, -1 = disabled or absent.
    /// Source trust is NOT a fitness, truth or repair oracle.
    ReadLastWriter {
        dst: usize,
        address: usize,
        next: usize,
    },
    Write {
        address: usize,
        value: usize,
        next: usize,
    },
    Branch {
        test: usize,
        nonzero: usize,
        zero: usize,
    },
    PatchNext {
        node: usize,
        target: usize,
        next: usize,
    },
    ReadNext {
        dst: usize,
        node: usize,
        next: usize,
    },
    CloneNode {
        dst: usize,
        source: usize,
        next: usize,
    },
    PatchConst {
        node: usize,
        value: usize,
        next: usize,
    },
    Delete {
        address: usize,
        next: usize,
    },
    GraphNew {
        dst: usize,
        next: usize,
    },
    GraphCopyNode {
        graph: usize,
        source: usize,
        dst: usize,
        next: usize,
    },
    /// Generic local-address transport: copied control edges are normalized
    /// into the destination graph (environmental language affordance, NOT repair).
    GraphCopyNodeLocal {
        graph: usize,
        source: usize,
        dst: usize,
        next: usize,
    },
    GraphSetNext {
        graph: usize,
        node: usize,
        target: usize,
        next: usize,
    },
    GraphSetConst {
        graph: usize,
        node: usize,
        value: usize,
        next: usize,
    },
    GraphReadNext {
        dst: usize,
        graph: usize,
        node: usize,
        next: usize,
    },
    GraphDrop {
        graph: usize,
        next: usize,
    },
    GraphLaunch {
        graph: usize,
        credits: usize,
        dst: usize,
        next: usize,
    },
    GraphEncode {
        graph: usize,
        address: usize,
        dst: usize,
        next: usize,
    },
    GraphGrantRead {
        graph: usize,
        reader: usize,
        next: usize,
    },
    GraphRevokeRead {
        graph: usize,
        reader: usize,
        next: usize,
    },
    GraphReadTag {
        dst: usize,
        graph: usize,
        node: usize,
        next: usize,
    },
    DrawCompute {
        amount: usize,
        next: usize,
    },
    /// Generic paid observation of neutral shared-pool compute.
    /// Not a reward oracle, compute source, or zero-credit wake-up instruction.
    SenseComputePool {
        dst: usize,
        next: usize,
    },
    /// Ordinary paid observation of this process's private remaining
    /// instruction credits *after* the scheduler has charged this instruction.
    /// Never reports future reward, another process's credits, or compute from
    /// the neutral ambient pool. Tag 35 is append-only; tag 34 remains unknown.
    SenseOwnCredits {
        dst: usize,
        next: usize,
    },
    /// Paid nonblocking transfer; success written to a register, never pool-paid.
    TryDrawCompute {
        amount: usize,
        dst: usize,
        next: usize,
    },
    ReturnCompute {
        amount: usize,
        next: usize,
    },
    TransferCompute {
        recipient: usize,
        amount: usize,
        next: usize,
    },
    GraphReadField {
        graph: usize,
        node: usize,
        field: usize,
        next: usize,
    },
    GraphReplace {
        graph: usize,
        node: usize,
        address: usize,
        next: usize,
    },
    /// Copy code across graph objects with explicit read/owner boundaries.
    GraphCopyFrom {
        target: usize,
        source: usize,
        node: usize,
        next: usize,
    },
    /// Transfer graph ownership; recipient must be an existing process.
    GraphTransfer {
        graph: usize,
        recipient: usize,
        next: usize,
    },
    Halt,
}

