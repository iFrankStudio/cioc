//! C38-R22 native prospective demand gate. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r22_demand_gate/producer.rs");
include!("c38_r22_demand_gate/buyer.rs");
include!("c38_r22_demand_gate/trial.rs");
include!("c38_r22_demand_gate/experiment.rs");
