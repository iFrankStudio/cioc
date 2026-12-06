//! R25s native re-exploration after one full refresh.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25s_reopen/producer.rs");
include!("c38_r25s_reopen/buyer.rs");
include!("c38_r25s_reopen/trial.rs");
include!("c38_r25s_reopen/experiment.rs");
