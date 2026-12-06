//! C38-R10 native diagnostic scale selection and global repair. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r10_diagnostic_scale/producer.rs");
include!("c38_r10_diagnostic_scale/buyer.rs");
include!("c38_r10_diagnostic_scale/trial.rs");
include!("c38_r10_diagnostic_scale/experiment.rs");
