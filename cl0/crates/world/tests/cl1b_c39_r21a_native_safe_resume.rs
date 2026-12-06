//! C39-R21a: paid resource sensing, safe-point suspension and ambient-pool resumption.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CHUNK: u64 = 100_000;
const TOTAL: u64 = 2_400_000;
const DRAW: usize = 980;
include!("c39_r21a_safe_resume/actor.rs");
include!("c39_r21a_safe_resume/trial.rs");
include!("c39_r21a_safe_resume/experiment.rs");
