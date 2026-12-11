# R24N-U0 — observation identifiability before adaptive policy

Status: OBSERVATION_AUDIT_NOT_LEARNING. B3/B4 NOT MET.

## Source and method

Reanalyzed the repaired T run https://github.com/iFrankStudio/cioc/actions/runs/48236307918 at 00820ab84a5cf9b1655530ef44d909d5a5a989ea. Downloaded the paired report artifact 16252945756 and all 16 factorial native artifacts; ZIP SHA-256 values matched the Actions artifact metadata. The offline script `cl1b/analysis/r24nu_observation_preflight.py` was executed against those files. It checks all 128 edge/life records against native decision logs, checks both sides have identical candidate observations at first effective exposure, and excludes the eight unexposed edges from feature grouping. The other seven arms and endpoint controls remain covered by T's original comparator, not rerun here.

Reproduction: download the paired report ZIP and the 16 native ZIPs from the above run, name native files r24ntu-<case>-<variant>.zip, then run `python cl1b/analysis/r24nu_observation_preflight.py REPORTS.zip NATIVE_ZIP_DIR`. The script emits input hashes, edge deltas, exposure counts and feature collision summaries.

The primary diagnostic label is the change in hard sales from permitting the changed bit. This is an evaluator-only counterfactual label, not a reward exposed to CIL. We chose this endpoint for identifiability, not a complete fitness objective; cost and latency remain separate. Group within each factorial edge (the other bit fixed). No epoch, schedule, target ID, truth, noise flag, publication ordinal or life ID enters the candidate features. The log-derived query histories are hypothetical observations: their retention and read/write costs are not yet implemented.

## Findings

| Candidate observation | Mixed-sign groups | Pairs in mixed groups | Minimum aggregate hard-sale regret |
|---|---:|---:|---:|
| seen/retry | 2 | 56 | 32 |
| + current replay input and observed response | 2 | 40 | 24 |
| + prior conflict observations and decisions | 2 | 40 | 24 |
| + count of earlier query responses | 0 | 0 | 0 |
| + full earlier nonempty query groups (instead of count) | 0 | 0 | 0 |

The regret is the sum of the smaller loss from always permitting or always discarding within each mixed group, relative to a retrospective per-pair oracle. It is a descriptive lower bound for deterministic policies restricted to that feature set on these sampled pairs, not independent statistical evidence or a bound on arbitrary CIL state. Repeated matched lives share trajectories.

For 00→01, return21 and return27 each lose one hard sale per life, while return24 gains two. All 24 pairs have the same current replay input/response (9,1,-6 → 2) and the same recorded prior conflict observations/actions. For 10→11, return24 gains two and return27 loses one in 16 otherwise indistinguishable pairs; return21 has no effective later exposure. Thus the conflict-local observations cannot select the retrospectively better action for all these cases.

Adding query count separates the observed cases. Prior query counts for 00→01 are 23/25/27/29 for return21/return24/return27/migrating respectively; for 10→11 they are 24/26/28 for return24/return27/migrating. At first exposure all four schedules have count 13. The apparent separation is highly suspect: the count is a proxy for progression through this particular request sequence. Full history also separates this sample but does not establish transfer, causality, paid storage feasibility or learning. Only one schedule has a positive later-permission effect.

## Decision and prospective gate

Do not encode a count threshold, a schedule classifier, or a learned policy trained on these four trajectories. First establish whether useful information survives when the number of prior observations and the environmental recurrence are independently varied. Construct a native, matched fixed-policy experiment with varied request ordering or extra legitimate requests, keeping actor visibility limited to ordinary CIL observations. Include matched unchanged schedules, count-matched different recurrence cases, and recurrence-matched different count cases. Verify actual decision exposure, prefix equality, accounting, correctness, and no extra host metadata; if a perturbation changes the causal opportunity, report that rather than calling it a successful deconfounding intervention. Keep new schedules held out from policy design. This is a prospective design, not an executed native experiment.

Only if a candidate observation has predictive value beyond progression proxies should we implement a paid, bounded state update and compare it with frozen and sham-update controls. No autonomous learning or open-ended evolution claim is supported by U0.
