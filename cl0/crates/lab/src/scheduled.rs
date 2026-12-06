use super::*;

impl Laboratory {
    fn validate_schedule(actions: &[ScheduledAction], limit: usize) -> Result<(), LabError> {
        let mut last = 0;
        for a in actions {
            if a.after_attempts < last || a.after_attempts > limit {
                return Err(LabError::Integrity(
                    "schedule offsets must be ascending and <= limit".into(),
                ));
            }
            last = a.after_attempts;
        }
        Ok(())
    }

    /// Scheduled actions are timed in *attempted CIL instructions*, not wall clock.
    /// If the world becomes inert before an action's offset, that action is NOT applied.
    fn execute_schedule(world: &mut World, actions: &[ScheduledAction], limit: usize) -> usize {
        let mut attempted = 0;
        let mut index = 0;
        while index < actions.len() {
            let at = actions[index].after_attempts;
            let actual = world.run(at - attempted);
            attempted += actual;
            if attempted != at {
                return attempted; // world could not reach the scheduled fork point
            }
            while index < actions.len() && actions[index].after_attempts == at {
                // Rejection is part of the event history and must replay identically.
                let _ = world.intervene(actions[index].action.clone());
                index += 1;
            }
        }
        attempted + world.run(limit - attempted)
    }

    /// A matched experiment may intervene after a fixed number of CIL attempts.
    /// All conditions share one byte-identical initial world. The exact pre-action
    /// world can also be recovered by running that common initial state for N steps.
    pub fn run_scheduled(
        &mut self,
        initial: &World,
        conditions: &[ScheduledCondition],
        limit: usize,
        source_revision: &str,
    ) -> Result<Vec<RecordedRun>, LabError> {
        Self::validate_inputs(initial, conditions.len(), limit, source_revision)?;
        for c in conditions {
            Self::validate_schedule(&c.actions, limit)?;
        }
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
            let attempts = Self::execute_schedule(&mut world, &condition.actions, limit);
            let final_json = serde_json::to_string(&world)?;
            let final_sha256 = hash_bytes(final_json.as_bytes());
            let actions_json = serde_json::to_string(&condition.actions)?;
            transaction.execute(
                "INSERT INTO scheduled_runs
                 (schema_version,source_revision,condition,initial_sha256,initial_json,actions_json,
                  attempt_limit,attempts,final_sha256,final_json)
                 VALUES (1,?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    source_revision,
                    condition.label,
                    initial_sha256,
                    initial_json,
                    actions_json,
                    limit as i64,
                    attempts as i64,
                    final_sha256,
                    final_json
                ],
            )?;
            // Persist each reached pre-intervention fork state, including prior same-offset actions.
            let run_id = transaction.last_insert_rowid();
            let mut checkpoint_world: World = serde_json::from_str(&initial_json)?;
            let mut completed = 0;
            for (ordinal, action) in condition.actions.iter().enumerate() {
                completed += checkpoint_world.run(action.after_attempts - completed);
                if completed != action.after_attempts {
                    break;
                }
                let snapshot = serde_json::to_string(&checkpoint_world)?;
                let digest = hash_bytes(snapshot.as_bytes());
                transaction.execute(
                    "INSERT INTO scheduled_checkpoints
                     (run_id, ordinal, after_attempts, state_sha256, state_json)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![run_id, ordinal as i64, completed as i64, digest, snapshot],
                )?;
                let _ = checkpoint_world.intervene(action.action.clone());
            }
            runs.push(RecordedRun {
                id: run_id,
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

    /// Exact same-version replay including scheduled events and their timestamps.
    pub fn verify_scheduled_replay(&self, id: i64) -> Result<bool, LabError> {
        let row = self.conn.query_row(
            "SELECT schema_version,source_revision,initial_sha256,initial_json,
                    actions_json,attempt_limit,attempts,final_sha256,final_json
             FROM scheduled_runs WHERE id=?1",
            [id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                ))
            },
        )?;
        let (
            version,
            revision,
            initial_hash,
            initial_json,
            actions_json,
            limit,
            attempts,
            final_hash,
            final_json,
        ) = row;
        if version != 1 || revision.is_empty() || limit < 0 || attempts < 0 {
            return Ok(false);
        }
        if hash_bytes(initial_json.as_bytes()) != initial_hash
            || hash_bytes(final_json.as_bytes()) != final_hash
        {
            return Ok(false);
        }
        let mut world: World = serde_json::from_str(&initial_json)?;
        let actions: Vec<ScheduledAction> = serde_json::from_str(&actions_json)?;
        if Self::validate_schedule(&actions, limit as usize).is_err() {
            return Ok(false);
        }
        let actual = Self::execute_schedule(&mut world, &actions, limit as usize);
        if actual != attempts as usize || serde_json::to_string(&world)? != final_json {
            return Ok(false);
        }
        let mut expected = Vec::new();
        let mut fork = serde_json::from_str::<World>(&initial_json)?;
        let mut performed = 0;
        for (ordinal, action) in actions.iter().enumerate() {
            performed += fork.run(action.after_attempts - performed);
            if performed != action.after_attempts {
                break;
            }
            let json = serde_json::to_string(&fork)?;
            expected.push((
                ordinal as i64,
                performed as i64,
                hash_bytes(json.as_bytes()),
                json,
            ));
            let _ = fork.intervene(action.action.clone());
        }
        let mut query = self.conn.prepare(
            "SELECT ordinal,after_attempts,state_sha256,state_json
             FROM scheduled_checkpoints WHERE run_id=?1 ORDER BY ordinal",
        )?;
        let saved: Vec<(i64, i64, String, String)> = query
            .query_map([id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<Result<_, _>>()?;
        Ok(saved == expected)
    }

    /// Load a durable *pre-intervention* world to fork a new experiment.
    /// A checkpoint's index is the action ordinal, including ties at the same offset.
    pub fn load_scheduled_checkpoint(&self, run_id: i64, ordinal: i64) -> Result<World, LabError> {
        let (digest, json): (String, String) = self.conn.query_row(
            "SELECT state_sha256,state_json FROM scheduled_checkpoints
             WHERE run_id=?1 AND ordinal=?2",
            params![run_id, ordinal],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if hash_bytes(json.as_bytes()) != digest {
            return Err(LabError::Integrity("checkpoint digest mismatch".into()));
        }
        Ok(serde_json::from_str(&json)?)
    }
}
