//! R25w speculative double-buffer materialization during paid anchor response.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25w_overlap/producer.rs");
include!("c38_r25w_overlap/buyer.rs");
include!("c38_r25w_overlap/trial.rs");
include!("c38_r25w_overlap/experiment.rs");
