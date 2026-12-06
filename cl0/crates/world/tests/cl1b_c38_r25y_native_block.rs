//! R25y one paid block checkpoint with endogenous edge and bound patches.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25y_block/producer.rs");
include!("c38_r25y_block/buyer.rs");
include!("c38_r25y_block/trial.rs");
include!("c38_r25y_block/experiment.rs");
