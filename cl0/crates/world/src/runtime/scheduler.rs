impl World {
    pub fn step(&mut self) -> bool {
        // Native execution pays one credit, either from the process or
        // from an explicitly enabled, identity-neutral environment pool.
        // Recoverable Draw shortage is gated by the true transfer + fee.
        let eligible = |p: &Process| {
            let is_draw = matches!(p.code.nodes.get(p.pc), Some(Op::DrawCompute { .. }));
            let pool_can_pay = self.pool_paid_all_instructions
                || (self.pool_paid_draw && is_draw);
            let draw_is_affordable = !is_draw
                || !self.recoverable_draw_shortage
                || matches!(
                    p.code.nodes.get(p.pc),
                    Some(Op::DrawCompute { amount, .. })
                        if p.registers.get(*amount)
                            .and_then(|raw| u64::try_from(*raw).ok())
                            .and_then(|requested| requested.checked_add(1))
                            .is_some_and(|required| self.compute_pool >= required)
                );
            !p.stopped
                && (p.credits > 0
                    || (pool_can_pay
                        && self.compute_pool > 0
                        && draw_is_affordable))
        };
        let next_id = self
            .processes
            .iter()
            .filter(|(&id, p)| eligible(p) && self.cursor.is_none_or(|last| id > last))
            .map(|(&id, _)| id)
            .next()
            .or_else(|| {
                self.processes
                    .iter()
                    .find(|(_, p)| eligible(p))
                    .map(|(&id, _)| id)
            });
        let Some(id) = next_id else {
            return false;
        };
        self.cursor = Some(id);
        self.pending_transition = None;
        let pool_paid_attempt = self.processes.get(&id).is_some_and(|p| p.credits == 0);
        if pool_paid_attempt {
            // Provenance marker below distinguishes this environmental fee
            // from ordinary process-funded native instruction execution.
            self.compute_pool -= 1;
        }
        let (pc, op) = {
            let p = self
                .processes
                .get_mut(&id)
                .expect("selected process exists");
            if !pool_paid_attempt {
                p.credits -= 1; // all attempts, including traps, consume a credit
            }
            (p.pc, p.code.nodes.get(p.pc).cloned())
        };
        let outcome = match op {
            Some(op) => self.execute(id, op),
            None => Err("invalid program counter".to_string()),
        };
        let pending = self.pending_transition.take();
        let p = self
            .processes
            .get_mut(&id)
            .expect("selected process exists");
        let kind = match outcome {
            Ok(true) => {
                p.stopped = true;
                EventKind::Halted
            }
            Ok(false) => pending.unwrap_or(EventKind::Executed),
            Err(message) => {
                p.stopped = true;
                EventKind::Trapped(message)
            }
        };
        let credits = p.credits;
        // The paid Halt itself is the actor request. Preserve stopped actors
        // that still hold graph ownership or read grants; traps are never reaped.
        // Existing shared data and historical writer IDs remain unchanged.
        let reclaim = self.reclaim_halted_processes
            && matches!(&kind, EventKind::Halted)
            && !self.graph_objects.values().any(|g| g.owner == id || g.readers.contains(&id));
        let mut credits_after = credits;
        if reclaim {
            if let Some(pool) = self.compute_pool.checked_add(credits) {
                self.compute_pool = pool;
                self.processes.remove(&id).expect("halted actor exists");
                credits_after = 0;
            }
        }
        self.tick += 1;
        self.events.push(Event {
            tick: self.tick,
            origin: Origin::Internal(id),
            process: id,
            pc,
            kind,
            credits_after,
            pool_paid_attempt,
        });
        true
    }

    /// Execute at most `limit` charged instructions. Returns the number of attempts.
    pub fn run(&mut self, limit: usize) -> usize {
        let mut steps = 0;
        while steps < limit && self.step() {
            steps += 1;
        }
        steps
    }

}
