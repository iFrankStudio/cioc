//! R25t native monotone failure memory constraining self-patched scope.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25t_failure_memory/producer.rs");
include!("c38_r25t_failure_memory/buyer.rs");
include!("c38_r25t_failure_memory/trial.rs");
include!("c38_r25t_failure_memory/experiment.rs");
