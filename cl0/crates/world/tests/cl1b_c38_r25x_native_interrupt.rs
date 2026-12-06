//! R25x paid interruption of speculative knowledge construction.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25x_interrupt/producer.rs");
include!("c38_r25x_interrupt/buyer.rs");
include!("c38_r25x_interrupt/trial.rs");
include!("c38_r25x_interrupt/experiment.rs");
