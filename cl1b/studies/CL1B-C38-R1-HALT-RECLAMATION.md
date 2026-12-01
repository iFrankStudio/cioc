# C38-R1 — explicit opt-in normal-halt reclamation

Parent ba5ff02b7fc7134fffecf3998a779d428aba1387. Kernel prototype 590cee72bd4ac1abeb480c9d30f77488c5793335; native gates ba6cb4d1826420dae705d5714fa0dc7446968659; CI 1c48f296bca5193e480030c9c86a2c74932b4da6. Evidence status IMPLEMENTED_UNCOMPILED / NATIVE_NOT_VERIFIED. No change to CIL opcode tags.

## Generic substrate proposal

World::with_reclaim_halted_processes() requires a fresh strict-capacity world. Default false and omitted in serialized legacy worlds. Successful paid Halt is the only triggering instruction. After its ordinary instruction charge, reclaim the process record and its executable code/header only if it has no owned graph object and no graph read grant. Transfer its remaining private balance into the neutral pool using checked addition. Existing shared cells and historical writer provenance are not erased. Preserve Halt event with credits_after=0 for reclaimed process; event and snapshots together distinguish reclamation from retention; no dedicated reclamation event yet. Trap, external Disable, zero-credit waiting, graph ownership and outstanding grants do not cause reclamation. Explicit host loading in opt-in world rejects IDs below monotonic next_process_id to avoid reusing historical identities. GraphLaunch continues existing monotonic allocation. This is a researcher-selected neutral lifetime law, not learned code repair, no actor-specific rescue or injected resource. New opt-in world can affect code which expects stopped process inspection or transfers to old IDs; legacy law remains default. Historical log is lab-only and still grows; this does not reclaim observer history or shared data.

## Frozen native predictions (not observations)

Same six-node producer repeatedly creates/copies one Halt and launches child with 2 private credits. Strict capacity9, parent7 units, initial70 total private credits, pool0, no host replenishment. Compare identical program under default retention and opt-in normal-halt reclamation. Each successful cycle costs5 parent instructions and1 child Halt instruction, with one unused child credit; parent's gross decrement7. Under reclamation the one unused credit moves to pool and two storage units become available again. Without reclamation next GraphNew consumes one credit and traps at capacity.

| metric | retention prediction | reclamation prediction |
|---|---:|---:|
| successful launches | 1 | 10 |
| paid steps | 7 | 60 |
| peak units | 9 | 9 |
| final occupied units | 9 | 7 |
| final neutral pool | 0 | 10 |
| final aggregate inventory | 63 | 10 |

No net resource creation. Parent cannot use returned pool without separately paid existing draw operations; test intentionally does not draw. Reclamation is not indefinite survival. Two additional focused native tests check graph-owner and trap retention, read-grant retention, opt-in snapshot roundtrip and legacy JSON omission. Stopped owner/read-grant holders can still strand resources; no native self-revoke, automatic orphan cleanup or post-trap collection proposed here. This is process-level reuse, not live-node reclamation or in-process code replacement. Cost of host reclamation traversal treated as substrate law (one ordinary Halt charge), not fully proportional to actual CPU complexity. Capacity metric is native abstract units, not physical byte metering.

## Verification and next gate

Local environment confirmed cargo and rustc unavailable and GitHub DNS resolution unavailable. C38-R0 and R1 workflow status checks returned no statuses; workflow-run connector lists only pull-request runs, so no actual push CI conclusion is available. Tests and kernel are committed, but neither compilation nor native outcome has been verified. CI now runs only C38 R0/R1 and the outstanding C36 R6/R7/R8 integration gates in separate jobs. Do not elevate evidence before actual native logs are available. Before further kernel changes, validate compile, conservation and legacy compatibility, then consider explicitly reusable in-process executable slots with guest-visible replacement/reclamation semantics and equal data/register controls. B3/B4 NOT_MET.

Native command: cd cl0 && cargo test --locked -p cl0-world --test cl1b_c38_r0_native_reuse_lifetime --test cl1b_c38_r1_halt_reclamation -- --nocapture
