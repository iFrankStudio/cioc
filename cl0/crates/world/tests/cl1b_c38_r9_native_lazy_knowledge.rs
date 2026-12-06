//! C38-R9 native bounded lazy knowledge and changing targets. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r9_lazy_knowledge/producer.rs");
include!("c38_r9_lazy_knowledge/buyer.rs");
include!("c38_r9_lazy_knowledge/trial.rs");
include!("c38_r9_lazy_knowledge/experiment.rs");
