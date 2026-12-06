//! R25n bounded reuse-budget proxy. All agent operations are paid CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25n_reuse_budget/producer.rs");
include!("c38_r25n_reuse_budget/buyer.rs");
include!("c38_r25n_reuse_budget/trial.rs");
include!("c38_r25n_reuse_budget/experiment.rs");
