# R24N-U5 — paid buffer fidelity and restart-state diagnostic

## U3/U4 acceptance, 2026-12-11

At `1c3e62fa43057a34a248a1673c15fb8408ef3bb3`, corrected U3 run [48728734737](https://github.com/iFrankStudio/cioc/actions/runs/48728734737) passed all 3 native/audit jobs. U4 run [48728734802](https://github.com/iFrankStudio/cioc/actions/runs/48728734802) passed all 6 native/audit jobs and all 3 equal-cost/historical comparison jobs. The original failed U3 remains an audit failure, not a green run. U4 promotion and sham preserve refusal and parsed behavior; each affected conflict costs exactly 3 additional native instructions versus the historical reference. U4 is a pointer component gate, not a restart.

## Retrospective query ledger audit

Read the complete U4 promote native job logs through GitHub, not just the workflow status. Joined each PREFIX record to its SALE, ordered QUERY records, and terminal DECISION by (arm, stream, advance, epoch). Verified each logged pointer equals 2096+4*query count, all prefix queries have replay=true and sequential indices, and each case contains 36 lives and 2304 completed request records. For retry=1, matched the next later same-life, same-target request with restored=0 and a fresh query. Observed values and noise flags are experimenter-only; no truth, noise label, scenario, or future information is available to the actor.

| Case | Promote native job | Conflicts | Conflicts with noisy query | Spent-retry conflicts | Spent-retry contaminated | Paid records per spent retry | Next fresh epoch |
|---|---:|---:|---:|---:|---:|---:|---:|
| baseline | 149792605854 | 40 | 32 | 8 | 8 | 1 | 30 |
| clean27 | 149792605874 | 40 | 24 | 8 | 0 | 2 | 30 |
| move27 | 149792605857 | 48 | 24 | 8 | 0 | 2 | 36 |

All 24 spent-retry prefixes overlap the subsequent fresh query sequence completely. Baseline epoch27 has input (9,1,-6), observed 2, truth 1. Clean27 epoch27 and move27 epoch33 have inputs (9,1,-6), (-9,1,-9), observed 1,1, truth 1,1. In all 24 matched later requests, the fresh query sequence additionally contains (9,1,-5), with observed 1 for all three inputs; all 24 later requests still refuse. These are descriptive later-request comparisons, not a same-request counterfactual or evidence of restart benefit. Clean current feedback can conflict with stale stored evidence; a conflict is not an oracle for current corruption. A correct pointer is not an integrity proof for the actual retained records.

## U5 prospective native diagnostic

Run only U4 promote with a passive observer: 3 scenarios x 36 lives = 108 lives, 6912 planned requests. Keep the exact U4 behavior and accounting, compare against same-case U4 promote artifacts. Check the actual active buffer words (three input coordinates and observed response) against every paid current-request replay query at feedback_bad. Verify length, uniqueness, order, and pointer; do not allow stale checkpoint responses to replace observed responses. Observe the first PC2242 gate per request, expanded search and protocol cells (including 330-series scratch), training/query buffer, registers and remaining credit. Compare spent-retry conflicts to subsequent fresh gates; differences are diagnostic, not equality requirements. No actor modifications beyond accepted U4 promotion, no extra world resources, no extra native instructions, no new cells, no kernel change. The observer does not query the world on the actor's behalf.

This additional gate was chosen because U3 sampled only part of search state and U4 asserted pointer length but not content. Native U5 results pending. Only after actual buffer fidelity and control-state diagnostics should a paid, bounded fresh-search path be piloted. It must keep all current-request query uniqueness, settlement correctness and resource conservation gates; treat observed responses as fallible; use no future response or oracle labels to decide; preserve refusal on insufficient credits and compare to equal-cost sham. Do not restore invalid executable state. B3/B4 NOT MET.
