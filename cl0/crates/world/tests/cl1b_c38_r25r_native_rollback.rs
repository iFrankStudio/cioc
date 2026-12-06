//! R25r native failure-triggered policy rollback.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25r_rollback/producer.rs");
include!("c38_r25r_rollback/buyer.rs");
include!("c38_r25r_rollback/trial.rs");
include!("c38_r25r_rollback/experiment.rs");
