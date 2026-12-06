//! R25o lazy materialization with paid deletion and verified publication.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25o_lazy_knowledge/producer.rs");
include!("c38_r25o_lazy_knowledge/buyer.rs");
include!("c38_r25o_lazy_knowledge/trial.rs");
include!("c38_r25o_lazy_knowledge/experiment.rs");
