//! C38-R15 native alternate-window finite differences and failed-diagnosis protection. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r15_robust_windows/producer.rs");
include!("c38_r15_robust_windows/buyer.rs");
include!("c38_r15_robust_windows/trial.rs");
include!("c38_r15_robust_windows/experiment.rs");
