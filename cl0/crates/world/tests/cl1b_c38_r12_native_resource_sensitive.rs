//! C38-R12 native resource-sensitive knowledge organization. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r12_resource_sensitive/producer.rs");
include!("c38_r12_resource_sensitive/buyer.rs");
include!("c38_r12_resource_sensitive/trial.rs");
include!("c38_r12_resource_sensitive/experiment.rs");
