//! C38-R21 native equal-service-cost reuse boundary. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
include!("c38_r21_reuse_boundary/producer.rs");
include!("c38_r21_reuse_boundary/buyer.rs");
include!("c38_r21_reuse_boundary/trial.rs");
include!("c38_r21_reuse_boundary/experiment.rs");
