# R24N-M interim result / R24N-N late-recovery follow-up

At [run 48085484631](https://github.com/iFrankStudio/cioc/actions/runs/48085484631), commit 0bc7d9fcdc8565cc74b9d1331f4a5cd70559a370, cutoff22 (147544703954), cutoff30 (147544704073) and cutoff38 (147544703491) completed successfully; cutoff10 remains in progress at the time of this record. Focused run 48085484499 succeeded. This is an interim archive, not final M acceptance. Each completed cutoff has 36 lives, 1656 planned/attempted opportunities, no stranded or unarrived. Arm-level counts below aggregate four matched lives.

| Cutoff | Clean hard opportunities per arm | Arm6 hard sales | Arm7 hard sales | Arm8 hard sales | Arm7/8 first hard sale | Arm8 vs7 paid world saving |
|---:|---:|---:|---:|---:|---:|---:|
|22|32|8|12|12|39|1306408|
|30|24|0|4|4|45|1959612|
|38|12|0|0|0|none|3266020|

For cutoffs22 and30, all four arm7/8 lives acquire on the sixth clean hard opportunity; cutoff38 leaves only three clean hard opportunities per life. In the hard-first no-advance arm8 at cutoff38, epoch39 detects a terminal-history conflict, epoch42 saves ordinal1529 frontier, epoch45 restores1529 and executes 1224 markers before saving; no resource exhaustion. This closely matches the first three clean opportunities in cutoff30, which eventually succeeds at45. The data support a finite opportunity bottleneck, not proof that recovery must occur. Arm6 delays invalidation by a request and fails at cutoff30 within the 46-epoch horizon. Arm8 saves world computation versus7 without changing service in the three completed timing cells; arm8 is not necessarily economically best at every horizon (at38 arm6 has higher seller net because it has spent less on as-yet-unproductive learning). No B3/B4 acceptance.

## R24N-N preregistration

Extend the cutoff38 condition from 46 to 64 requests by appending six repetitions of [0,0,1] after the existing prefix. Same nine arms, four finance/order configurations, two feedback modes (persistent and recovering at38). 36 lives per mode, 2304 planned requests per mode; 24 hard per life, nine clean hard opportunities per recovering life. No change to VM code, storage, prices, search cap, or initial funding; easy demand pays through existing settlement. Shared L auditor accepts optional extra_cycles (default zero, retaining L/M behavior); retain the R24NL log schema and use distinct workflow artifacts.

Prediction made before running N: arm7 and8 will acquire the hard solution on the sixth clean hard opportunity (epoch54) in all four lives, then reuse at57/60/63; persistent control should not acquire. Compare arm6 (one extra deferred conflict), arm3/4 immediate invalidation and arm0/2. Explicitly compare the first46 request log rows against M cutoff38 and L persistent to detect observable horizon leakage. If predicted acquisition fails, inspect frontier, credits, correctness and replay rather than retroactively altering prediction. If it succeeds, move beyond detectable replay conflict to test changes outside replay coverage, not another redundant horizon sweep. No generalization to autonomous policy creation.

## Completion addendum: cutoff10

Job 147544704472 subsequently passed. All four M matrix jobs now succeeded (144 lives, 6624 attempted opportunities, zero stranded/unarrived). At cutoff10 (60 clean hard opportunities per arm), hard sales by arms0–8 respectively: 0,22,0,34,34,42,42,42,42. Arms5–8 are identical in aggregate: 154 correct sales, 71,074,608 world spend, 299,976,572 seller net, 558,713,636 full adjusted world saving. First correct hard sale at epoch20 for both no-advance lives and18 for both advance lives. No terminal event, terminal-history conflict or pause in arms5–8. Bounded deferral benefits early recovery relative to immediate invalidation (42 vs34 hard sales), while history-conditioned invalidation benefits late recovery after a terminal event. Sticky latch is inactive before terminal history exists. Thus evidence supports context-dependent validity decisions, not universal immediate invalidation. N prediction remains unchanged.
