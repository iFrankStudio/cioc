#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub nodes: Vec<Op>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Process {
    pub id: ProcessId,
    pub code: Program,
    pub pc: usize,
    pub registers: [i64; REGISTERS],
    pub credits: u64,
    pub stopped: bool,
}

impl Process {
    pub fn new(id: ProcessId, nodes: Vec<Op>, credits: u64) -> Self {
        Self {
            id,
            code: Program { nodes },
            pc: 0,
            registers: [0; REGISTERS],
            credits,
            stopped: false,
        }
    }
}

