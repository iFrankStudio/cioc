//! C39-R21g: refutation feedback and bounded hypothesis replacement.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 8_000_000;
include!("c39_r21gh_shared/actor.rs");
include!("c39_r21h_repair_transfer/common.rs");
include!("c39_r21h_repair_transfer/experiment.rs");
