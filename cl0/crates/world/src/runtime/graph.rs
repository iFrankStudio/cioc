impl World {
    fn execute_graph(&mut self, id: ProcessId, op: Op) -> Result<bool, String> {
        if self.total_storage_limit.is_none() {
            return Err("graph object operations require a bounded world".into());
        }
        let p = self.processes.get(&id).ok_or("unknown process")?;
        let len = p.code.nodes.len();
        let reg = |i: usize| -> Result<i64, String> {
            p.registers
                .get(i)
                .copied()
                .ok_or_else(|| "invalid register".into())
        };
        let edge = |i: usize| -> Result<(), String> {
            if i < len {
                Ok(())
            } else {
                Err("invalid execution edge".into())
            }
        };
        // Resolve and validate register values before mutating any state.
        let is_local_copy = matches!(&op, Op::GraphCopyNodeLocal { .. });
        match op {
            Op::GraphNew { dst, next } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid destination register".into());
                }
                if !self.can_allocate(1) {
                    return Err("storage capacity exhausted".into());
                }
                let object_id = self.next_graph_id;
                let new_id = object_id.checked_add(1).ok_or("graph id exhausted")?;
                let encoded = i64::try_from(object_id).map_err(|_| "graph id overflow")?;
                self.graph_objects.insert(
                    object_id,
                    GraphObject {
                        owner: id,
                        nodes: Vec::new(),
                        readers: BTreeSet::new(),
                    },
                );
                self.next_graph_id = new_id;
                let p = self.processes.get_mut(&id).expect("owner exists");
                p.registers[dst] = encoded;
                p.pc = next;
                self.pending_transition = Some(EventKind::GraphCreated {
                    graph: object_id,
                    owner: id,
                });
            }
            Op::GraphCopyNode {
                graph,
                source,
                dst,
                next,
            }
            | Op::GraphCopyNodeLocal {
                graph,
                source,
                dst,
                next,
            } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid destination register".into());
                }
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(source)?).map_err(|_| "invalid source node")?;
                let mut source_node = p
                    .code
                    .nodes
                    .get(index)
                    .ok_or("invalid source node")?
                    .clone();
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if object.nodes.len() >= self.max_nodes_per_process || !self.can_allocate(1) {
                    return Err("code storage capacity exhausted".into());
                }
                let new_index = object.nodes.len();
                let encoded = i64::try_from(new_index).map_err(|_| "node index overflow")?;
                if is_local_copy {
                    source_node.relocate_edges(index, new_index);
                }
                self.graph_objects
                    .get_mut(&object_id)
                    .expect("checked graph")
                    .nodes
                    .push(source_node);
                let p = self.processes.get_mut(&id).expect("owner exists");
                p.registers[dst] = encoded;
                p.pc = next;
                self.pending_transition = Some(if is_local_copy {
                    EventKind::GraphNodeCopiedLocal {
                        graph: object_id,
                        owner: id,
                        source_process: id,
                        source_node: index,
                        new_node: new_index,
                    }
                } else {
                    EventKind::GraphNodeCopied {
                        graph: object_id,
                        owner: id,
                        source_process: id,
                        source_node: index,
                        new_node: new_index,
                    }
                });
            }
            Op::GraphSetNext {
                graph,
                node,
                target,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node")?;
                let target_index =
                    usize::try_from(reg(target)?).map_err(|_| "invalid target edge")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if target_index >= object.nodes.len() {
                    return Err("invalid target edge".into());
                }
                let item = object.nodes.get(index).ok_or("invalid node")?;
                if item.clone().next_mut().is_none() {
                    return Err("node has no patchable edge".into());
                }
                *self
                    .graph_objects
                    .get_mut(&object_id)
                    .expect("checked graph")
                    .nodes[index]
                    .next_mut()
                    .expect("checked edge") = target_index;
                self.processes.get_mut(&id).expect("owner exists").pc = next;
                self.pending_transition = Some(EventKind::GraphNodeEdited {
                    graph: object_id,
                    owner: id,
                    node: index,
                    edit: "next".to_owned(),
                });
            }
            Op::GraphSetConst {
                graph,
                node,
                value,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node")?;
                let new_value = reg(value)?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if !matches!(object.nodes.get(index), Some(Op::Const { .. })) {
                    return Err("node is not a const".into());
                }
                if let Op::Const { value, .. } = &mut self
                    .graph_objects
                    .get_mut(&object_id)
                    .expect("checked graph")
                    .nodes[index]
                {
                    *value = new_value;
                }
                self.processes.get_mut(&id).expect("owner exists").pc = next;
                self.pending_transition = Some(EventKind::GraphNodeEdited {
                    graph: object_id,
                    owner: id,
                    node: index,
                    edit: "const".to_owned(),
                });
            }
            Op::GraphReadNext {
                dst,
                graph,
                node,
                next,
            } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid destination register".into());
                }
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id && !object.readers.contains(&id) {
                    return Err("access denied".into());
                }
                let mut item = object.nodes.get(index).ok_or("invalid node")?.clone();
                let outgoing = *item.next_mut().ok_or("node has no single next edge")?;
                let encoded = i64::try_from(outgoing).map_err(|_| "edge index overflow")?;
                let p = self.processes.get_mut(&id).expect("owner exists");
                p.registers[dst] = encoded;
                p.pc = next;
            }
            Op::GraphDrop { graph, next } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                self.graph_objects.remove(&object_id);
                self.processes.get_mut(&id).expect("owner exists").pc = next;
            }
            Op::GraphLaunch {
                graph,
                credits,
                dst,
                next,
            } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid destination register".into());
                }
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let requested =
                    u64::try_from(reg(credits)?).map_err(|_| "invalid credit amount")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if object.nodes.is_empty() || object.nodes.len() > self.max_nodes_per_process {
                    return Err("invalid executable graph size".into());
                }
                if requested > p.credits {
                    return Err("insufficient transferable credit".into());
                }
                let child_id = self.next_process_id;
                let next_id = child_id.checked_add(1).ok_or("process id exhausted")?;
                let encoded = i64::try_from(child_id).map_err(|_| "process id overflow")?;
                // Move, rather than duplicate, graph instruction nodes.
                let object = self
                    .graph_objects
                    .remove(&object_id)
                    .expect("checked object");
                let moved_nodes = object.nodes.len();
                let parent = self.processes.get_mut(&id).expect("owner exists");
                parent.credits -= requested;
                parent.registers[dst] = encoded;
                parent.pc = next;
                self.processes
                    .insert(child_id, Process::new(child_id, object.nodes, requested));
                self.next_process_id = next_id;
                self.pending_transition = Some(EventKind::GraphLaunched {
                    source_graph: object_id,
                    parent_process: id,
                    child_process: child_id,
                    transferred_credits: requested,
                    moved_nodes,
                });
            }

            Op::GraphEncode {
                graph,
                address,
                dst,
                next,
            } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid destination register".into());
                }
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let base = reg(address)?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if object.nodes.len() >= self.max_nodes_per_process || !self.can_allocate(1) {
                    return Err("code storage capacity exhausted".into());
                }
                let mut words = [0_i64; 5];
                for (offset, word) in words.iter_mut().enumerate() {
                    let offset = i64::try_from(offset).map_err(|_| "descriptor offset overflow")?;
                    let address = base
                        .checked_add(offset)
                        .ok_or("descriptor address overflow")?;
                    *word = *self
                        .cells
                        .get(&address)
                        .ok_or("incomplete instruction descriptor")?;
                }
                let candidate = Op::decode_instruction(words)?;
                let position = object.nodes.len();
                let position_reg = i64::try_from(position).map_err(|_| "node index overflow")?;
                self.graph_objects
                    .get_mut(&object_id)
                    .expect("validated handle")
                    .nodes
                    .push(candidate);
                let p = self.processes.get_mut(&id).expect("owner exists");
                p.registers[dst] = position_reg;
                p.pc = next;
                self.pending_transition = Some(EventKind::GraphEncoded {
                    graph: object_id,
                    owner: id,
                    new_node: position,
                    descriptor_base: base,
                    descriptor: words,
                });
            }

            Op::GraphGrantRead {
                graph,
                reader,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let reader_id = u64::try_from(reg(reader)?).map_err(|_| "invalid reader id")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if !self.processes.contains_key(&reader_id) {
                    return Err("unknown reader process".into());
                }
                if self.strict_accounting
                    && !object.readers.contains(&reader_id)
                    && !self.can_allocate(1)
                {
                    return Err("read grant storage capacity exhausted".into());
                }
                self.graph_objects
                    .get_mut(&object_id)
                    .expect("checked object")
                    .readers
                    .insert(reader_id);
                self.processes.get_mut(&id).expect("owner exists").pc = next;
            }
            Op::GraphRevokeRead {
                graph,
                reader,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let reader_id = u64::try_from(reg(reader)?).map_err(|_| "invalid reader id")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                self.graph_objects
                    .get_mut(&object_id)
                    .expect("checked object")
                    .readers
                    .remove(&reader_id);
                self.processes.get_mut(&id).expect("owner exists").pc = next;
            }
            Op::GraphReadTag {
                dst,
                graph,
                node,
                next,
            } => {
                edge(next)?;
                if dst >= REGISTERS {
                    return Err("invalid destination register".into());
                }
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id && !object.readers.contains(&id) {
                    return Err("access denied".into());
                }
                let item = object.nodes.get(index).ok_or("invalid node")?;
                let tag = item.opcode_tag();
                let owner = object.owner;
                let p = self.processes.get_mut(&id).expect("reader exists");
                p.registers[dst] = tag;
                p.pc = next;
                self.pending_transition = Some(EventKind::GraphTagRead {
                    graph: object_id,
                    owner,
                    node: index,
                    tag,
                });
            }
            Op::GraphReadField {
                graph,
                node,
                field,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node")?;
                let field_index =
                    usize::try_from(reg(field)?).map_err(|_| "invalid descriptor field")?;
                if field_index >= 5 {
                    return Err("invalid descriptor field".into());
                }
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id && !object.readers.contains(&id) {
                    return Err("access denied".into());
                }
                let instruction = object.nodes.get(index).ok_or("invalid node")?;
                let description = instruction.encode_instruction()?;
                let owner = object.owner;
                let word = description[field_index];
                let actor = self.processes.get_mut(&id).expect("owner exists");
                actor.registers[field] = word;
                actor.pc = next;
                self.pending_transition = Some(EventKind::GraphFieldRead {
                    graph: object_id,
                    owner,
                    node: index,
                    field: field_index,
                    word,
                });
            }
            Op::GraphReplace {
                graph,
                node,
                address,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid node")?;
                let base = reg(address)?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if index >= object.nodes.len() {
                    return Err("invalid node".into());
                }
                let mut description = [0_i64; 5];
                for (offset, word) in description.iter_mut().enumerate() {
                    let offset = i64::try_from(offset).map_err(|_| "descriptor offset overflow")?;
                    let key = base
                        .checked_add(offset)
                        .ok_or("descriptor address overflow")?;
                    *word = *self
                        .cells
                        .get(&key)
                        .ok_or("incomplete instruction descriptor")?;
                }
                let replacement = Op::decode_instruction(description)?;
                self.graph_objects
                    .get_mut(&object_id)
                    .expect("checked graph")
                    .nodes[index] = replacement;
                self.processes.get_mut(&id).expect("actor exists").pc = next;
                self.pending_transition = Some(EventKind::GraphReplaced {
                    graph: object_id,
                    owner: id,
                    node: index,
                    descriptor_base: base,
                    descriptor: description,
                });
            }
            Op::GraphCopyFrom {
                target,
                source,
                node,
                next,
            } => {
                edge(next)?;
                let target_id =
                    u64::try_from(reg(target)?).map_err(|_| "invalid target graph handle")?;
                let source_id =
                    u64::try_from(reg(source)?).map_err(|_| "invalid source graph handle")?;
                let index = usize::try_from(reg(node)?).map_err(|_| "invalid source node index")?;
                let from = self
                    .graph_objects
                    .get(&source_id)
                    .ok_or("unknown source graph handle")?;
                if from.owner != id && !from.readers.contains(&id) {
                    return Err("source graph access denied".into());
                }
                let source_owner = from.owner;
                let copied = from.nodes.get(index).ok_or("invalid source node")?.clone();
                let to = self
                    .graph_objects
                    .get(&target_id)
                    .ok_or("unknown target graph handle")?;
                if to.owner != id {
                    return Err("target graph access denied".into());
                }
                if to.nodes.len() >= self.max_nodes_per_process || !self.can_allocate(1) {
                    return Err("code storage capacity exhausted".into());
                }
                let new_node = to.nodes.len();
                let new_index = i64::try_from(new_node).map_err(|_| "node index overflow")?;
                let target_owner = to.owner;
                self.graph_objects
                    .get_mut(&target_id)
                    .expect("target validated")
                    .nodes
                    .push(copied);
                let process = self.processes.get_mut(&id).expect("actor exists");
                process.registers[node] = new_index;
                process.pc = next;
                self.pending_transition = Some(EventKind::GraphCopied {
                    source_graph: source_id,
                    source_owner,
                    source_node: index,
                    target_graph: target_id,
                    target_owner,
                    new_node,
                });
            }
            Op::GraphTransfer {
                graph,
                recipient,
                next,
            } => {
                edge(next)?;
                let object_id = u64::try_from(reg(graph)?).map_err(|_| "invalid graph handle")?;
                let recipient_id =
                    u64::try_from(reg(recipient)?).map_err(|_| "invalid recipient")?;
                let object = self
                    .graph_objects
                    .get(&object_id)
                    .ok_or("unknown graph handle")?;
                if object.owner != id {
                    return Err("access denied".into());
                }
                if !self.processes.contains_key(&recipient_id) {
                    return Err("unknown recipient process".into());
                }
                self.graph_objects
                    .get_mut(&object_id)
                    .expect("checked graph")
                    .owner = recipient_id;
                self.processes.get_mut(&id).expect("actor exists").pc = next;
                self.pending_transition = Some(EventKind::GraphTransferred {
                    graph: object_id,
                    former_owner: id,
                    new_owner: recipient_id,
                });
            }
            _ => unreachable!("only graph operations are dispatched here"),
        }
        Ok(false)
    }
}
