//! C38-R17 native provisional production evidence and deferred admission. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r17_provisional/producer.rs");
include!("c38_r17_provisional/buyer.rs");
include!("c38_r17_provisional/trial.rs");
include!("c38_r17_provisional/experiment.rs");
