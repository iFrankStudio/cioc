//! C38-R11 native layered knowledge and robust anchor diagnosis. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
// Preserve the original integration target and frozen graph semantics.
include!("c38_r11_layered_knowledge/producer.rs");
include!("c38_r11_layered_knowledge/buyer.rs");
include!("c38_r11_layered_knowledge/trial.rs");
include!("c38_r11_layered_knowledge/experiment.rs");
