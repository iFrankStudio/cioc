//! C39-R20c: bounded candidate execution chains, eager versus lazy compilation.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 8_000_000;
include!("c39_r20cd_shared/actor.rs");
include!("c39_r20c_lazy_compile/common.rs");
include!("c39_r20c_lazy_compile/experiment.rs");
