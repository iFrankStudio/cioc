//! C38-R23 native event-driven error evidence and cost gate. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r23_error_gate/producer.rs");
include!("c38_r23_error_gate/buyer.rs");
include!("c38_r23_error_gate/trial.rs");
include!("c38_r23_error_gate/experiment.rs");
