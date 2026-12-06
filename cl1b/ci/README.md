# CL-1B native CI ownership

The historical focused campaign retains its 104 Rust integration targets and 63 independent observers. The 26 legacy standalone targets keep their existing workflows. The 84 explicitly registered dedicated targets (81 workflows) include C19a, C19b, C20, C21 and the additional 80 C28–C39 targets. The total remains 214.

`native-routing.py` checks that every active top-level CL-1B Rust integration target belongs to exactly one manifest, and that each newly registered dedicated workflow declares both the exact push path and native test command. A new unregistered source, missing source, or broken owner declaration fails the routing audit. Existing historical observer checks are not suppressed.

A change confined to dedicated sources/workflows runs the lightweight ownership audit rather than the historical focused campaign. Dedicated workflows remain responsible for actual evidence on main pushes or manual dispatch; a routing-only success, including on a pull request, does not certify native behavior. Kernel, build, focused CI, and routing-manifest changes retain the historical full-suite trigger. Dedicated kernel-wide coverage is a separate concern; this change does not claim a full 214-target execution.

To add a dedicated campaign: register its integration target and owner in the TSV, ensure its workflow triggers on the target and all imported fixture paths, and preserve its original execution and evidence protocol.

## Focused execution modules

`run-focused.sh` runs from `cl0/` and retains the original selection, failure accumulator and log order. It sources `focused-run-native.sh`, `focused-replay-g3q.sh`, and `focused-replay-policy.sh` in the same Bash process so the selected targets and failure count remain shared. `run-observers.sh` reads `focused-observers.txt` in original order and still requires all 63 observations. Evidence publication remains inline in the write-permission job, including its original isolated-branch behavior.

## Frozen fixture dependency audit

The lightweight routing job recursively follows literal Rust `include!` paths for modular C19a/C19b/C20/C21, C38 and C39-R3, R20a/b/c/d and R21a/b/f/g/h/j/k/l dedicated targets. It rejects missing files, include cycles, paths outside the integration-test tree, direct cross-study imports, and missing exact or directory-recursive push triggers. Nested fixture changes trigger routing without requiring the historical focused campaign; each affected dedicated workflow remains responsible for actual native evidence. Monolithic and other historical experiments are outside this additional audit's scope.
