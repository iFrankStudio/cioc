//! C38-R8 native materialized model and local repair. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r8_materialized_affine/producer.rs");
include!("c38_r8_materialized_affine/buyer.rs");
include!("c38_r8_materialized_affine/trial.rs");
include!("c38_r8_materialized_affine/experiment.rs");
