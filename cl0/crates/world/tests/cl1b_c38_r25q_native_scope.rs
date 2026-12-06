//! R25q native self-patched support-based prefix, no new substrate law.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25q_scope/producer.rs");
include!("c38_r25q_scope/buyer.rs");
include!("c38_r25q_scope/trial.rs");
include!("c38_r25q_scope/experiment.rs");
