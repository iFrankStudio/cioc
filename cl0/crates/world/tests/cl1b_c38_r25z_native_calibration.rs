//! R25z initial paid response measurement and self-patched task granularity.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Keep the integration target, test name, and frozen graph semantics unchanged.
include!("c38_r25z_calibration/producer.rs");
include!("c38_r25z_calibration/buyer.rs");
include!("c38_r25z_calibration/trial.rs");
include!("c38_r25z_calibration/experiment.rs");
