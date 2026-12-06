//! C38-R13 native affine re-identification under slope changes. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r13_affine_reidentification/producer.rs");
include!("c38_r13_affine_reidentification/buyer.rs");
include!("c38_r13_affine_reidentification/trial.rs");
include!("c38_r13_affine_reidentification/experiment.rs");
