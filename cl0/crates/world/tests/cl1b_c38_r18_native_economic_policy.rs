//! C38-R18 native measured economic policy selection. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r18_economic_policy/producer.rs");
include!("c38_r18_economic_policy/buyer.rs");
include!("c38_r18_economic_policy/trial.rs");
include!("c38_r18_economic_policy/experiment.rs");
