# R24N-U13 acceptance and U14 decision gate — paid work without new evidence

2026-12-11 UTC. Source: [4bf5755](https://github.com/iFrankStudio/cioc/commit/4bf5755956315bd7f92b96b1ebff85b881d4d7af). [U13 native and matched comparison run 48785704618](https://github.com/iFrankStudio/cioc/actions/runs/48785704618): resume job 149985373148, sham job 149985373631 and compare job 149988519624 all SUCCESS. Independently parsed both complete native logs and the U12 retention (149932431113) and discard (149932430501) logs: 36 lives and 2,304 request rows in each log; 72 new native lives, 4,608 requests. All eight affected keys are arm 6/8 crossed with stream0/advance0 or stream1/advance0,2M,5M. These are deterministic configurations, not IID samples.

## Accepted negative causal result

At epoch27 the three observed query answers were correct; epoch30 replay receives observed 2 instead of truth 1 at input 9,1,-6. U13 discards the checkpoint before the matched sham/resume branch; both policies have the same exposure. Resume runs additional native computation but emits no additional query, checkpoint or sale. The following independently extracted numbers hold for **each** of eight pairs, not just means:

| Metric | U13 sham | U13 resume | U12 discard | U12 retention |
|---|---:|---:|---:|---:|
| Epoch30 world expenditure | 2,792 | 1,935,288 | 2,786 | 2,783 |
| Epoch30 query count (all replay) | 1 | 1 | 1 | 1 |
| Epoch30 sale | 0 | 0 | 0 | 0 |
| Epoch30 new checkpoint | 0 | 0 | 0 | 0 |
| First subsequent hard sale epoch | 45 | 45 | 45 | 42 |
| Lifetime correct sales | 47 | 47 | 47 | 48 |

Resume minus matched sham: correct sales 0, seller net -1,932,496, world spent +1,932,496. The entire lifetime world cost difference is already present at epoch30 (15,459,968 extra world units over eight paired configurations, descriptive sum only). All 28 unaffected life summaries match between U13 variants. Resume vs historical U12 discard: 0 sales, -1,932,548 net, +1,932,548 world expenditure. Resume vs historical U12 retention: -1 sale, -10,248,441 net, +4,248,207 world expenditure. Historical policies have differing instrumentation overhead; these are absolute differences, not a single-factor causal contrast. Full raw logs and workflow comparison are the primary evidence. No new native trials were run for this retrospective extraction.

This is a negative result for unconditional immediate re-entry under current feedback noise, not proof that all re-entry is unprofitable. It establishes work without additional *external observation* or new checkpoint, not a complete absence of internal computational progress. U11's old-corruption result and U13's current-noise result prohibit promoting the unconditional policy. Correct stored observations do not imply a completed executable solution.

## Next decision gate: separate preservation from computation

A mismatch is not a diagnosis of which record is corrupt. For two hypotheses (stored evidence wrong versus current evidence wrong), the same unequal pair of values can be generated in either world; the actor is not entitled to a truth label or a fault schedule. Prefix length is not established as a sufficient statistic. Retention of bytes is not permission to execute or sell an unvalidated checkpoint. The existing U12 retry control is the minimal bounded-quarantine comparator, not a newly invented mechanism.

Proposed U14 component pilot (protocol only; not yet implemented or executed):

1. Reuse U10/U11/U12/U13 frozen logs for baseline acceptance, and inspect the exact CIL paid path from the first conflict to the first fresh query/exit. Attribute paid instructions and resource debits, including reserve checks, without interpreting external truth as actor input. Separate the incremental 1,932,496 world units into actual native work and other charges before naming a hot path. If logs cannot resolve paid PCs, collect a source-pinned native trace in the original cases, preserving all existing accounting and behavior gates.
2. Before selecting a new policy, make a controlled two-context contrast (old-evidence corruption and current-evidence corruption) with the same request budgets, demand schedule, initial resources and paid observation interface within each context. Keep existing U10 retention and U11 sham/resume as comparators. A quarantine policy preserves the contested checkpoint after the first mismatch, prevents use/sale until normal paid revalidation succeeds, and permits bounded invalidation only after another paid conflict. It may not overwrite the quarantined record with a competing partial search without an explicitly paid, bounded second slot; the existing retention policy is sufficient for the initial pilot.
3. The distinct question is whether a paid, budget-bounded fresh-search probe can contribute useful progress while preserving the option to retry the old checkpoint later. First isolate feasibility of a non-destructive probe and its storage/compute cost; if the same slot would be overwritten or the paid budget cannot support the probe, record infeasibility rather than adding free storage, budget or truth. Match instrumentation with an equal-cost sham branch; expose only actor-readable credits, prior paid observations and explicit request state. Do not use epoch, case, truth, noisy flag or retrospective outcome as a branch input. Do not select a numerical cap from the eight already known pairs and call it heldout.
4. Preregister independent response faults, time-to-next-demand, and budget strata before any new policy is executed. Each case must have same source up to intervention, matching paid prefix, no double settlement, no duplicate query, no unvalidated sale and no stranded request. Count all resources including storage occupancy and probes with no new evidence. Report per-case correct sales, seller net, world expenditure, recovery latency, false discard and false retention; publish negative cases. No claim of general advantage unless independently frozen cases show a net benefit with no correctness regression. No claim of endogenous learning from a researcher-authored bounded policy.

For policy accounting define realized regret relative to a specified fixed comparator as net(comparator)-net(policy), subject to preserving correctness and feasibility. Avoid a clairvoyant per-case selector as an executable benchmark; it can only be an explicitly labelled descriptive oracle bound over the fixed policies. A future option value depends on demand, future evidence and the full paid holding/revalidation cost, none available free to the actor. The next action is paid-path trace feasibility, not yet another unconditional retry rule.

B3/B4 NOT MET. U13 component acceptance is a replicated-within-configurations economic counterexample, not a breakthrough in autonomous individual evolution.
