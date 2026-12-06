//! R25u paid model-consistency attribution before failure-memory expansion.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25u_attribution/producer.rs");
include!("c38_r25u_attribution/buyer.rs");
include!("c38_r25u_attribution/trial.rs");
include!("c38_r25u_attribution/experiment.rs");
