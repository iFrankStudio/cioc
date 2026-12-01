# C37-R9 — provisional local repair and diagnostic global repair

Parent 515a70803912b2f6dad3db60f5eb2d994fc8dde0; executable 4a56ef44576ab9cfe152582ff0b5aee5b2d0f77e. 1152 paired scenarios x7 arms, 8064 abstract worlds, 294912 offered requests per arm, 256 per world. Six new seeds, eight regimes, initial80/500, query tariffs6/12/24, local capacity2/4, wrong-output penalty0/8. Same base and R8 environment; added regional drift (x>=0, +5 during offers64..191) and global_local (global offset +5 then -7, plus3 on three keys during same interval). All arms share schedules; only the external environment has access to future offers, target residuals or regime labels. Preinstalled base, no induction cost. Exact arbitrary-key contemporaneous oracle, paid one-bit feedback, external reward20; wrong penalty capped at available credit, accounted as expenditure. All publication actions paid before occurrence and counted even if later repair exhausts credit.

Confirm_local stores provisional residual, queries on later matching input; if base prediction still fails and residual matches, activates it (abstains on this confirming offer); if observation matches existing prediction, discards it. Mismatch replaces provisional residual; active errors trigger a new provisional record. No assumption that a second match guarantees future validity. Global_probe checks two other keys (offsets5,10 modulo16) after paid exact observation on a wrong offer. If residual agrees across all three, changes global constant and clears local cache; otherwise repairs locally. Global_probe_off pays same operations and clears cache but suppresses global value effect, not identical subsequent trajectory. Confirm_general combines both mechanisms. No prepublication general gate; wrong output may already have occurred. Exact diagnostic access is additional environment capability vs R8; charged query, base evaluation and comparisons, no production reward for probes. Three-point agreement is heuristic, not proof of global validity; could falsely generalize. Local lookup, reads, writes, release and eviction charged; new model records four units vs R8 immediate local three; no equal footprint claim. Peak57 vs52, base40. Diagnostic state and arithmetic/control costs remain abstract assumptions, no native CIL execution. Oracle_direct is strong external answer purchase control. Final matrix only, not preregistered.

| arm | complete /1152 | correct | wrong | abstained | net | strict |
|---|---:|---:|---:|---:|---:|---:|
|unguarded|852|213120|46272|0|1507638|144|
|feedback_repair|707|209198|15904|0|811598|144|
|confirm_local|626|189403|11955|3819|703222|144|
|global_probe|770|222694|8417|0|654448|144|
|global_probe_off|547|176999|9190|0|335736|144|
|confirm_general|643|199307|6043|2109|581823|144|
|oracle_direct|768|209472|0|0|1272960|768|

Complete includes final release and abstentions. Strict = complete, all256 correct, final credit>=initial. All model-based strict worlds are clean; no proof of safe autonomous sustainability. Aggregate counts unequal exposure; lower error total may reflect earlier exhaustion.

## Diagnostic cohort: initial500, tariff6, penalty0, 12 worlds per regime

| regime | immediate local correct/wrong/complete | provisional local correct/wrong/skip/complete | global probe correct/wrong/complete |
|---|---|---|---|
|clean|3072/0/12|3072/0/0/12|3072/0/12|
|persistent|2956/116/12|2863/116/93/12|2851/107/11|
|transient|2998/74/12|2965/71/36/12|2998/74/12|
|switch|2906/166/12|2804/163/105/12|2766/155/10|
|global|867/420/0|776/326/64/0|3036/36/12|
|rare|2890/182/12|2974/96/2/12|2890/182/12|
|regional|2012/493/5|1230/326/116/0|1101/194/0|
|global_local|867/420/0|776/326/64/0|2909/163/12|

Rare: unguarded2976 correct/96 wrong; provisional local restores wrong to96 with2 abstentions, vs immediate182 wrong; 86 extra wrong publications avoided (~47.25% of immediate errors). Net unguarded28800, immediate19042, provisional20582. Provisional still activates two coincident repeated anomalies; not immunity. Persistent confirmation costs93 correct production opportunities (abstentions) at same116 wrong, net5443 vs9112. Delayed confirmation trades coverage and query cost for resistance to poisoning.

Global: global_probe completes12/12, 3036 correct and36 wrong of3072, net+19248 (36 global edits across12 worlds = 3 change events each). Immediate local and provisional local complete0/12. Suppressed global effect completes0/12, 768 correct/204 wrong, net-5976; unequal exposure, not fair raw wrong comparison. Global_local global_probe completes12/12, net+5619, 2909 correct/163 wrong, vs immediate local0/12. No model-based strategy completes regional except unguarded12/12 and immediate local5/12; unguarded has808 wrong. A single global offset cannot express regional drift. Global_probe adds per-offer global read/add cost even on clean, net21480 vs immediate27648. More complex confirmation+general is not uniformly better.

Penalty0 vs8 separately run for all arms, not same realized exposure: global_probe completes394/576 vs376/576, immediate local361/576 vs346/576, confirm_general326/576 vs317/576, oracle_direct384/576 at both. Aggregate net with penalty0/8 global_probe340376/314072, immediate421538/390060. Penalties do not resolve correctness incentive or oracle tradeoff; all model-based strict counts still only clean. Oracle_direct exact answer purchase finishes every low/medium tariff world, none high; not independent self-maintenance evidence.

Next: R10 test compositional residual hypotheses (constant, input-axis region, local exceptions) with explicitly paid discriminating probes, heldout validation, suppression control and arbitrary patterned alias/false-generalization controls; compare against simple global and local, do not assume region label. Avoid growing hypothesis space without resource test; distinguish post-error recovery from prepublication safety. Investigate actual native implementation/verification before upgrading evidence. No Rust run or CI evidence this turn, B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r9_provisional_general_repair.mjs
