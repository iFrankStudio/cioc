//! R25p retained knowledge, no new substrate law.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25p_retention/producer.rs");
include!("c38_r25p_retention/buyer.rs");
include!("c38_r25p_retention/trial.rs");
include!("c38_r25p_retention/experiment.rs");
