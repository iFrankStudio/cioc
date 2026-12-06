use super::*;

impl Laboratory {
    fn validate_epoch_plan(actions: &[EpochAction], epochs: usize) -> Result<(), LabError> {
        let mut previous = 0;
        for item in actions {
            if item.epoch >= epochs || item.epoch < previous {
                return Err(LabError::Integrity(
                    "invalid or unsorted epoch action".into(),
                ));
            }
            previous = item.epoch;
        }
        if actions.len() > 1024 {
            return Err(LabError::Integrity("too many epoch actions".into()));
        }
        Ok(())
    }

    /// The environment advances independently from CIL progress. Every epoch
    /// runs its external actions even if the world has become inert.
    fn execute_epochs(
        world: &mut World,
        epochs: usize,
        quota: usize,
        actions: &[EpochAction],
    ) -> (Vec<usize>, Vec<(String, String)>) {
        let mut index = 0;
        let mut attempts = Vec::with_capacity(epochs);
        let mut snapshots = Vec::with_capacity(epochs);
        for epoch in 0..epochs {
            while index < actions.len() && actions[index].epoch == epoch {
                let _ = world.intervene(actions[index].action.clone());
                index += 1;
            }
            attempts.push(world.run(quota));
            let json = serde_json::to_string(world).expect("world snapshot serializable");
            snapshots.push((hash_bytes(json.as_bytes()), json));
        }
        (attempts, snapshots)
    }

    /// Experimental epochs are external observation opportunities, not world
    /// instruction attempts. The same initial serialized world is forked for
    /// every matched condition. All post-epoch states are persisted.
    pub fn run_epochs(
        &mut self,
        initial: &World,
        conditions: &[EpochCondition],
        epochs: usize,
        quota: usize,
        source_revision: &str,
    ) -> Result<Vec<RecordedEpochRun>, LabError> {
        if epochs == 0 || epochs > 128 || quota == 0 {
            return Err(LabError::Integrity("invalid epoch count or quota".into()));
        }
        let limit = epochs
            .checked_mul(quota)
            .ok_or_else(|| LabError::Integrity("epoch attempt bound overflow".into()))?;
        Self::validate_inputs(initial, conditions.len(), limit, source_revision)?;
        for condition in conditions {
            Self::validate_epoch_plan(&condition.actions, epochs)?;
        }
        let initial_json = serde_json::to_string(initial)?;
        if initial_json.len() > MAX_INITIAL_SNAPSHOT_BYTES {
            return Err(LabError::Integrity(
                "initial snapshot exceeds size limit".into(),
            ));
        }
        let initial_sha256 = hash_bytes(initial_json.as_bytes());
        let transaction = self.conn.transaction()?;
        let mut results = Vec::with_capacity(conditions.len());
        for condition in conditions {
            let mut world: World = serde_json::from_str(&initial_json)?;
            let (attempts_by_epoch, snapshots) =
                Self::execute_epochs(&mut world, epochs, quota, &condition.actions);
            let (final_sha256, final_json) = snapshots.last().expect("nonzero epochs").clone();
            transaction.execute(
                "INSERT INTO epoch_runs (
                    schema_version,source_revision,condition,initial_sha256,
                    initial_json,actions_json,epoch_count,quota,attempts_json,
                    final_sha256,final_json
                 ) VALUES (1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![
                    source_revision,
                    condition.label,
                    initial_sha256,
                    initial_json,
                    serde_json::to_string(&condition.actions)?,
                    epochs as i64,
                    quota as i64,
                    serde_json::to_string(&attempts_by_epoch)?,
                    final_sha256,
                    final_json,
                ],
            )?;
            let run_id = transaction.last_insert_rowid();
            for (epoch, (sha, json)) in snapshots.iter().enumerate() {
                transaction.execute(
                    "INSERT INTO epoch_snapshots (run_id,epoch,state_sha256,state_json)
                     VALUES (?1,?2,?3,?4)",
                    params![run_id, epoch as i64, sha, json],
                )?;
            }
            results.push(RecordedEpochRun {
                id: run_id,
                label: condition.label.clone(),
                initial_sha256: initial_sha256.clone(),
                final_sha256,
                attempts_by_epoch,
                world,
            });
        }
        transaction.commit()?;
        Ok(results)
    }

    /// Read-only same-revision recomputation including every environmental
    /// action and every post-epoch world state (all events and resources).
    pub fn verify_epoch_replay(&self, id: i64) -> Result<bool, LabError> {
        let row = self.conn.query_row(
            "SELECT schema_version,source_revision,initial_sha256,initial_json,
                    actions_json,epoch_count,quota,attempts_json,final_sha256,final_json
             FROM epoch_runs WHERE id=?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                ))
            },
        )?;
        let (
            version,
            revision,
            initial_sha,
            initial_json,
            actions_json,
            epochs,
            quota,
            attempts_json,
            final_sha,
            final_json,
        ) = row;
        if version != 1
            || revision.is_empty()
            || epochs <= 0
            || epochs > 128
            || quota <= 0
            || (epochs as usize)
                .checked_mul(quota as usize)
                .is_none_or(|n| n > MAX_EXPERIMENT_ATTEMPTS)
            || hash_bytes(initial_json.as_bytes()) != initial_sha
            || hash_bytes(final_json.as_bytes()) != final_sha
        {
            return Ok(false);
        }
        let actions: Vec<EpochAction> = serde_json::from_str(&actions_json)?;
        if Self::validate_epoch_plan(&actions, epochs as usize).is_err() {
            return Ok(false);
        }
        let recorded: Vec<usize> = serde_json::from_str(&attempts_json)?;
        let mut world: World = serde_json::from_str(&initial_json)?;
        let (attempts, snapshots) =
            Self::execute_epochs(&mut world, epochs as usize, quota as usize, &actions);
        if attempts != recorded
            || snapshots
                .last()
                .is_none_or(|(sha, json)| *sha != final_sha || *json != final_json)
        {
            return Ok(false);
        }
        let mut query = self.conn.prepare(
            "SELECT epoch,state_sha256,state_json FROM epoch_snapshots
             WHERE run_id=?1 ORDER BY epoch",
        )?;
        let stored: Vec<(i64, String, String)> = query
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?;
        Ok(stored.len() == epochs as usize
            && stored
                .iter()
                .enumerate()
                .all(|(epoch, (number, sha, json))| {
                    *number == epoch as i64
                        && snapshots[epoch].0 == *sha
                        && snapshots[epoch].1 == *json
                        && hash_bytes(json.as_bytes()) == *sha
                }))
    }
}
