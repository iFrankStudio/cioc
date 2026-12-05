#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    External,
    Internal(ProcessId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    Loaded,
    Executed,
    /// Charged but unfulfilled native Draw, only with opt-in recoverable world law.
    DrawDeferred {
        requested: u64,
        available: u64,
    },
    Halted,
    Trapped(String),
    Intervened(String),
    InterventionRejected(String),
    GraphCopied {
        source_graph: u64,
        source_owner: ProcessId,
        source_node: usize,
        target_graph: u64,
        target_owner: ProcessId,
        new_node: usize,
    },
    GraphTransferred {
        graph: u64,
        former_owner: ProcessId,
        new_owner: ProcessId,
    },
    /// Observer-only successful native shared-cell read.
    CellRead {
        key: CellKey,
        value: i64,
    },
    /// Observer-only trace of a paid, generic CIL last-writer observation.
    /// This is a substrate provenance sensor, not a verdict about correctness.
    CellWriterSensed {
        key: CellKey,
        writer: i64,
    },
    /// Observer-only trace of a real charged native pool observation.
    ComputePoolSensed {
        available: u64,
    },
    /// Observer-only exact charged resource result; CIL receives register flag.
    ComputeDrawTried {
        requested: u64,
        available_before: u64,
        success: bool,
    },
    /// Observer-only successful native shared-cell write.
    CellWritten {
        key: CellKey,
        value: i64,
    },
    /// Researcher-only matched causal control: a valid native Write consumed
    /// its original instruction fee and advanced PC, but its single specified
    /// shared-cell state effect was suppressed. Not visible to guest CIL.
    NativeCellWriteSuppressed {
        key: CellKey,
        value: i64,
    },
    /// Observer-only exact result of a successful native graph opcode-tag read.
    GraphTagRead {
        graph: u64,
        owner: ProcessId,
        node: usize,
        tag: i64,
    },
    /// Observer-only exact result of a successful native graph descriptor-field read.
    GraphFieldRead {
        graph: u64,
        owner: ProcessId,
        node: usize,
        field: usize,
        word: i64,
    },
    /// Successful resource-accounted movement of graph code into an executable child.
    GraphLaunched {
        source_graph: u64,
        parent_process: ProcessId,
        child_process: ProcessId,
        transferred_credits: u64,
        moved_nodes: usize,
    },
    /// Successful generic decoding of an existing shared-cell descriptor into a new node.
    GraphEncoded {
        graph: u64,
        owner: ProcessId,
        new_node: usize,
        descriptor_base: i64,
        descriptor: [i64; 5],
    },
    /// Successful generic replacement using five shared-cell descriptor words.
    GraphReplaced {
        graph: u64,
        owner: ProcessId,
        node: usize,
        descriptor_base: i64,
        descriptor: [i64; 5],
    },
    /// A native edit opcode consumed its ordinary instruction charge but had no code effect
    /// under the researcher-selected mutation-disabled control world.
    NativeCodeEditSuppressed {
        opcode_tag: i64,
    },
    /// Opt-in observer-only native edit trace; native actor PC is on the event.
    ExecutableEdgePatched {
        node: usize,
        before: usize,
        after: usize,
    },
    /// Observer-only successful graph allocation.
    GraphCreated {
        graph: u64,
        owner: ProcessId,
    },
    /// Successful node copy from an existing process's executable code.
    GraphNodeCopied {
        graph: u64,
        owner: ProcessId,
        source_process: ProcessId,
        source_node: usize,
        new_node: usize,
    },
    /// Explicit native local-address-copy event: VM automatically relocates
    /// copied edges; this is not a self-repair or an independent organism.
    GraphNodeCopiedLocal {
        graph: u64,
        owner: ProcessId,
        source_process: ProcessId,
        source_node: usize,
        new_node: usize,
    },
    /// Successful generic graph node edit; does not imply effective novelty.
    GraphNodeEdited {
        graph: u64,
        owner: ProcessId,
        node: usize,
        edit: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub origin: Origin,
    pub process: ProcessId,
    pub pc: usize,
    pub kind: EventKind,
    pub credits_after: u64,
    /// True only when the world's opt-in shared-pool rule paid this native Draw attempt.
    #[serde(default, skip_serializing_if = "is_false")]
    pub pool_paid_attempt: bool,
}

