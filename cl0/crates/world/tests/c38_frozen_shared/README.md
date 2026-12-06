# C38 frozen shared fixtures

This directory stores byte-identical frozen CIL graph fragments and buyer implementations used by more than one experimental target (or more than one arm of a target). Experiment-specific producer dispatch, trial code, assertions, and unique graph fragments remain under each study directory.

## Maintenance

- Preserve instruction order, absolute PC comments, register operands and control-flow edges. Never rewrite a frozen fragment in place to implement a new study; create a new file when its content changes.
- Share only byte-identical complete fragments or whole buyer implementations. A filename is not proof of semantic identity. The suffix on newly consolidated files is the prefix of the original Git blob SHA; identical historical fragments retain their existing canonical filenames.
- Each producer and buyer imports either its own local fixture or a canonical file in this directory, never another study's directory. Keep all new shared include paths in the owning study's GitHub Actions push paths.
- Keep independent study controls and assertions unchanged; source-level relocation is not evidence of behavioral improvement.
- `migration-map.json` records historical source locations and their canonical destinations for the consolidation from a4dee28a4775d01dbbd358eff9a0520e4abe668d. All migrated destination blobs were checked against their original Git blob SHA. The map is provenance only, not a runtime loader. Local `buyer.rs` files remain thin direct includes.

New shared fixtures must follow the same rule. Validate the affected dedicated experiments, not unrelated historical campaigns.
