impl World {
    /// Returns Ok(true) on halt; no instruction expresses semantic notions of repair.
    fn execute(&mut self, id: ProcessId, op: Op) -> Result<bool, String> {
        // Researcher-only C1 control physics. The ordinary native scheduler has
        // already debited exactly one private CIL credit before execute().
        // A wrong opcode or destination at the target PC must trap rather than
        // suppressing a different mutation. All unrelated paid edits remain real.
        if let Some((target_pid, target_pc, target_node)) = self.native_patchconst_suppression {
            if id == target_pid
                && self.processes.get(&id).expect("scheduled actor exists").pc == target_pc
            {
                let Op::PatchConst { node, .. } = &op else {
                    return Err("native PatchConst suppression opcode mismatch".into());
                };
                let actor = self.processes.get(&id).expect("scheduled actor exists");
                let target = usize::try_from(*actor.registers.get(*node)
                    .ok_or("invalid PatchConst node register")?)
                    .map_err(|_| "invalid PatchConst target".to_string())?;
                if target != target_node {
                    return Err("native PatchConst suppression target mismatch".into());
                }
                // Reuse native opcode validation, including edge, register and
                // live destination type. Shadow writes are never committed.
                let mut shadow = self.clone();
                shadow.native_patchconst_suppression = None;
                shadow.native_code_edits_disabled = false;
                shadow.native_patchnext_disabled = false;
                let halted = shadow.execute(id, op.clone())?;
                debug_assert!(!halted);
                let next = shadow.process(id).expect("shadow actor exists").pc;
                self.processes.get_mut(&id).expect("scheduled actor exists").pc = next;
                self.pending_transition = Some(EventKind::NativeCodeEditSuppressed {
                    opcode_tag: op.opcode_tag(),
                });
                return Ok(false);
            }
        }
        // Study80 control physics: consume the same charged attempt and advance the
        // original next edge, while suppressing ONLY mutations of executable code.
        // Invalid next edges still trap; no actor is refilled, rescued or cloned.
        if (self.native_patchnext_disabled && matches!(&op, Op::PatchNext { .. }))
            || (self.native_code_edits_disabled
                && matches!(
                &op,
                Op::PatchNext { .. }
                    | Op::PatchConst { .. }
                    | Op::CloneNode { .. }
                    | Op::GraphCopyNode { .. }
                    | Op::GraphCopyNodeLocal { .. }
                    | Op::GraphSetNext { .. }
                    | Op::GraphSetConst { .. }
                    | Op::GraphEncode { .. }
                    | Op::GraphReplace { .. }
                    | Op::GraphCopyFrom { .. }
                ))
        {
            // Validate against the real VM operation on an ephemeral shadow world.
            // This preserves invalid registers, access denial, storage exhaustion and
            // illegal next-edge traps; the shadow's code changes never enter reality.
            let mut shadow = self.clone();
            shadow.native_code_edits_disabled = false;
            shadow.native_patchnext_disabled = false;
            let halted = shadow.execute(id, op.clone())?;
            debug_assert!(!halted, "native code edits cannot be Halt");
            let next_pc = shadow.process(id).expect("shadow actor exists").pc;
            self.processes
                .get_mut(&id)
                .expect("scheduled process exists")
                .pc = next_pc;
            self.pending_transition = Some(EventKind::NativeCodeEditSuppressed {
                opcode_tag: op.opcode_tag(),
            });
            return Ok(false);
        }
        if matches!(
            op,
            Op::TryDrawCompute { .. } | Op::DrawCompute { .. } | Op::ReturnCompute { .. } | Op::TransferCompute { .. }
        ) {
            return self.execute_compute(id, op);
        }
        if matches!(
            op,
            Op::GraphNew { .. }
                | Op::GraphCopyNode { .. }
                | Op::GraphCopyNodeLocal { .. }
                | Op::GraphSetNext { .. }
                | Op::GraphSetConst { .. }
                | Op::GraphReadNext { .. }
                | Op::GraphDrop { .. }
                | Op::GraphLaunch { .. }
                | Op::GraphEncode { .. }
                | Op::GraphGrantRead { .. }
                | Op::GraphRevokeRead { .. }
                | Op::GraphReadTag { .. }
                | Op::GraphReadField { .. }
                | Op::GraphReplace { .. }
                | Op::GraphCopyFrom { .. }
                | Op::GraphTransfer { .. }
        ) {
            return self.execute_graph(id, op);
        }
        // Check the opcode shape at a scoped intervention PC before entering
        // normal native execution; a wrong instruction must fail closed, not
        // broaden the study control to unrelated operations.
        let native_write_suppression = self.native_write_suppression;
        if let Some((target_pid, target_pc, _, _)) = native_write_suppression {
            if target_pid == id
                && self.processes.get(&id).is_some_and(|p| p.pc == target_pc)
                && !matches!(&op, Op::Write { .. })
            {
                return Err("native write suppression target is not Write".into());
            }
        }
        let can_add_unit = self.can_allocate(1);
        let can_add_two_units = self.can_allocate(2);
        let track_provenance = self.cell_write_provenance_enabled;
        let observed_compute_pool = self.compute_pool;
        let (processes, cells, cell_last_writer) =
            (&mut self.processes, &mut self.cells, &mut self.cell_last_writer);
        let p = processes.get_mut(&id).expect("selected process exists");
        let len = p.code.nodes.len();
        let reg = |i: usize| -> Result<i64, String> {
            p.registers
                .get(i)
                .copied()
                .ok_or_else(|| "invalid register".to_string())
        };
        let edge = |i: usize| -> Result<usize, String> {
            if i < len {
                Ok(i)
            } else {
                Err("invalid edge".to_string())
            }
        };
        // Validate before mutating any storage or program edge.
        match op {
            Op::Const { dst, value, next } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                p.registers[dst] = value;
                p.pc = next;
            }
            Op::Add {
                dst,
                lhs,
                rhs,
                next,
            } => {
                edge(next)?;
                let a = reg(lhs)?;
                let b = reg(rhs)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                p.registers[dst] = a.wrapping_add(b);
                p.pc = next;
            }
            Op::Sub {
                dst,
                lhs,
                rhs,
                next,
            } => {
                edge(next)?;
                let a = reg(lhs)?;
                let b = reg(rhs)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                p.registers[dst] = a.wrapping_sub(b);
                p.pc = next;
            }
            Op::LessThan {
                dst,
                lhs,
                rhs,
                next,
            } => {
                edge(next)?;
                let a = reg(lhs)?;
                let b = reg(rhs)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                p.registers[dst] = i64::from(a < b);
                p.pc = next;
            }
            Op::SenseComputePool { dst, next } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                let value = i64::try_from(observed_compute_pool)
                    .map_err(|_| "compute pool exceeds i64 register capacity".to_string())?;
                p.registers[dst] = value;
                p.pc = next;
                self.pending_transition = Some(EventKind::ComputePoolSensed {
                    available: observed_compute_pool,
                });
            }
            Op::SenseOwnCredits { dst, next } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                // step() already debited this process if private-funded.
                // For an explicitly pool-paid instruction, its private balance
                // remains unchanged; environmental pool is never misreported.
                let credits = i64::try_from(p.credits)
                    .map_err(|_| "private credits exceed i64 register capacity".to_string())?;
                p.registers[dst] = credits;
                p.pc = next;
            }
            Op::Read { dst, address, next } => {
                edge(next)?;
                let key = reg(address)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                let value = cells.get(&key).copied().unwrap_or(0);
                p.registers[dst] = value;
                p.pc = next;
                self.pending_transition = Some(EventKind::CellRead { key, value });
            }
            Op::ReadLastWriter { dst, address, next } => {
                edge(next)?;
                let key = reg(address)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                let writer = cell_last_writer.get(&key).copied().unwrap_or(-1);
                p.registers[dst] = writer;
                p.pc = next;
                self.pending_transition = Some(EventKind::CellWriterSensed { key, writer });
            }
            Op::Write {
                address,
                value,
                next,
            } => {
                edge(next)?;
                let key = reg(address)?;
                let value = reg(value)?;
                if !cells.contains_key(&key)
                    && (cells.len() >= self.storage_limit
                        || !(if track_provenance { can_add_two_units } else { can_add_unit }))
                {
                    return Err("storage capacity exhausted".into());
                }
                let suppressed = match native_write_suppression {
                    Some((target_pid, target_pc, target_key, target_value))
                        if id == target_pid && p.pc == target_pc =>
                    {
                        if key != target_key || value != target_value {
                            return Err("native write suppression operand mismatch".into());
                        }
                        true
                    }
                    _ => false,
                };
                // Keep original next/operand/capacity checks above. A suppressed
                // write must not allocate a data cell or provenance slot.
                if !suppressed {
                    let writer = if track_provenance {
                        Some(i64::try_from(id)
                            .map_err(|_| "process ID exceeds provenance register".to_string())?)
                    } else { None };
                    cells.insert(key, value);
                    if let Some(writer) = writer {
                        cell_last_writer.insert(key, writer);
                    }
                }
                p.pc = next;
                self.pending_transition = Some(if suppressed {
                    EventKind::NativeCellWriteSuppressed { key, value }
                } else {
                    EventKind::CellWritten { key, value }
                });
            }
            Op::Branch {
                test,
                nonzero,
                zero,
            } => {
                let condition = reg(test)?;
                p.pc = edge(if condition != 0 { nonzero } else { zero })?;
            }
            Op::PatchNext { node, target, next } => {
                edge(next)?;
                let target_node =
                    usize::try_from(reg(node)?).map_err(|_| "invalid node".to_string())?;
                let target_edge =
                    usize::try_from(reg(target)?).map_err(|_| "invalid edge".to_string())?;
                edge(target_node)?;
                edge(target_edge)?;
                let destination = p.code.nodes[target_node]
                    .next_mut()
                    .ok_or_else(|| "node has no patchable edge".to_string())?;
                let original_edge = *destination;
                *destination = target_edge;
                p.pc = next;
                if self.trace_native_executable_edits && original_edge != target_edge {
                    self.pending_transition = Some(EventKind::ExecutableEdgePatched {
                        node: target_node,
                        before: original_edge,
                        after: target_edge,
                    });
                }
            }
            Op::ReadNext { dst, node, next } => {
                edge(next)?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node".to_string())?;
                edge(index)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                let edge_value = match &p.code.nodes[index] {
                    Op::Const { next, .. }
                    | Op::Add { next, .. }
                    | Op::Sub { next, .. }
                    | Op::LessThan { next, .. }
                    | Op::Read { next, .. }
                    | Op::ReadLastWriter { next, .. }
                    | Op::Write { next, .. }
                    | Op::PatchNext { next, .. }
                    | Op::ReadNext { next, .. }
                    | Op::CloneNode { next, .. }
                    | Op::PatchConst { next, .. }
                    | Op::Delete { next, .. } => *next,
                    Op::GraphNew { next, .. }
                    | Op::GraphCopyNode { next, .. }
                    | Op::GraphCopyNodeLocal { next, .. }
                    | Op::GraphSetNext { next, .. }
                    | Op::GraphSetConst { next, .. }
                    | Op::GraphReadNext { next, .. }
                    | Op::GraphDrop { next, .. }
                    | Op::GraphLaunch { next, .. }
                    | Op::GraphEncode { next, .. }
                    | Op::GraphGrantRead { next, .. }
                    | Op::GraphRevokeRead { next, .. }
                    | Op::GraphReadTag { next, .. }
                    | Op::DrawCompute { next, .. }
                    | Op::SenseComputePool { next, .. }
                    | Op::SenseOwnCredits { next, .. }
                    | Op::TryDrawCompute { next, .. }
                    | Op::ReturnCompute { next, .. }
                    | Op::TransferCompute { next, .. }
                    | Op::GraphReadField { next, .. }
                    | Op::GraphReplace { next, .. }
                    | Op::GraphCopyFrom { next, .. }
                    | Op::GraphTransfer { next, .. } => *next,
                    Op::Branch { .. } | Op::Halt => {
                        return Err("node has no single next edge".into())
                    }
                };
                p.registers[dst] = i64::try_from(edge_value)
                    .map_err(|_| "edge does not fit register".to_string())?;
                p.pc = next;
            }
            Op::CloneNode { dst, source, next } => {
                edge(next)?;
                let index =
                    usize::try_from(reg(source)?).map_err(|_| "invalid node".to_string())?;
                edge(index)?;
                if dst >= REGISTERS {
                    return Err("invalid register".into());
                }
                if p.code.nodes.len() >= self.max_nodes_per_process || !can_add_unit {
                    return Err("code storage capacity exhausted".into());
                }
                let new_index = p.code.nodes.len();
                let encoded =
                    i64::try_from(new_index).map_err(|_| "node index overflow".to_string())?;
                let new_node = p.code.nodes[index].clone();
                p.code.nodes.push(new_node);
                p.registers[dst] = encoded;
                p.pc = next;
            }
            Op::PatchConst { node, value, next } => {
                edge(next)?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node".to_string())?;
                edge(index)?;
                let new_value = reg(value)?;
                if let Op::Const { value: literal, .. } = &mut p.code.nodes[index] {
                    *literal = new_value;
                } else {
                    return Err("node is not a const".into());
                }
                p.pc = next;
            }
            Op::Delete { address, next } => {
                edge(next)?;
                let key = reg(address)?;
                cells.remove(&key);
                cell_last_writer.remove(&key);
                p.pc = next;
            }
            Op::Halt => return Ok(true),
            Op::GraphNew { .. }
            | Op::GraphCopyNode { .. }
            | Op::GraphCopyNodeLocal { .. }
            | Op::GraphSetNext { .. }
            | Op::GraphSetConst { .. }
            | Op::GraphReadNext { .. }
            | Op::GraphDrop { .. }
            | Op::GraphLaunch { .. }
            | Op::GraphEncode { .. }
            | Op::GraphGrantRead { .. }
            | Op::GraphRevokeRead { .. }
            | Op::GraphReadTag { .. }
            | Op::TryDrawCompute { .. }
            | Op::DrawCompute { .. }
            | Op::ReturnCompute { .. }
            | Op::TransferCompute { .. }
            | Op::GraphReadField { .. }
            | Op::GraphReplace { .. }
            | Op::GraphCopyFrom { .. }
            | Op::GraphTransfer { .. } => unreachable!("dispatched above"),
        }
        Ok(false)
    }

}
