//! C38-R14 native finite-difference model order selection. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r14_model_order/producer.rs");
include!("c38_r14_model_order/buyer.rs");
include!("c38_r14_model_order/trial.rs");
include!("c38_r14_model_order/experiment.rs");
