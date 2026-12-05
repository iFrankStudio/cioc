#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphObject {
    pub owner: ProcessId,
    pub nodes: Vec<Op>,
    #[serde(default)]
    pub readers: BTreeSet<ProcessId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct World {
    #[serde(default = "default_world_format_version")]
    format_version: u32,
    processes: BTreeMap<ProcessId, Process>,
    cells: BTreeMap<CellKey, i64>,
    storage_limit: usize,
    max_nodes_per_process: usize,
    /// Optional common allocation cap: all executable nodes plus shared cells.
    total_storage_limit: Option<usize>,
    /// Versioned opt-in accounting for process headers and graph reader entries.
    #[serde(default)]
    strict_accounting: bool,
    /// Environment-held computation credits; transfers preserve the total inventory.
    #[serde(default)]
    compute_pool: u64,
    /// Opt-in neutral lifetime law: successful Halt can release unencumbered executable storage.
    #[serde(default, skip_serializing_if = "is_false")]
    reclaim_halted_processes: bool,
    /// Generic, opt-in substrate rule: a zero-credit actor may attempt its own
    /// next DrawCompute using one world-pool credit as the instruction charge.
    /// Not equivalent to an actor-targeted host refill or autonomous energy creation.
    #[serde(default, skip_serializing_if = "is_false")]
    pool_paid_draw: bool,
    /// Generic opt-in environment physics: any ordinary native instruction
    /// may spend ONE neutral shared compute unit at zero local credits.
    /// Does not bypass traps, stop states, or affordability for DrawCompute.
    #[serde(default, skip_serializing_if = "is_false")]
    pool_paid_all_instructions: bool,
    /// Generic opt-in world physics: insufficient valid native Draw waits without stopping.
    /// No credits are created; each attempted Draw is still charged.
    #[serde(default, skip_serializing_if = "is_false")]
    recoverable_draw_shortage: bool,
    /// Opt-in matched experimental law: charge native executable-code edit attempts
    /// without allowing their code/edge changes. Never enabled in legacy worlds.
    #[serde(default, skip_serializing_if = "is_false")]
    native_code_edits_disabled: bool,
    /// Opt-in causal-control physics: suppress PatchNext alone, leaving GraphCopyNode
    /// and native reproduction operational. Disabled by default for old worlds.
    #[serde(default, skip_serializing_if = "is_false")]
    native_patchnext_disabled: bool,
    /// Opt-in, narrowly scoped researcher counterfactual for a specific
    /// process/PC/write-key/write-value. Default None preserves original physics.
    /// The native Write still validates and consumes its ordinary compute fee.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_write_suppression: Option<(ProcessId, usize, CellKey, i64)>,
    /// Researcher-only paid PatchConst effect suppression at one precise process/PC/target.
    /// Default None: original paid code mutation physics is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_patchconst_suppression: Option<(ProcessId, usize, usize)>,
    /// Observer-only event detail for native PatchNext; default off to preserve
    /// the original hash-serialized world semantics in older studies.
    #[serde(default, skip_serializing_if = "is_false")]
    trace_native_executable_edits: bool,
    /// Opt-in identity-neutral finite provenance: one priced storage unit
    /// for each existing data-cell last-writer slot. Historical event log
    /// stays lab-only; a guest sees only its latest recorded writer.
    #[serde(default, skip_serializing_if = "is_false")]
    cell_write_provenance_enabled: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cell_last_writer: BTreeMap<CellKey, i64>,
    #[serde(default)]
    graph_objects: BTreeMap<u64, GraphObject>,
    #[serde(default = "default_graph_id")]
    next_graph_id: u64,
    #[serde(default = "default_process_id")]
    next_process_id: u64,
    cursor: Option<ProcessId>,
    tick: u64,
    events: Vec<Event>,
    /// Transient provenance for the current successful instruction only.
    #[serde(skip)]
    pending_transition: Option<EventKind>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Intervention {
    Disable {
        process: ProcessId,
    },
    SetCredits {
        process: ProcessId,
        credits: u64,
    },
    SetCell {
        key: CellKey,
        value: i64,
    },
    SetComputePool {
        credits: u64,
    },
    PatchEdge {
        process: ProcessId,
        node: usize,
        next: usize,
    },
    /// Explicit researcher-side structural ablation, never native CIL.
    DropGraph {
        graph: u64,
    },
    /// External injection of an already allocated but currently absent graph.
    /// This is a laboratory positive control, never a native CIL primitive.
    PutGraph {
        graph: u64,
        object: GraphObject,
    },
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn default_world_format_version() -> u32 {
    WORLD_FORMAT_VERSION
}
fn default_graph_id() -> u64 {
    1
}
fn default_process_id() -> u64 {
    1
}

