//! C39-R20a: native bounded two-hypothesis search with active witness feedback.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 8_000_000;
include!("c39_r20a_active_pool/actor.rs");
include!("c39_r20a_active_pool/trial.rs");
include!("c39_r20a_active_pool/experiment.rs");
