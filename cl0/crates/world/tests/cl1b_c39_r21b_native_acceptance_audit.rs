//! C39-R21b paid independent pre-acceptance audit.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 2_400_000;
include!("c39_r21b_acceptance_audit/actor.rs");
include!("c39_r21b_acceptance_audit/common.rs");
include!("c39_r21b_acceptance_audit/experiment.rs");
