# C37-R2 — bounded persistent recipe reuse

Parent 81e080aa1f7fa5c82d48b29c19750b51987c45bb; executable be1b291a63f458a4f97b976779f9463608b020b6. 120 paired scenarios, 480 abstract worlds, 138240 offered requests per arm. Six new seeds, five temporal regimes, horizons16/128, initial8000/100000, sixteen announced task epochs. Task, training and production random streams separated; same task/training sequences across horizons. The 315 canonical descriptors of R1 represent 159 distinct polynomial functions, audited by the observer on a Cartesian grid of 5 distinct integer coordinates per variable (degree <=4 in each variable). That signature is used to construct and classify schedules and audit learned recipes, never to select a candidate or indicate a hit to the policy. Numeric values are exactly representable for these ranges. Related tasks share a target first-node descriptor but have distinct full polynomial semantics, not necessarily a unique first-node decomposition.

All arms use eight paid training observations, the same factored search with enumeration7+group1 (more conservative than R1), three paid post-selection checks, same packed production engine and reward20. Reset discards prior recipe. Cache1/4 retain verified full recipes in one/four FIFO entries, seven modeled units each; read, compare with all eight training samples, store, evict, update and release charged. No task ID or free match oracle. Cache4_off performs the same memory lookup, but even on hit runs ordinary search and does not use the hit recipe; it retains memory and charges lookup. This is a policy-level reuse ablation, not native same-source physical suppression. All arms use cap136, base47, with actual occupied space counted, not equalized padding. First exploratory run at cap128 failed the storage assertion; theoretical peak129, increased cap to136 for all arms and reran the complete matrix. No native graph generation in R2. Finite private abstract ledger with external reward, not native conserved exchange. Host arrays, candidate generator, and arithmetic operation costs are abstract, not native VM measurements.

| arm | complete /120 | correct | wrong | paid | nonnegative complete | peak |
|---|---:|---:|---:|---:|---:|---:|
|reset|60|78576|0|4684122|0|101|
|cache1|60|78576|0|4721814|0|108|
|cache4|63|84720|0|3943909|7|129|
|cache4_off|60|78576|0|4782435|0|129|

All-arm complete subset consists of the 60 high-credit scenarios, 69120 correct outputs per arm. All learned recipes audited semantically equivalent and no false memory hits in observed cohort. Not proof of robust induction beyond this grammar, under noise, or under adversarial observations.

| arm | paid | setup | net | attempts | hits |
|---|---:|---:|---:|---:|---:|
|reset|4015078|3179878|-2632678|153542|0|
|cache1|4052798|3217178|-2670398|153542|0|
|cache4|3186168|2349372|-1803768|106540|276|
|cache4_off|4113434|3276638|-2731034|153542|276|

Cache4 saves 828910 paid units vs reset, 927266 vs reuse-disabled, with same output. Low credit cache4 completes3/60 (two nonnegative) vs0/60 others; higher aggregate low-credit paid cost reflects more work, not worse per-output efficiency. No indefinite sustainability: all high-credit arms have negative aggregate net.

## Regime dependence, high-credit matched cohort

| regime | reset paid | cache4 paid | cache4 hits | cache4 nonnegative /12 |
|---|---:|---:|---:|---:|
|cycle3|837868|336266|156|5|
|cycle6|812984|830592|0|0|
|novel|782794|800486|0|0|
|related|748810|766474|0|0|
|switch|832622|452350|120|0|

Cycle3 repeats three semantic tasks; cycle6 cycles six tasks beyond FIFO capacity; novel has sixteen distinct functions; related shares first-node structure in two blocks of eight distinct functions; switch alternates two disjoint banks of three. Cache1 gets zero hits by construction of these schedules (no immediate repeats), so do not generalize its negative result to other schedules. Cache4 hits 276 of 396 previously encountered task epochs, no hits on 564 new-function epochs. Repeated setup falls from 1370960 to495362 (63.87%); novel setup rises from1808918 to1854010 (2.49%). Repeated benefit is exact task-function reuse, not compositional transfer. All memory arms still pay all eight observations and three checks per reached epoch; the benefit is less search, not reduced information acquisition. FIFO capacity mismatch causes total thrashing on cycle6.

Next: C37-R3 test whether retaining partial knowledge of a shared first-node computation can prioritize or constrain search on semantically novel tasks, under fixed storage and full metering. Compare informed ordering with random or stale hints and unbiased factored search; require equal correctness, evaluate novel-only economics, separate hint-management cost and cold misses. Do not use observer signatures for inference. Include unrelated and changing group schedules, and report negative transfer. Consider exact finite-difference identification separately, no free solver. No native VM/CI verification in this turn, no B3/B4 promotion.

Reproduce: node cl1b/analysis/cl1b_c37_r2_persistent_recipe_reuse.mjs
