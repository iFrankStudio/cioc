//! C39-R20b: register-resident evaluation and fixed-probe control.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 8_000_000;
include!("c39_r20b_eval_gate/actor.rs");
include!("c39_r20b_eval_gate/trial.rs");
include!("c39_r20b_eval_gate/experiment.rs");
