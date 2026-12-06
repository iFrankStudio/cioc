//! C39-R21f: native forward rival audit with region certificate.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 8_000_000;
include!("c39_r21f_directed_audit/actor.rs");
include!("c39_r21f_directed_audit/common.rs");
include!("c39_r21f_directed_audit/experiment.rs");
