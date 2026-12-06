//! External research instrumentation. None of these functions are visible to CIL.
use cl0_world::{Intervention, World};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{error::Error, fmt, path::Path};

#[derive(Debug)]
pub enum LabError {
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
    Integrity(String),
}

impl fmt::Display for LabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(e) => write!(f, "SQLite: {e}"),
            Self::Json(e) => write!(f, "JSON: {e}"),
            Self::Integrity(e) => write!(f, "integrity: {e}"),
        }
    }
}
impl Error for LabError {}
impl From<rusqlite::Error> for LabError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}
impl From<serde_json::Error> for LabError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub label: String,
    pub interventions: Vec<Intervention>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledAction {
    /// Number of successful world instruction attempts before the intervention.
    /// Actions at the same offset execute in their listed order.
    pub after_attempts: usize,
    pub action: Intervention,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledCondition {
    pub label: String,
    pub actions: Vec<ScheduledAction>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpochAction {
    /// Environment epoch index; independent of how many CIL instructions run.
    pub epoch: usize,
    pub action: Intervention,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpochCondition {
    pub label: String,
    pub actions: Vec<EpochAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedEpochRun {
    pub id: i64,
    pub label: String,
    pub initial_sha256: String,
    pub final_sha256: String,
    pub attempts_by_epoch: Vec<usize>,
    pub world: World,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedRun {
    pub id: i64,
    pub label: String,
    pub initial_sha256: String,
    pub final_sha256: String,
    pub attempts: usize,
    pub world: World,
}

pub struct Laboratory {
    conn: Connection,
}

pub const MAX_EXPERIMENT_ATTEMPTS: usize = 1_000_000;
pub const MAX_EXPERIMENT_CONDITIONS: usize = 256;
pub const MAX_INITIAL_SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;

pub fn hash_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

mod epochs;
mod matched;
mod scheduled;
mod storage;

impl Laboratory {
    fn validate_inputs(
        initial: &World,
        conditions: usize,
        limit: usize,
        revision: &str,
    ) -> Result<(), LabError> {
        if revision.is_empty()
            || conditions == 0
            || conditions > MAX_EXPERIMENT_CONDITIONS
            || limit > MAX_EXPERIMENT_ATTEMPTS
            || initial.format_version() != 1
        {
            return Err(LabError::Integrity(
                "invalid experiment revision, format or bounds".into(),
            ));
        }
        Ok(())
    }

    pub fn scheduled_count(&self) -> Result<i64, LabError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM scheduled_runs", [], |row| row.get(0))?)
    }

    pub fn count(&self) -> Result<i64, LabError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM runs", [], |row| row.get(0))?)
    }
}

#[cfg(test)]
mod tests;
