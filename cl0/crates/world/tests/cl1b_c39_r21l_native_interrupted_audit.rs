//! C39-R21l: staged ambient compute supply during risk-triggered repair and audit.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const TOTAL: u64 = 8_000_000;
const INITIAL: u64 = 1_200_000;
const CHUNK: u64 = 200_000;
const DRAWS: [usize; 3] = [1691, 1711, 1731];
include!("c39_r21l_interrupted_audit/actor.rs");
include!("c39_r21jk_shared/common.rs");
include!("c39_r21l_interrupted_audit/trial.rs");
include!("c39_r21l_interrupted_audit/experiment.rs");
