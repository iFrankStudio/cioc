//! C38-R24 native experience-derived finite differences. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r24_experience_fit/producer.rs");
include!("c38_r24_experience_fit/buyer.rs");
include!("c38_r24_experience_fit/trial.rs");
include!("c38_r24_experience_fit/experiment.rs");
