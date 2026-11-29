# C37-R0 — task-specific arithmetic DAG discovery

Parent 1594db9ee9a026afde38e0622c974539169e431d; executable 87149db9a1525b09bfb1ce2dfa7b016b20ac1479. New research branch following C36-R9 strong register-branch negative result. 96 paired scenarios, four arms, 384 abstract worlds, 37376 offered requests per arm. Eight seeds, horizons4/32/256, emission tariff1/8, initial credit8000/100000, four announced epochs per world. Target independently sampled from authored grammar of 567 two-node DAG descriptors: three inputs, two arithmetic operations drawn from Add/Sub/Mul, operand wiring of second node must reference first node. Semantic duplicates allowed. Target unknown to learner; access only via paid examples and observer-side validation. Enumerate candidates sequentially, retain one descriptor, charge enumeration, reads, candidate execution and comparisons. Eight distinct signed examples per epoch (train and verify arrays both used for candidate selection, not heldout). Three additional fixed input points used for paid post-selection checks on each arm's actual execution engine. If check fails abstain; external scorer compares heldout production outputs. No free target access by learner. All arms use same search ordering. Horizon and tariff not used for construction decision.

Arms: interp decodes three fields per node; packed assumes optimistic one descriptor read and indirect selection per node; construct emits two previously uninstantiated task-specific executable nodes with explicit operand wiring, field writes and activation charged; construct_off emits and retains same graph but executes packed descriptors instead. All production engines pay input/dispatch/ALU/publication/feedback; finite credit ledger, correct publication adds20. This reward is an external modeled source, NOT the conserved native two-actor exchange. Retire charges sample/recipe/graph storage release; model uses reusable slots, not native executable-node deletion. Peak83 (base40, five logical registers, 32 sample cells, six descriptor fields), cap88. Graph nodes priced four units each. MUL and five registers do not map directly to CL-0 CIL. Abstract enumeration and decode charges are not measured native CIL costs. Model asserts credit conservation with explicit external reward, capacity, and matched search/verification outcomes for common completed epochs.

| arm | correct | wrong | complete worlds | learned epochs | paid | net credit | peak |
|---|---:|---:|---:|---:|---:|---:|---:|
|interp|28120|0|56|268|1599192|-1036792|83|
|packed|28632|0|58|270|1502064|-929424|83|
|construct|28632|0|58|270|1453832|-881192|83|
|construct_off|28376|0|57|270|1506366|-938846|83|

Zero failed post-install checks among completed epochs and zero observed incorrect production; finite examples do not prove semantic equivalence. Exhaustion counts40/38/38/39; only8/12/12/12 worlds respectively both complete and end with credit>=initial. No general self-maintenance. Lower aggregate costs can reflect reduced output; use all-arm complete paired subset for causal-economic comparison.

## All-arm complete subset: 56 matched scenarios, 25088 correct outputs per arm

| horizon | scenarios | packed | construct | construct_off |
|---|---:|---:|---:|---:|
|4|16|305064|306216|307112|
|32|18|294470|291734|296774|
|256|22|516014|473246|518830|
|total|56|1115548|1071196|1122716|

Construct saves44352 (~3.98%) vs packed, wins40/56, loses16 (short horizon). Compared with paid-construction suppression saves51520 at equal coverage. Each arm searched35264 candidates, learned224 epochs. Net credit on matched subset still negative for every arm: construct -569436, packed -613788, interp -716828, off -620956. Long-horizon aggregate construct net -22686; not proof of indefinite sustainability. At low initial credit, packed and construct each complete10/48; high credit both48/48. Construction does not solve the costly induction bottleneck. For high-credit subset (all arms complete), construct paid975306 vs packed1007690, same18688 correct. Setup totals for completed epochs across all worlds: interp888434, packed902926, construct907786, off900521; these totals omit incomplete epochs and are not matched cost estimates.

## Limits and next

This is bounded enumerative program induction and host-executed specialization, NOT spontaneously invented grammar, general algorithm discovery or guest CIL. The packed baseline charges one descriptor read per node; a register-resident/fused descriptor dispatch sensitivity could erase execution advantage, and its native feasibility must be checked. Horizon changes RNG consumption and therefore later target/sample draws; within each scenario arms matched, but cross-horizon cohorts not identical task sequences. R1 should decouple task/sample and request RNG streams; compare exhaustive search to incremental information-driven candidate elimination or symbolic identification, including actual search storage and observation cost. Use matched heldout equivalence evaluation and strong low-overhead interpreter sensitivity; assess learning cost and resource viability separately from specialization. Native graph objects can be dropped but live executable code deletion remains unresolved per C36-R5 source audit. No new Rust execution or CI confirmation; C36-R6–R8 native evidence outstanding. B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r0_task_dag_discovery.mjs
