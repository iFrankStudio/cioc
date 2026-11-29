# C37-R3 — prior substructure as a paid search hint on novel tasks

Parent 275f9fc8f997e3d392201383659a7a1d82426e85; executable wrapper 9e7ccfd4505df647ae60ce9aa9ce9ba25d5efb65. 128 paired scenarios, five arms, 640 non-native model worlds, 147456 offered requests per arm. Eight new seeds, four regimes, horizons16/128, initial8000/100000, sixteen announced epochs. Each scenario contains sixteen different polynomial functions (observer-only exact grid signatures assert no repeated function). Related is two blocks of eight targets sharing a first-node descriptor within each block; interleaved and shuffled reorder the same targets, unrelated novel samples distinct functions without shared-group constraint. Different ordering associates different training/production samples with targets; not strictly matched per-target cross-regime observations. Same seeds and streams within each scenario/arm, and across horizons.

All arms use the same R2 factored search, eight paid examples, three postselection checks, packed engine, external reward20. Canonical grammar315 descriptors in21 groups of15, indexed by first-node descriptor. Recent stores only the group index of last verified learned recipe (one modeled cell) and tries that group first before complete fallback, skipping duplicate group. Stale retains the first verified index, random replaces with a separately seeded random group, recent_off retains and reads last index but never uses it to reorder; reset uses fixed order. Group traversal, encoding, hint read/write, policy, release, random selection charged. All arms pay group encoding (including reset), group traversal and same enumeration7+group1. Host grouped arrays and index lookup assume a predefined factorizable grammar; they are not learned knowledge or metered native CIL primitives. Hint carries no target identity; observer signatures unavailable for inference. Cap112, actual peak101/102. No extra memory of entire past algorithms. The learned representation may differ from target descriptor, so hint win means selected group contains the first consistent recipe under the actual search order, not unique underlying structure.

| arm | complete /128 | correct | wrong | paid | nonnegative complete | peak |
|---|---:|---:|---:|---:|---:|---:|
|reset|70|103760|0|4684913|0|101|
|recent|77|112256|0|4240383|14|102|
|stale|75|111328|0|4539548|2|102|
|random|69|104080|0|4653310|0|102|
|recent_off|70|103760|0|4688280|0|102|

No semantic errors observed in learned recipes. Exact polynomial grid audit is observer-only, not a guest guarantee. All-arm complete subset69 scenarios,83968 correct per arm: reset3819934, recent3266181, stale3541213, random3779180, recent_off3823246 paid. This subset includes five low-credit scenarios and is selected on survival. Balanced high-credit cohort below avoids that selection.

## High-credit matched cohort: 64 scenarios, 73728 correct per arm

| arm | paid | setup | attempts | hint wins/uses | nonnegative complete |
|---|---:|---:|---:|---:|---:|
|reset|3594158|2703278|126946|0/0|0|
|recent|3064410|2173466|98896|338/960|7|
|stale|3324000|2433056|112560|286/960|1|
|random|3553964|2663020|124490|146/960|0|
|recent_off|3597230|2706286|126946|166/960|0|

Recent saves529748 total (~14.74%),529812 setup (~19.60%), and 28050 candidate attempts (~22.10%) vs reset at identical production. Versus recent_off saves532820. Off hint-win count is counterfactual coincidence with default selected group, not a used hint. All high-credit arms have negative aggregate net (recent -1589850); seven recent worlds are individually nonnegative.

| regime (16 high-credit pairs each) | reset paid | recent paid | stale paid | random paid | recent wins |
|---|---:|---:|---:|---:|---:|
|related blocks|843796|433132|715478|819532|16|
|interleaved|838432|850464|713770|840554|4|
|shuffled|840110|718290|814780|836850|14|
|unrelated novel|1071820|1062524|1079972|1057028|6|

Related blocks recent saves410664 (~48.67%) total and410680 (~66.12%) setup; all16 wins; seven nonnegative. Interleaved recent costs12032 extra (~1.44%); stale first hint is cheaper than recent, illustrating failure of recency. Unrelated recent aggregate savings small (~0.87%) and random is cheaper; only6/16 recent wins, no robust evidence there. Shuffled intermediate result. Low credit complete reset6, recent13, stale11, random5, off6; recent seven nonnegative; partial output counts and paid totals not equal workload.

Conclusion: finite evidence for search-order transfer to semantically novel tasks when task families have temporal structure, not construction of new primitives, open-ended evolution or proof that knowledge grows indefinitely. One index summarizes previous successful substructure; no reuse of computed values across inputs. Fixed grammar, known decomposition, announced task epochs, exact noiseless examples and external reward. No native VM/CI verified. JS transformed executable run and rerun from committed wrapper/source; no claim of native execution. B3/B4 NOT_MET.

Next: compare a two-hint bounded history and adaptive relevance/forgetting against single recent, stale, fixed and random controls under interleaving, abrupt changes, and unrelated tasks. Charge priority selection, maintenance and failed attempts; include capacity sensitivity, adversarial/noisy examples separately, and novel-only economics. Consider symbolic finite-difference recovery as a separate strong alternative to search. Avoid treating predesigned search ordering as autonomous invention.

Reproduce: node cl1b/analysis/cl1b_c37_r3_substructure_transfer.mjs
