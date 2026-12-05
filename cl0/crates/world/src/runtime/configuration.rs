impl World {
    pub fn new(storage_limit: usize, max_nodes_per_process: usize) -> Self {
        Self {
            format_version: WORLD_FORMAT_VERSION,
            processes: BTreeMap::new(),
            cells: BTreeMap::new(),
            storage_limit,
            max_nodes_per_process,
            total_storage_limit: None,
            strict_accounting: false,
            compute_pool: 0,
            reclaim_halted_processes: false,
            pool_paid_draw: false,
            pool_paid_all_instructions: false,
            recoverable_draw_shortage: false,
            native_code_edits_disabled: false,
            native_patchnext_disabled: false,
            native_write_suppression: None,
            native_patchconst_suppression: None,
            trace_native_executable_edits: false,
            cell_write_provenance_enabled: false,
            cell_last_writer: BTreeMap::new(),
            graph_objects: BTreeMap::new(),
            next_graph_id: 1,
            next_process_id: 1,
            cursor: None,
            tick: 0,
            events: Vec::new(),
            pending_transition: None,
        }
    }

    /// New Stage-3 worlds can enforce a shared allocation cap for code nodes and data cells.
    /// Legacy `new` keeps independent Stage-1 limits for experiment compatibility.
    pub fn with_total_capacity(
        storage_limit: usize,
        max_nodes_per_process: usize,
        total: usize,
    ) -> Self {
        let mut world = Self::new(storage_limit, max_nodes_per_process);
        world.total_storage_limit = Some(total);
        world
    }

    /// Enable only on a fresh strict-capacity world. No implicit graph/cell deletion,
    /// trap cleanup, actor rescue or credit creation. IDs remain monotonic.
    pub fn with_reclaim_halted_processes(mut self) -> Self {
        assert!(self.strict_accounting && self.total_storage_limit.is_some(), "requires strict bounded world");
        assert!(self.processes.is_empty() && self.events.is_empty(), "enable before loading or intervening");
        self.reclaim_halted_processes = true;
        self
    }

    pub fn reclaim_halted_processes_enabled(&self) -> bool {
        self.reclaim_halted_processes
    }

    pub fn occupied_units(&self) -> usize {
        let used = self.processes.values().fold(
            self.cells.len().saturating_add(self.cell_last_writer.len()), |used, p| {
            used.saturating_add(p.code.nodes.len())
        });
        let used = self.graph_objects.values().fold(used, |used, g| {
            used.saturating_add(1).saturating_add(g.nodes.len())
        });
        if self.strict_accounting {
            let with_processes = used.saturating_add(self.processes.len());
            self.graph_objects
                .values()
                .fold(with_processes, |count, g| {
                    count.saturating_add(g.readers.len())
                })
        } else {
            used
        }
    }

    /// CL-0 acceptance baseline: price each process header and graph read grant.
    /// Existing `with_total_capacity` snapshots retain their earlier semantics.
    pub fn with_strict_capacity(
        storage_limit: usize,
        max_nodes_per_process: usize,
        total: usize,
    ) -> Self {
        let mut world = Self::with_total_capacity(storage_limit, max_nodes_per_process, total);
        world.strict_accounting = true;
        world
    }

    /// Enable finite last-writer provenance physics only on a fresh data space.
    /// Every data cell then costs TWO shared storage units (value + writer).
    /// Ordinary Write/SetCell/Delete maintain provenance atomically; no free
    /// backfill of already existing writer history is permitted.
    pub fn with_cell_write_provenance(mut self) -> Self {
        assert!(self.cells.is_empty(), "enable provenance before allocating data cells");
        self.cell_write_provenance_enabled = true;
        self
    }

    pub fn cell_write_provenance_enabled(&self) -> bool {
        self.cell_write_provenance_enabled
    }

    /// Observer-only inspection for tests; CIL can learn this only by its
    /// ordinary, charged ReadLastWriter instruction.
    pub fn cell_last_writer(&self, key: CellKey) -> Option<i64> {
        self.cell_last_writer.get(&key).copied()
    }

    /// Researcher chooses an opt-in generic environment law before running.
    /// It remains visible in the serialized world and never revives stopped actors.
    pub fn with_pool_paid_draw(mut self) -> Self {
        self.pool_paid_draw = true;
        self
    }

    pub fn pool_paid_draw_enabled(&self) -> bool {
        self.pool_paid_draw
    }

    /// Neutral compute is global execution energy, not privileged actor credits.
    /// Default world physics remains unchanged until this is explicitly enabled.
    pub fn with_pool_paid_all_instructions(mut self) -> Self {
        self.pool_paid_all_instructions = true;
        self
    }

    pub fn pool_paid_all_instructions_enabled(&self) -> bool {
        self.pool_paid_all_instructions
    }

    /// Generic retry physics, not an organism-authored action or code repair.
    pub fn with_recoverable_draw_shortage(mut self) -> Self {
        self.recoverable_draw_shortage = true;
        self
    }

    pub fn recoverable_draw_shortage_enabled(&self) -> bool {
        self.recoverable_draw_shortage
    }

    /// Opt-in observational control, not a new CIL instruction or a repair mechanism.
    /// The code bytes remain identical at initialization in paired worlds.
    pub fn with_native_code_edits_disabled(mut self) -> Self {
        self.native_code_edits_disabled = true;
        self
    }

    pub fn native_code_edits_disabled(&self) -> bool {
        self.native_code_edits_disabled
    }

    /// Native PatchNext-only experimental negative control with identical CIL code.
    /// Ordinary native GraphCopyNode, GraphLaunch and other mutations remain enabled.
    pub fn with_native_patchnext_disabled(mut self) -> Self {
        self.native_patchnext_disabled = true;
        self
    }

    pub fn native_patchnext_disabled(&self) -> bool {
        self.native_patchnext_disabled
    }

    /// Researcher-only PC-local, operand-local causal-control law.
    /// Suppress exactly one matching Write state effect without suppressing
    /// its private actor compute charge or altering any other CIL instruction.
    /// Mismatched actual opcode/target/value at the configured process+PC traps.
    /// A deliberately unreachable PC is a placebo/no-exposure configuration.
    pub fn with_native_write_suppression(
        mut self,
        process: ProcessId,
        pc: usize,
        key: CellKey,
        value: i64,
    ) -> Self {
        self.native_write_suppression = Some((process, pc, key, value));
        self
    }

    pub fn native_write_suppression(&self) -> Option<(ProcessId, usize, CellKey, i64)> {
        self.native_write_suppression
    }

    /// Strict researcher-only counterfactual: normal actor still pays for
    /// executing this PatchConst. Operand/next/source checks run on a shadow
    /// world, but only the resulting PC is kept, not the patched Const value.
    /// Wrong opcode or target when the configured PC executes traps closed.
    /// This is not an available action or observation for the native actor.
    pub fn with_native_patchconst_suppression(
        mut self, process: ProcessId, pc: usize, target_const_node: usize,
    ) -> Self {
        self.native_patchconst_suppression = Some((process, pc, target_const_node));
        self
    }

    pub fn native_patchconst_suppression(&self) -> Option<(ProcessId, usize, usize)> {
        self.native_patchconst_suppression
    }

    /// Instrument only real native PatchNext edge changes, never a virtual goal
    /// checker, fitness oracle, injected edit or CIL-visible new instruction.
    pub fn with_native_executable_edit_trace(mut self) -> Self {
        self.trace_native_executable_edits = true;
        self
    }

    pub fn total_capacity(&self) -> Option<usize> {
        self.total_storage_limit
    }

    pub fn format_version(&self) -> u32 {
        self.format_version
    }

    pub fn strict_accounting(&self) -> bool {
        self.strict_accounting
    }

    /// Read-only visibility for analysis. Graph capabilities remain local to the creator.
    pub fn graph_object(&self, id: u64) -> Option<&GraphObject> {
        self.graph_objects.get(&id)
    }
    pub fn graph_count(&self) -> usize {
        self.graph_objects.len()
    }

    fn can_allocate(&self, additional: usize) -> bool {
        self.total_storage_limit.is_none_or(|limit| {
            self.occupied_units()
                .checked_add(additional)
                .is_some_and(|new_total| new_total <= limit)
        })
    }

    /// External initial loading, intentionally distinct from internally executed CIL.
    pub fn load(&mut self, process: Process) -> Result<(), &'static str> {
        // Retired identities must not be reassigned while shared cells may retain provenance.
        if self.reclaim_halted_processes && process.id < self.next_process_id {
            return Err("process id below lifetime high-water mark");
        }
        if self.processes.contains_key(&process.id) {
            return Err("duplicate process id");
        }
        if process.code.nodes.is_empty() || process.code.nodes.len() > self.max_nodes_per_process {
            return Err("invalid initial graph size");
        }
        if process.pc >= process.code.nodes.len() {
            return Err("invalid initial pc");
        }
        let needed = process
            .code
            .nodes
            .len()
            .checked_add(usize::from(self.strict_accounting))
            .ok_or("total storage capacity exhausted")?;
        if !self.can_allocate(needed) {
            return Err("total storage capacity exhausted");
        }
        self.total_compute_inventory()
            .and_then(|total| total.checked_add(process.credits))
            .ok_or("total compute inventory overflow")?;
        let next_id = process.id.checked_add(1).ok_or("process id exhausted")?;
        let id = process.id;
        self.next_process_id = self.next_process_id.max(next_id);
        let pc = process.pc;
        let credits = process.credits;
        self.processes.insert(id, process);
        self.events.push(Event {
            tick: self.tick,
            origin: Origin::External,
            process: id,
            pc,
            kind: EventKind::Loaded,
            credits_after: credits,
            pool_paid_attempt: false,
        });
        Ok(())
    }

    pub fn process(&self, id: ProcessId) -> Option<&Process> {
        self.processes.get(&id)
    }

    pub fn cell(&self, key: CellKey) -> Option<i64> {
        self.cells.get(&key).copied()
    }

    pub fn used_cells(&self) -> usize {
        self.cells.len()
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn remaining_credits(&self) -> u64 {
        self.processes.values().map(|p| p.credits).sum()
    }

    pub fn available_compute_pool(&self) -> u64 {
        self.compute_pool
    }

    /// Checked aggregate inventory for scientific resource accounting.
    pub fn total_compute_inventory(&self) -> Option<u64> {
        self.processes
            .values()
            .try_fold(self.compute_pool, |sum, p| sum.checked_add(p.credits))
    }

}
