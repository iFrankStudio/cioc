# C37-R5 — observation-constrained search and knowledge transfer

Parent d018a56aca29628cef81d64de45892c433065fcd. Initial executable d2de017bd9ff7383be689f1123028c950b5c26a0; corrected executable 2d051e53cbdd7c76859a2d72bcc3b36b7545d457. Initial 1440 worlds; audit found screen inadvertently inherited single-hint memory from R4, so corrected the no-memory control and added inverse_only and expensive division arms, reran 1920 worlds. Final results below are from corrected run only. Total 3360 simulated worlds executed. Final 240 paired scenarios x8 arms, 276480 offered requests per arm, 6 new seeds, five R4 regimes, horizon16/128, initial8000/100000, random or fixed first probe (2,7,23). Sixteen semantically distinct functions per world, no repeated task. All arms within a world share identical eight paid samples and three postselection checks, same reward20, grammar and production engine. Fixed probe replaces one random sample, not an extra free observation; random and fixed arms use same seed and task sequences but their sample/production streams need not coincide exactly due to uniqueness rejection. No hidden target identity exposed. Observer polynomial grid audit does not inform inference.

Screening uses the first paid sample, keeps four witness fields, computes the first-node intermediate once per group, checks the second-node expression on that witness before allocating a full recipe; only surviving candidates evaluated on remaining samples. Inverse group constraint: for y != 0 and each input x, a first intermediate h must equal y-x, y+x, x-y, exact y/x (x!=0), y/2 (integer), or satisfy h*h=y. Those are necessary because the second node must use h as at least one operand and permitted operators are add/sub/mul. For y=0 do not prune groups by inverse test (h-h is always zero). A group that fails is skipped; all surviving candidates still checked forward and validated. Inverse list may contain duplicates, counted in capacity. Model charges witness read/write/release, enumeration, arithmetic, dispatch, comparisons, inverse storage/read, divmod4 or32 and skip charges. Group-pruned descriptors still traversed with paid skip1; host generator and array/control temporaries remain abstract. Tariffs are not measured CIL costs. Cap136 uniform for all arms; actual peaks reported. Two hints use R4 MRU. Screen and inverse_only have no history; two_screen_off retains/reads MRU bank but does not prioritize it, and still performs forward screening. No free symbolic solver, but inverse rules and known grammar are authored. No direct native divmod/multiply support claimed.

| arm | complete /240 | correct | wrong | paid | nonnegative complete | peak |
|---|---:|---:|---:|---:|---:|---:|
|reset|120|155616|0|10261222|0|101|
|two_mru|146|219360|0|7600464|20|109|
|screen|120|176864|0|7912767|0|103|
|two_screen|161|247824|0|6748934|68|111|
|two_screen_off|120|176864|0|7941992|0|109|
|inverse_only|148|244416|0|7412513|0|116|
|two_inverse|181|267824|0|6316015|86|124|
|two_inverse_expensive|170|264192|0|6536385|76|124|

No wrong observed outputs or semantic mismatches in learned recipes; finite experiments in bounded exact grammar. Complete includes final release; nonnegative = complete and end>=initial. Paid aggregate reflects unequal work.

## Matched high-credit cohort: 120 scenarios, 138240 correct per arm

| arm | paid | setup | fully tested candidates | nonnegative | net |
|---|---:|---:|---:|---:|---:|
|reset|8953936|7283536|358016|0|-6189136|
|two_mru|5217186|3546306|156892|10|-2452386|
|screen|6180332|4509932|7142|0|-3415532|
|two_screen|4022066|2351186|4284|34|-1257266|
|two_screen_off|6209572|4538692|7142|0|-3444772|
|inverse_only|4434260|2763860|7142|0|-1669460|
|two_inverse|3373282|1702402|4284|43|-608482|
|two_inverse_expensive|3571522|1900642|4284|38|-806722|

Two_inverse saves 1843904 (~35.34%) total versus MRU, 648784 (~16.13%) versus two_screen, 1060978 (~23.93%) versus inverse_only. All 120 matched worlds cheaper than MRU; 118/120 cheaper than two_screen; 104/120 cheaper than inverse_only. Two_inverse and two_screen choose identical winning group sequence across all high-credit worlds. Both test 4284 fully materialized recipes; inverse only forwards 34792 candidates to cheap first-witness check versus156892 in two_screen; excludes 8140 visited groups. Do not equate fewer fully tested candidates with eliminating computation; all screening costs included at stated tariffs. Expensive inverse beats MRU in all120 with same coverage; divmod tariff increase is only sensitivity, not proof of native feasibility.

| regime (24 high-credit pairs each) | MRU | inverse_only | two_screen | two_inverse | expensive |
|---|---:|---:|---:|---:|---:|
|related|713142|862938|609290|569634|608554|
|interleaved|791164|883976|656112|600486|639686|
|shuffled|806084|887114|664504|604646|643846|
|novel|1756446|900798|1222234|883078|924742|
|late_novel|1150350|899434|869926|715438|754694|

For unrelated novel, inverse-only almost matches two_inverse, and expensive inverse with memory costs more than cheap inverse-only; neither achieves a nonnegative complete world. Thus mathematical constraints drive much of the improvement independently of history. Random/fixed probe two_inverse paid1709944/1663338, nonnegative21/22 out of60 each. Low-credit complete: reset0, MRU26, screen0, two_screen41, off0, inverse_only28, two_inverse61, expensive50; nonnegative0/10/0/34/0/0/43/38. All high-credit aggregate nets still negative. No system-wide resource conservation (external reward model), no proof of indefinite survival or open-ended evolution.

Decision: retain inverse+MRU as strong search reference. Next prioritize a separately metered direct polynomial-identification alternative (finite differences/sparse support, or exact low-degree interpolation) against search, with outside-grammar targets and explicit detection/rejection or grammar extension; no free polynomial solver. Also test low/no reward and higher observation costs, capacity constraints, and nonzero/zero diagnostic collision sensitivity; native R6–R8 evidence still outstanding, no new native execution or CI claim. B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r5_observation_constrained_search.mjs
