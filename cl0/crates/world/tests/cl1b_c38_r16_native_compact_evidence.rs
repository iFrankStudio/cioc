//! C38-R16 native reusable sample loop and evidence-directed validation. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r16_compact_evidence/producer.rs");
include!("c38_r16_compact_evidence/buyer.rs");
include!("c38_r16_compact_evidence/trial.rs");
include!("c38_r16_compact_evidence/experiment.rs");
