//! C38-R20 native knowledge reuse scale and lazy materialization. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r20_reuse_scale/producer.rs");
include!("c38_r20_reuse_scale/buyer.rs");
include!("c38_r20_reuse_scale/trial.rs");
include!("c38_r20_reuse_scale/experiment.rs");
