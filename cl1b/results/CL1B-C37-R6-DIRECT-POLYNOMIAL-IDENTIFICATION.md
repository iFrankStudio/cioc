# C37-R6 — direct polynomial identification beyond the two-node grammar

Parent e5bc102ccb8cf229a4f288c95bd1de188f2f26de. Initial executable e75f3ff7dfa944c0b58022174c7026bf2b386fe0 (600 worlds); compact traversal f77123f110eecd009a0d3ccebc7df34a8a054c5e (840 worlds); final hybrid executable 3444ae036c2c6d363d3feb95fc27d12dcd2fe9f0 (960 worlds). Total 2400 abstract world executions, final 120 paired scenarios x8 arms, 138240 offered requests per arm. Six new seeds, horizon16/128, private initial8000/100000, sixteen announced epochs, exact observation price6 and correct-output reward20. Five regimes: R5 related/novel in grammar, extended three-term integer polynomials with total degree<=4 and nonzero constant not expressible by old grammar, mixed alternating old/extended, unsupported alternating old and one of two deliberately chosen degree5/piecewise functions. Unsupported repeats functions and is not a novel-only cohort. Exact grid signatures establish difference from old grammar for bounded polynomials only, not a general semantic oracle for arbitrary functions. Targets, signatures and regime labels are not supplied to learner; host chooses targets and samples.

R5 two_inverse baseline now rejects when search fails or checks fail, instead of aborting the host experiment. Direct observes f at 35 simplex lattice points of total degree<=4, computes mixed finite differences via charged in-place subtractions, divides by factorial products with exact integer remainder test, converts falling factorial basis via priced small Stirling coefficient table to monomial coefficients, compacts nonzero coefficients and evaluates by explicit repeated multiplication. Known degree bound, basis, integer arithmetic, conversion rules and procedure are authored; no search over two-node recipes. Training/verification: direct pays for the 35 observations and validates on the eight random search training points plus three fixed checks (stops at first failure), not equal observation count with search. Direct_expensive charges divmod32 rather than4; direct_gate additionally pays for exact target output and comparison before each publication (a strong but potentially trivial oracle, not independent useful computation). Compact traversal enumerates updated lattice sites instead of scanning entire simplex for each loop; five abstract loop charges per updated site. Hybrid starts with R5 grammar search, falls back to compact direct on no candidate/failed validation, uses remaining credit and merges exact paid ledger; retains only prior grammar hints, releases temporary search state, counts direct peak plus live bank. Does not cache extended functions. Hybrid charges both search and direct acquisition. Same cap136, measured model peak117 for direct and124 for hybrid/search. No special native instructions, actual guest CIL, native resource conservation or Rust verification. Host index maps, loops and some temporaries remain abstract; direct coefficients have integer constraints; finite postselection tests cannot guarantee correctness outside the degree bound. The gate's exact comparison ensures publication correctness only under the assumed reliable contemporaneous oracle.

## Final 120 scenarios per arm

Complete = reaches horizon and pays final release, including abstentions; fullCorrect = completes with every offered output correct; nonnegative requires fullCorrect and final>=initial. These distinctions are essential for extended/unsupported regimes.

| arm | complete | fullCorrect | correct outputs | wrong | nonnegative | paid | peak |
|---|---:|---:|---:|---:|---:|---:|---:|
|two_inverse|76|40|72944|0|12|2874205|124|
|two_inverse_expensive|69|33|70960|0|12|2960003|124|
|direct|54|42|65779|0|0|6384012|117|
|direct_expensive|54|42|65295|0|0|6444512|117|
|direct_gate|48|36|63443|0|0|6657160|117|
|direct_compact|60|48|69769|0|0|4992420|117|
|compact_gate|60|48|68257|0|0|5397672|117|
|two_inverse_hybrid|70|58|91900|0|12|4601942|124|

No observed wrong outputs or observer semantic mismatches in any arm; for direct audit only fixed grid equality (sufficient within degree<=4) plus observed production, not arbitrary-function proof. In low credit all direct-only arms fail to reach full horizon; hybrid completes16 vs search16, but fullCorrect higher across total cohort. Paid totals include different work. Hybrid records408 completed fallback epochs across all scenarios, including rejected unsupported tasks. All aggregate nets negative (search -1415325, compact -3597040, hybrid -2763942). 

## High-credit cohort (12 scenarios per regime, 13824 offers per regime)

| regime | search paid / correct | compact paid / correct | hybrid paid / correct |
|---|---|---|---|
|related|273522 / 13824|822356 / 13824|273522 / 13824|
|novel|429656 / 13824|840890 / 13824|429656 / 13824|
|extended|342092 / 0|1081524 / 13824|1327931 / 12755|
|mixed|391146 / 6912|957734 / 13824|918658 / 13824|
|unsupported|440912 / 6912|658850 / 6912|669540 / 6912|

Compact completes all 60 high-credit worlds (48 fullCorrect, remaining12 unsupported abstentions); search completes60 but only24 fullCorrect, hybrid54/42. For extended, compact completes12/12 vs hybrid6/12; not an equal-work paid comparison. For mixed, hybrid saves39076 (~4.08%) vs compact at equal output, retains original search costs on related/novel. For unsupported both search and compact reject all96 unsupported epochs in high-credit cohort; no proof of general out-of-distribution rejection (only two authored counterexample types). Compact traversal high-credit paid4361354 vs direct5813720, but unequal output and coverage; matched related and novel groups compact saves302400 each at equal outputs. Compact_gate has same high-credit correct62208 and costs435456 more, precisely 7 per correct output for exact query+comparison. No observed safety benefit in this cohort. High-credit compact aggregate net -3117194; hybrid -2396527, only six related worlds nonnegative. Direct widening of representation is economically costly despite improved competence.

Decision: this is predesigned polynomial identification, not a guest discovering new mathematical rules or extending its own grammar autonomously. Next test paid hierarchical identification/early degree or support detection, sparse recovery and representation selection from observations rather than host target labels; compare cheap grammar search, compact direct and hybrid, with out-of-class adversarial alias cases, rejection/coverage/resource metrics. No free solver or future knowledge. Native R6–R8 evidence remains outstanding, B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r6_direct_polynomial_identification.mjs
