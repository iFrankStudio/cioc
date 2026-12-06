//! C38-R19 native shadow local-repair comparator and tariff payback. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r19_shadow_return/producer.rs");
include!("c38_r19_shadow_return/buyer.rs");
include!("c38_r19_shadow_return/trial.rs");
include!("c38_r19_shadow_return/experiment.rs");
