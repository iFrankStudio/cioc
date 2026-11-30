# C37-R4 — bounded knowledge priorities and negative relevance-score result

Parent 81ecfa3f8fac6ac7574203fd370ecbaf3995aa50; initial executable 1f640cb74b97c5116d01e0df4aa4814f43a448de; corrected executable 9c5c81a4eb9de10b96835350d6864bfa38808f57. 160 paired scenarios, 6 arms, 960 abstract worlds per run (two runs = 1920), 184320 offered requests per arm per run. Final results below use corrected run, which additionally charges transient attempted-hint record allocation/write/read/release and counts occupancy. Eight new seeds, five regimes, 16 distinct semantic tasks per world, horizons16/128, initial8000/100000. R3 grammar, paid factored search, exact examples, checks and external reward20 unchanged. Related/interleaved/shuffled reuse the same target set in different order, not identical target/sample pairings across regimes. Late_novel starts with eight related targets and switches to eight randomly drawn distinct remaining functions; those later functions are not guaranteed structurally unrelated. No repeated semantic function in any world. Observer-only equivalence audit, no target identity supplied to policies.

Two MRU remembers up to two successful first-node group indices, moves the most recently verified group first and evicts the least recent when full. Two_score also keeps a bounded score per entry (-2..3), increments verified winner, decrements actually attempted failed priority group, skips negative scores as priority hints and orders eligible entries by score (MRU tie). Both fall back to exhaustive group traversal, so skipped groups remain discoverable. Score is not a measured marginal resource return; it treats a failed priority probe as negative evidence even when that group becomes useful next task. Two_off retains two-entry memory and reads/selects priorities but ignores them in search (policy control, not matched physical suppression; attempt records need not be allocated when unused). Reset/recent/stale comparators. Each record two cells including unused score in MRU/off, selected and attempted indices cost one cell each. Capacity112 for all; actual peak101/104/109/107 as below. Group traversal, skip checks, memory management, score operations and release charged under explicit abstract tariffs. Host arrays, primitive arithmetic, group lookup and some control temporaries remain modeled assumptions; no native CIL cost claim.

| arm | complete /160 | correct | wrong | paid | nonnegative complete | peak |
|---|---:|---:|---:|---:|---:|---:|
|reset|94|141088|0|5408029|0|101|
|recent|98|151424|0|5096005|18|104|
|stale|95|148336|0|5331908|2|104|
|two_mru|102|157456|0|4776084|38|109|
|two_score|99|152416|0|4980151|26|109|
|two_off|91|140560|0|5423981|0|107|

No semantic errors observed. Complete means all outputs correct and final release paid. Nonnegative means complete and final credit >= initial. Aggregate paid includes unequal coverage; do not interpret low paid alone as efficiency.

## Equal-work high-credit cohort: 80 scenarios, 92160 correct each

| arm | paid | setup | attempts | nonnegative | net credit |
|---|---:|---:|---:|---:|---:|
|reset|3848596|2734996|125548|0|-2005396|
|recent|3421134|2307454|102278|9|-1577934|
|stale|3656264|2542584|114522|1|-1813064|
|two_mru|3055586|1941666|82034|19|-1212386|
|two_score|3312292|2198372|94672|13|-1469092|
|two_off|3868880|2754960|125548|0|-2025680|

MRU saves793010 total (~20.61%) vs reset and813294 vs two_off. Candidate attempts decrease43514 (~34.66%); setup falls793330 (~29.01%). MRU cheaper than reset in68/80; recent54/80; score58/80. Score beats MRU only26/80 and costs256706 more in aggregate. At low initial credit complete14/18/15/22/19/11 respectively; nonnegative0/9/1/19/13/0. No aggregate positive net even high-credit MRU. Finite individual pass not proof of sustainability.

| regime (16 high-credit pairs each) | reset | recent | two_mru | two_score |
|---|---:|---:|---:|---:|
|related|685290|429936|433282|441690|
|interleaved|684200|685420|479022|641912|
|shuffled|684780|598680|457988|513644|
|novel|994774|1011444|998400|1018016|
|late_novel|799552|695654|686894|697030|

Two MRU greatly improves interleaving and shuffled tasks; recent cheaper in related blocks, reset cheaper in unrelated novel. Score reduces failed priority group attempts (834 vs MRU1126), but also loses successful prioritizations (566 vs728 epochs whose selected set contains winner). These selected-set counts are diagnostic; off counts are coincidence, not real hit. In late_novel setup first8/last8 reset193972/382860; recent114744/358174; MRU116588/347522; score117398/356848; off195792/385092. Later phase savings cannot establish unrelated-task transfer because random tasks may share groups and equivalent decompositions. 

Decision: retain two MRU as simplest current reference, do not equate scoring with successful autonomous knowledge management. C37-R5 should test whether a genuinely useful relevance signal (e.g. low-cost input/output-derived symbolic fingerprint or evidence of compatible first-node structure) can outperform ungated MRU, with cost-matched controls and no free target labels; also consider exact finite differences as strong alternative to grammar enumeration. Avoid further ad hoc hit-score tuning unless justified by causal mechanism. No native execution or CI validation obtained this round. Model uses predetermined grammar and host control logic, not autonomous invention of new computational primitives. B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r4_bounded_knowledge_priority.mjs
