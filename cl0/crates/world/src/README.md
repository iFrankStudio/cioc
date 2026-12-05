# World crate implementation map

- `opcode/`: stable instruction definitions, encoding, edge relocation and decoding.
- `model/`: process, events, graph and world state, intervention schema and persistence defaults.
- `runtime/`: configuration and resource accounting, interventions, scheduling, ordinary instructions, compute transfers and graph operations.
- `tests/`: existing unit tests grouped by responsibility, preserving test names.

The crate root uses explicit `include!` for implementation fragments so that existing private access, public type paths, persistence defaults and test paths do not change. These are implementation files, not additional crates. Prefer keeping a new implementation concern in its own file; do not append unrelated features to `lib.rs`. Changes to the world kernel are scientific changes when they alter opcode behavior or accounting; keep them separate from structural refactors. Never renumber the stable opcode ABI.

Run `cargo test --locked -p cl0-world --lib` from `cl0/` for unit regressions, and use the relevant native integration target for experiment regressions.
