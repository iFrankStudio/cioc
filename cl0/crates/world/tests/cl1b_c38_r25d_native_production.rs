//! C38-R25d native equal-spacing production pilot, based on R24 finite differences. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r25d_production/producer.rs");
include!("c38_r25d_production/buyer.rs");
include!("c38_r25d_production/trial.rs");
include!("c38_r25d_production/experiment.rs");
