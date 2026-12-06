//! R25h native laboratory fork validation. No new world law or guest fork ability.
use cl0_world::{EventKind, Intervention, Op, Process, World};
use serde_json::{json, Value};
const B: u64 = 300000;
const INITIAL: u64 = 100000;
include!("c38_r25h_counterfactual/producer.rs");
include!("c38_r25h_counterfactual/buyer.rs");
include!("c38_r25h_counterfactual/trial.rs");
include!("c38_r25h_counterfactual/experiment.rs");
