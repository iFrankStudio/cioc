//! CL-0 Stage 1: deterministic mechanics only. No hardcoded organism, repair or fitness.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type ProcessId = u64;
pub type CellKey = i64;
pub const REGISTERS: usize = 4;
pub const WORLD_FORMAT_VERSION: u32 = 1;

// The world remains a single crate-level namespace: textual inclusion keeps
// private helpers, public type paths, serde defaults and existing unit-test
// identifiers stable while isolating implementation responsibilities.
// Opcode tags and graph addresses must not change in structural refactors.

include!("opcode/definition.rs");
include!("opcode/encode_and_edges.rs");
include!("opcode/decode.rs");
include!("model/process.rs");
include!("model/events.rs");
include!("model/world_state.rs");

include!("runtime/configuration.rs");
include!("runtime/intervention.rs");
include!("runtime/scheduler.rs");
include!("runtime/instructions.rs");
include!("runtime/compute.rs");
include!("runtime/graph.rs");

#[cfg(test)]
mod tests;
include!("tests/abi_contracts.rs");
