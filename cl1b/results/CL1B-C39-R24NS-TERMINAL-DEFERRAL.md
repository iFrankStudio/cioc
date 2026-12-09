# R24N-S implementation boundary (native acceptance pending)

Parent: 80bf465ab6eca83bfe238c14d0d5ad69fa30afbb. Four R timing cases x control/flipped, 288 planned lives and 18,432 planned requests; only arms6/8 change (32 matched pairs). Seven other arms remain negative controls. The graph history_read node changes from Const(0) to Read(TERMINAL_SEEN) in arm6 and the reverse in arm8. Same node, successors, addresses, retry logic, pause/latch, save/reset, world schedule and resource/truth gates. Ordinary mismatch still enters RETRY check. Read vs Const is a paid opcode difference; distinguish first mismatch exposure from terminal branch divergence, and do not assume cost neutrality. Native observer assertion and accounting latch tracking allow arm8 retained latch after deferred conflict; coverage unchanged. Compare exact pre-mismatch records, first mismatch query traces, negative controls and per-life timing/cost/actual opportunity denominators. Reproduce R controls independently before acceptance; inspect resource effects and actual branch exposure before causal claims. No autonomous policy-learning claim. Native results pending.


## Interim native evidence (2026-12-09; not final acceptance)

Source fd79a6a224413b2734467af7b930f65c4dc00786; [run 48216692333](https://github.com/iFrankStudio/cioc/actions/runs/48216692333). Initial run 48216414045 failed before execution because shallow checkout omitted historical fixture b15d33de; fetch-depth:0 fixed initialization without changing policy. All four flipped jobs passed native execution and both audits. Migrating, return21 and return27 controls passed and exactly reproduce R ordered SALE/LIFE/QUERY records after stripping CI timestamps; return24 control and final compare job pending at snapshot. All four flipped jobs independently compared against archived R controls: 2304 SALE rows and 36 LIFE rows each, and seven nonintervened arms reproduce their R SALE/LIFE/QUERY records exactly.

| Case | Arm | R hard sales / 48 | S flipped hard sales / 48 | First fresh R -> S | First hard sale R -> S | World spent R -> S |
|---|---:|---:|---:|---|---|---|
| migrating | 6 | 24 | 28 | 36 -> 33 | 48 -> 45 | 92950754 -> 92969318 |
| migrating | 8 | 28 | 24 | 33 -> 36 | 45 -> 48 | 90510514 -> 90491950 |
| return21 | 6 | 24 | 28 | 36 -> 33 | 48 -> 45 | 96030666 -> 99162798 |
| return21 | 8 | 28 | 24 | 33 -> 36 | 45 -> 48 | 99162798 -> 96030666 |
| return24 | 6 | 32 | 24 | 30 -> 36 | 42 -> 48 | 90522798 -> 98492610 |
| return24 | 8 | 24 | 32 | 36 -> 30 | 48 -> 42 | 98492610 -> 90522798 |
| return27 | 6 | 28 | 32 | 33 -> 30 | 45 -> 42 | 90507374 -> 92984742 |
| return27 | 8 | 32 | 28 | 30 -> 33 | 42 -> 45 | 90525938 -> 90507374 |

Flipped job IDs migrating 148006224064, return21 148006223300, return24 148006223706, return27 148006223360. S control IDs respectively 148006223404, 148006222984, 148006223382, 148006223355. Each of the 32 affected life pairs has first observed SALE record difference and first deferral decision difference at epoch16, the first terminal conflict. For migrating/return21/return24, exact records before first ordinary mismatch and exact query prefix through first ordinary mismatch (epoch5/6) verified; return27 exact queries through epoch16 verified. This argues against early resource differences as a driver: no observed SALE difference before terminal conflict. All four timing cells exchange hard throughput and recovery-start/sale timing when the terminal-history predicate is flipped, while world costs need not exchange exactly (pause policy differs). This is strong fixture-local evidence for the causal role of terminal conflict deferral in recovery timing, not a proof of universal superiority or endogenous policy learning. Before final acceptance, require the remaining R reproduction, CI paired report, exact normalized QUERY prefixes through epoch16 for all pairs, per-life cost/denominator checks and correctness accounting. No B3/B4 promotion.
