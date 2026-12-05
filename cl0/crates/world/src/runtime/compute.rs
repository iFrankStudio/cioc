impl World {
    /// All compute transfers are ordinary one-credit CIL operations. No host fitness policy.
    fn execute_compute(&mut self, id: ProcessId, op: Op) -> Result<bool, String> {
        let p = self.processes.get(&id).expect("scheduled process exists");
        let reg = |i: usize| -> Result<u64, String> {
            let raw = *p
                .registers
                .get(i)
                .ok_or("invalid compute operand register")?;
            u64::try_from(raw).map_err(|_| "negative compute amount or process id".into())
        };
        let next_ok = |next: usize| -> Result<(), String> {
            if next < p.code.nodes.len() {
                Ok(())
            } else {
                Err("invalid execution edge".into())
            }
        };
        match op {
            Op::TryDrawCompute { amount, dst, next } => {
                next_ok(next)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                let quantity = reg(amount)?;
                let available_before = self.compute_pool;
                let success = available_before >= quantity;
                if success {
                    p.credits.checked_add(quantity)
                        .ok_or("process compute balance overflow")?;
                    self.compute_pool -= quantity;
                }
                let actor = self.processes.get_mut(&id).expect("actor exists");
                if success {
                    actor.credits += quantity;
                }
                actor.registers[dst] = i64::from(success);
                actor.pc = next;
                self.pending_transition = Some(EventKind::ComputeDrawTried {
                    requested: quantity,
                    available_before,
                    success,
                });
            }
            Op::DrawCompute { amount, next } => {
                next_ok(next)?;
                let quantity = reg(amount)?;
                if quantity > self.compute_pool {
                    if self.recoverable_draw_shortage {
                        self.pending_transition = Some(EventKind::DrawDeferred {
                            requested: quantity,
                            available: self.compute_pool,
                        });
                        return Ok(false);
                    }
                    return Err("insufficient world compute pool".into());
                }
                p.credits
                    .checked_add(quantity)
                    .ok_or("process compute balance overflow")?;
                self.compute_pool -= quantity;
                let actor = self.processes.get_mut(&id).expect("actor exists");
                actor.credits += quantity;
                actor.pc = next;
            }
            Op::ReturnCompute { amount, next } => {
                next_ok(next)?;
                let quantity = reg(amount)?;
                if quantity > p.credits {
                    return Err("insufficient process compute".into());
                }
                self.compute_pool
                    .checked_add(quantity)
                    .ok_or("world compute pool overflow")?;
                self.compute_pool += quantity;
                let actor = self.processes.get_mut(&id).expect("actor exists");
                actor.credits -= quantity;
                actor.pc = next;
            }
            Op::TransferCompute {
                recipient,
                amount,
                next,
            } => {
                next_ok(next)?;
                let target_id = reg(recipient)?;
                let quantity = reg(amount)?;
                if quantity > p.credits {
                    return Err("insufficient process compute".into());
                }
                let target = self
                    .processes
                    .get(&target_id)
                    .ok_or("unknown recipient process")?;
                if target_id != id {
                    target
                        .credits
                        .checked_add(quantity)
                        .ok_or("recipient compute balance overflow")?;
                    self.processes.get_mut(&id).expect("actor exists").credits -= quantity;
                    self.processes
                        .get_mut(&target_id)
                        .expect("recipient exists")
                        .credits += quantity;
                }
                self.processes.get_mut(&id).expect("actor exists").pc = next;
            }
            _ => unreachable!("compute-only dispatcher"),
        }
        Ok(false)
    }

}
