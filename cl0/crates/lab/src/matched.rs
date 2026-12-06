use super::*;

impl Laboratory {
    /// Condition order is a record of experimental order, not a world stimulus.
    /// Every run is based on the exact same pre-intervention snapshot.
    /// Rejected interventions are recorded; a rejected action is not silently applied.
    pub fn run_matched(
        &mut self,
        initial: &World,
        conditions: &[Condition],
        limit: usize,
        source_revision: &str,
    ) -> Result<Vec<RecordedRun>, LabError> {
        Self::validate_inputs(initial, conditions.len(), limit, source_revision)?;
        let initial_json = serde_json::to_string(initial)?;
        if initial_json.len() > MAX_INITIAL_SNAPSHOT_BYTES {
            return Err(LabError::Integrity(
                "initial snapshot exceeds size limit".into(),
            ));
        }
        let initial_sha256 = hash_bytes(initial_json.as_bytes());
        let transaction = self.conn.transaction()?;
        let mut runs = Vec::with_capacity(conditions.len());
        for condition in conditions {
            let mut world: World = serde_json::from_str(&initial_json)?;
            for intervention in &condition.interventions {
                // Rejections are part of the experiment and can be audited.
                let _ = world.intervene(intervention.clone());
            }
            let attempts = world.run(limit);
            let final_json = serde_json::to_string(&world)?;
            let final_sha256 = hash_bytes(final_json.as_bytes());
            let interventions_json = serde_json::to_string(&condition.interventions)?;
            transaction.execute(
                "INSERT INTO runs (schema_version,source_revision,condition,initial_sha256,initial_json,interventions_json,attempt_limit,attempts,final_sha256,final_json)
                 VALUES (1,?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    source_revision, condition.label, initial_sha256, initial_json,
                    interventions_json, limit as i64, attempts as i64,
                    final_sha256, final_json
                ],
            )?;
            runs.push(RecordedRun {
                id: transaction.last_insert_rowid(),
                label: condition.label.clone(),
                initial_sha256: initial_sha256.clone(),
                final_sha256,
                attempts,
                world,
            });
        }
        transaction.commit()?;
        Ok(runs)
    }

    /// Rebuild the exact world state from its saved baseline and interventions;
    /// compare full event history and final state via canonical JSON and SHA-256.
    pub fn verify_replay(&self, id: i64) -> Result<bool, LabError> {
        let row = self.conn.query_row(
            "SELECT schema_version,source_revision,initial_sha256,initial_json,interventions_json,attempt_limit,attempts,final_sha256,final_json
             FROM runs WHERE id=?1", [id],
            |row| Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
            )),
        )?;
        let (
            version,
            revision,
            initial_hash,
            initial_json,
            interventions_json,
            limit,
            attempts,
            final_hash,
            final_json,
        ) = row;
        if version != 1
            || revision.is_empty()
            || limit < 0
            || attempts < 0
            || limit as u64 > MAX_EXPERIMENT_ATTEMPTS as u64
        {
            return Ok(false);
        }
        if hash_bytes(initial_json.as_bytes()) != initial_hash
            || hash_bytes(final_json.as_bytes()) != final_hash
        {
            return Ok(false);
        }
        let mut world: World = serde_json::from_str(&initial_json)?;
        let interventions: Vec<Intervention> = serde_json::from_str(&interventions_json)?;
        for intervention in interventions {
            let _ = world.intervene(intervention);
        }
        let observed = world.run(limit as usize);
        let reconstructed = serde_json::to_string(&world)?;
        Ok(observed == attempts as usize && reconstructed == final_json)
    }
}
