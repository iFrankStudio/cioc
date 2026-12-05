impl World {
    /// Applies a labeled experimenter action, never attributed to internal CIL.
    /// Rejected interventions are also observable. There is no host-side repair policy.
    pub fn intervene(&mut self, intervention: Intervention) -> Result<(), String> {
        let description = format!("{intervention:?}");
        let process = match &intervention {
            Intervention::Disable { process }
            | Intervention::SetCredits { process, .. }
            | Intervention::PatchEdge { process, .. } => *process,
            Intervention::SetCell { .. }
            | Intervention::SetComputePool { .. }
            | Intervention::DropGraph { .. }
            | Intervention::PutGraph { .. } => 0,
        };
        let result = self.intervene_inner(&intervention);
        self.tick += 1;
        self.events.push(Event {
            tick: self.tick,
            origin: Origin::External,
            process,
            pc: self.processes.get(&process).map_or(0, |p| p.pc),
            kind: match &result {
                Ok(()) => EventKind::Intervened(description),
                Err(reason) => EventKind::InterventionRejected(format!("{description}: {reason}")),
            },
            credits_after: self.processes.get(&process).map_or(0, |p| p.credits),
            pool_paid_attempt: false,
        });
        result
    }

    fn intervene_inner(&mut self, intervention: &Intervention) -> Result<(), String> {
        match *intervention {
            Intervention::Disable { process } => {
                let p = self.processes.get_mut(&process).ok_or("unknown process")?;
                p.stopped = true;
            }
            Intervention::SetCredits { process, credits } => {
                let previous = self
                    .processes
                    .get(&process)
                    .ok_or("unknown process")?
                    .credits;
                self.total_compute_inventory()
                    .and_then(|total| total.checked_sub(previous))
                    .and_then(|other| other.checked_add(credits))
                    .ok_or("total compute inventory overflow")?;
                self.processes
                    .get_mut(&process)
                    .expect("checked process")
                    .credits = credits;
            }
            Intervention::SetComputePool { credits } => {
                let inventory_without_pool = self
                    .processes
                    .values()
                    .try_fold(0_u64, |sum, p| sum.checked_add(p.credits))
                    .ok_or("total compute inventory overflow")?;
                inventory_without_pool
                    .checked_add(credits)
                    .ok_or("total compute inventory overflow")?;
                self.compute_pool = credits;
            }
            Intervention::SetCell { key, value } => {
                if !self.cells.contains_key(&key)
                    && (self.cells.len() >= self.storage_limit
                        || !self.can_allocate(if self.cell_write_provenance_enabled { 2 } else { 1 }))
                {
                    return Err("storage capacity exhausted".into());
                }
                self.cells.insert(key, value);
                if self.cell_write_provenance_enabled {
                    self.cell_last_writer.insert(key, 0);
                }
            }
            Intervention::PatchEdge {
                process,
                node,
                next,
            } => {
                let p = self.processes.get_mut(&process).ok_or("unknown process")?;
                if node >= p.code.nodes.len() || next >= p.code.nodes.len() {
                    return Err("invalid graph node or edge".into());
                }
                let dest = p.code.nodes[node].next_mut().ok_or("no patchable edge")?;
                *dest = next;
            }
            Intervention::DropGraph { graph } => {
                if self.graph_objects.remove(&graph).is_none() {
                    return Err("unknown graph handle".into());
                }
            }
            Intervention::PutGraph { graph, ref object } => {
                if graph == 0 || graph >= self.next_graph_id {
                    return Err("graph handle was never allocated".into());
                }
                if self.graph_objects.contains_key(&graph) {
                    return Err("graph handle already exists".into());
                }
                if !self.processes.contains_key(&object.owner)
                    || object
                        .readers
                        .iter()
                        .any(|id| !self.processes.contains_key(id))
                {
                    return Err("unknown graph owner or reader".into());
                }
                if object.nodes.is_empty() || object.nodes.len() > self.max_nodes_per_process {
                    return Err("invalid injected graph size".into());
                }
                let additional = object
                    .nodes
                    .len()
                    .checked_add(1)
                    .and_then(|n| {
                        if self.strict_accounting {
                            n.checked_add(object.readers.len())
                        } else {
                            Some(n)
                        }
                    })
                    .ok_or("injected graph storage overflow")?;
                if !self.can_allocate(additional) {
                    return Err("total storage capacity exhausted".into());
                }
                self.graph_objects.insert(graph, object.clone());
            }
        }
        Ok(())
    }

}
