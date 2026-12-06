//! C39-R22b: same-PID recognition evidence memory across task epochs.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 64_000_000;
// Keep the integration target and test name stable; frozen graph fragments
// retain their original PC addresses in c39_recognition/.
include!("c39_recognition/actor.rs");
include!("c39_recognition/common.rs");
include!("c39_recognition/experiment.rs");
