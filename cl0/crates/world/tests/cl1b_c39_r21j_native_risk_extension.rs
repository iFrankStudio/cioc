//! C39-R21j: paid history-triggered audit frontier extension.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 8_000_000;
include!("c39_r21jk_shared/actor.rs");
include!("c39_r21jk_shared/common.rs");
include!("c39_r21j_risk_extension/experiment.rs");
