use super::*;

impl Laboratory {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, LabError> {
        Self::from_connection(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Self, LabError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Self, LabError> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS runs (
               id INTEGER PRIMARY KEY,
               schema_version INTEGER NOT NULL,
               source_revision TEXT NOT NULL,
               condition TEXT NOT NULL,
               initial_sha256 TEXT NOT NULL,
               initial_json TEXT NOT NULL,
               interventions_json TEXT NOT NULL,
               attempt_limit INTEGER NOT NULL,
               attempts INTEGER NOT NULL,
               final_sha256 TEXT NOT NULL,
               final_json TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_runs_initial ON runs(initial_sha256);
             CREATE TABLE IF NOT EXISTS scheduled_runs (
               id INTEGER PRIMARY KEY,
               schema_version INTEGER NOT NULL,
               source_revision TEXT NOT NULL,
               condition TEXT NOT NULL,
               initial_sha256 TEXT NOT NULL,
               initial_json TEXT NOT NULL,
               actions_json TEXT NOT NULL,
               attempt_limit INTEGER NOT NULL,
               attempts INTEGER NOT NULL,
               final_sha256 TEXT NOT NULL,
               final_json TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_scheduled_initial
               ON scheduled_runs(initial_sha256);
             CREATE TABLE IF NOT EXISTS scheduled_checkpoints (
               run_id INTEGER NOT NULL REFERENCES scheduled_runs(id),
               ordinal INTEGER NOT NULL,
               after_attempts INTEGER NOT NULL,
               state_sha256 TEXT NOT NULL,
               state_json TEXT NOT NULL,
               PRIMARY KEY (run_id, ordinal)
             );
             CREATE TABLE IF NOT EXISTS epoch_runs (
               id INTEGER PRIMARY KEY,
               schema_version INTEGER NOT NULL,
               source_revision TEXT NOT NULL,
               condition TEXT NOT NULL,
               initial_sha256 TEXT NOT NULL,
               initial_json TEXT NOT NULL,
               actions_json TEXT NOT NULL,
               epoch_count INTEGER NOT NULL,
               quota INTEGER NOT NULL,
               attempts_json TEXT NOT NULL,
               final_sha256 TEXT NOT NULL,
               final_json TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_epoch_runs_initial ON epoch_runs(initial_sha256);
             CREATE TABLE IF NOT EXISTS epoch_snapshots (
               run_id INTEGER NOT NULL REFERENCES epoch_runs(id),
               epoch INTEGER NOT NULL,
               state_sha256 TEXT NOT NULL,
               state_json TEXT NOT NULL,
               PRIMARY KEY (run_id, epoch)
             );",
        )?;
        Ok(Self { conn })
    }
}
