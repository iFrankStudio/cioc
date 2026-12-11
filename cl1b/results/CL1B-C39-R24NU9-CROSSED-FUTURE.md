# R24N-U9 — crossed future response and demand

2026-12-11. Accept U7 run [48757167477](https://github.com/iFrankStudio/cioc/actions/runs/48757167477) and U8 run [48758408125](https://github.com/iFrankStudio/cioc/actions/runs/48758408125): each two native jobs and one comparison passed. U8 offline horizon reproduction also passed. U6/T/focused regressions at 2b3b2eae passed; a prior focused run 48757842165 was cancelled, not accepted as green.

## Results independently reconstructed from native logs

U7 sham/restart jobs 149887459308/149887458752; U8 sham/restart 149891712906/149891712852. Each case 72 lives, 4608 completed requests; 8 affected matched pairs per case, identical within-case metrics across four resource/demand configurations and two arms. Not IID. No wrong sales or stranded requests. All exposures at epoch27; one exposure per affected life.

| Environment | Extra immediate world cost | New checkpoint | Lifetime delta correct sales | Lifetime delta world cost | Delta seller net |
|---|---:|---:|---:|---:|---:|
| U6 clean27 | 2000902 | 1 | +1 | -314752 | +6314986 |
| U7 changed fresh response | 2001344 | 1 | -2 | +1992957 | -13993425 |
| U8 delayed demand | 2000902 | 1 | +1 | -314752 | +6314986 |

U7 changes only the post-decision third query response 1->2 at the relevant exposure; identical matched pre-decision history, two paid replay records, resource and decision records. 8/8 net sign reversals against U6 clean27. This falsifies deterministic ex-post optimal binary restart selection from that matched decision evidence across these futures, not statistical decision-making. Both branches produce a new checkpoint; publication alone is not a quality certificate. U7 restart briefly appears beneficial at epochs30..39 (seller delta +1108 to +2243626), but then loses two sales and ends at -13993425. First positive balance is not durable payoff. No oracle labels are supplied to the actor.

U8 preserves the entire exposure request. All eight pairs retain the useful checkpoint effect across 24 unrelated target0 requests. Net first positive epoch55 (offset28); world saving first positive epoch56 (offset29), versus epoch39 (offset12) and epoch42 (offset15) in U6. Both cross net at fourth subsequent target1 opportunity and world saving at fifth. Final deltas identical, not general proof of time-invariant memory or survival under resource scarcity; demand permutation also shifts income timing.

## Prospective missing factorial cell

Cross the two accepted future forks: U7 fresh-response perturbation at epoch27 and U8 demand permutation starting epoch28. Keep the actor graph, resource laws and horizon unchanged. Only 72 new lives / 4608 planned requests; reuse U6/U7/U8 artifacts. Compare crossed case to U8 using U7's matched response comparator, to U7 using U8's matched demand comparator. Preserve all native resource/correctness assertions and existing accounting. Extend the opt-in audit to accept both already defined world interventions at once, without changing default cases. Compute the difference of restart treatment effects: (crossed minus U8) minus (U7 minus U6), separately for sales, net and world saving, both at common relevant-opportunity count 0..12 and final horizon. Do not force favorable effects or zero interaction. Report first and durable/terminal benefits separately. The causal question is whether a harmful checkpoint also persists across unrelated demand and whether apparent temporal profit is misleading under joint future uncertainty. This is the last missing cell of this specific 2x2, not a learned strategy. Subsequent work should examine bounded provisional checkpoint investment and paid evidence of later outcomes, rather than adding an oracle classifier for restart.

U9 native pending. B3/B4 NOT MET.
