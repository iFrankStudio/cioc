# C37-R8 — paid local knowledge repair and publication trust

Parent 07714d50c0aa80ecf9f48032c99d3983ed36407c. Initial executable 39f88899e4ff82bd55ef07943305ecc327c57822 (2304 worlds); final c947f5097e889352ab9cb71560cc6acc482c6c53 adds intermediate observation tariff (3456 worlds). Total 5760 abstract world executions; final 432 paired scenarios x8 arms, 110592 offered requests per arm. Six seeds x6 regimes x initial80/500 x query tariff6/12/24 x cache capacity2/4. 256 offers per scenario, 16 possible input keys, identical sequences across arms/prices/budgets/capacities for each seed and regime. Preinstalled base f(x,y)=2x-y+xy, no induction cost included. Clean, persistent three-key residual +5, transient three-key residual during offers64..127, switch disjoint three-key sets and residual +5 to -7 at128, global all keys +5 then -7 during64..191, rare one-off residual every31 offers. Regime, key set, residual and future not supplied to policy. Key-repeat scenarios intentionally favorable to local reuse.

Every arm pays policy and publication+one-bit correctness feedback BEFORE external publication; correct rewards20; no wrong penalty except lost reward. Feedback only reveals correctness. Repair queries exact contemporaneous output separately, after wrong publication or on prepublication gate mismatch. Repair retains signed residual relative to original base in FIFO entry of three modeled units, adds to future predictions for same key; zero residual removes entry. Lookup, read/write, update and release paid. Repair_off maintains and reads cache but suppresses residual contribution (not a native physical ablation); subsequent learning trajectories may differ. Periodic gates every eighth offer. Risk gates every eighth or for next8 offers after a mismatch, including after a previously published error; no independently derived invariant or actual quarantine. Gate_reject queries exact expected output every offer and rejects mismatch; gate_repair adds local update after rejection. Oracle_direct queries and publishes the exact answer without computing candidate, essential economic control because exact gate exposes full answer. Model checks ledger, bounded memory, accounting and gate no-wrong property; action counters recorded before subsequent repair so a liquidity failure after publication does not erase published outcomes. Query priced6/12/24; base input+ALU cost6, publication+feedback3, policy1. Fixed base40, cache peak52, risk53. Costs and external reward are abstract; no actual guest CIL, no original induction cost, no conserved exchange. Trust assumes reliable contemporaneous answer and feedback. All results from corrected final matrix.

| arm | complete /432 | correct | wrong | abstained | net | strict full correct nonnegative |
|---|---:|---:|---:|---:|---:|---:|
|unguarded|360|88608|14856|0|737520|72|
|feedback_repair|344|90234|4701|0|447483|72|
|repair_off|234|70419|6003|0|233048|72|
|periodic_repair|301|83302|3503|544|209955|72|
|risk_repair|124|49596|658|1519|2809|72|
|gate_reject|100|37396|0|3832|-45162|24|
|gate_repair|52|28490|0|1342|-93356|24|
|oracle_direct|288|78552|0|0|477360|288|

Complete = all offers processed (including rejects) and final release paid. Strict = complete with 256 correct and final>=initial. Safe95 = complete, no wrong, >=244 correct and final>=initial: 72/72/72/72/72/56/33/288. Aggregate correct/wrong and costs reflect different exposure; lower wrong total alone not evidence of better safety. Positive aggregate individual net does not imply sustained safe production.

## Equal-work causal and negative-transfer examples
High initial500, price6, 12 scenarios per regime (6 seeds x2 capacity), 3072 offered per regime. Unguarded and feedback_repair both finish all offers in regimes below:

| regime | unguarded correct/wrong | feedback repair correct/wrong | periodic repair correct/wrong/skip |
|---|---|---|---|
|clean|3072/0|3072/0|3072/0/0|
|persistent|2544/528|2966/106|2966/94/12|
|transient|2926/146|2998/74|2998/59/15|
|switch|2482/590|2911/161|2911/144/17|
|rare|2976/96|2886/186|2886/166/20|

Persistent repair reduces wrong by422 (~79.92%), but net falls from20160 to9180: improved correctness is not necessarily profitable when there is no explicit wrong penalty. Rare increases wrong by90 (~93.75%) as one-off anomaly stored and reused on subsequent normal input. Transient/switch also leave stale residuals until feedback detects them; capacity2 vs4 in whole cheap high cohort improves feedback repair wrong554 ->394, but net39379 ->38234 (both30/30 complete excluding global worlds). Different caps represent different worlds with otherwise same sequences. Repair_off persistent high cheap finishes8/12 vs repair12/12; its raw wrong count not equal exposure. In global drift all 12 high-credit cheap worlds fail to finish for every model-based strategy, including exact gate_repair (except oracle_direct). Global keywise correction cannot generalize, limited slots thrash, and false rejection/lookup costs consume liquidity. Risk guard reduces errors by checking more, but completes only124/432; not a safe solution at useful coverage.

## Price dependence and oracle baseline

| query price | oracle_direct complete /144 | net | gate_reject complete | gate_repair complete |
|---|---:|---:|---:|---:|
|6|144|368640|100|52|
|12|144|147456|0|0|
|24|0|-38736|0|0|

Oracle direct costs query+4 per offer, so at price6 equals unguarded cost10, at12 costs16 and earns4, at24 costs28 and loses8 even without errors. Exact model gate costs additional base and compare; at price12 even clean model gate is unprofitable. This invalidates treating full exact answer query as a generally useful independent verification mechanism. In persistent high-credit price12 feedback repair still 2966 correct/106 wrong, complete12/12 net8544; oracle direct3072/0 complete12/12 net12288. For rare, unguarded correct2976 wrong96 net28800 vs feedback repair2886 wrong186 net17586; oracle direct net12288, zero wrong. Choice depends on error tolerance and observation pricing. No independent cheap verifier implemented. No model-based arm reaches strict nonnegative full correctness on nonclean regimes; safe95 gate rejection sometimes meets reduced coverage, never full safe production outside clean.

Next: test provisional repair admission (same key verified on a later occurrence before activation), generalizable residual hypotheses (global vs local changes) with paid probes on distinct keys, and invalidation with finite liquidity. Keep one-off anomalies and reversals as adversarial controls; evaluate equal exposure, prevent misattributing oracle output as autonomous repair. Introduce explicit wrong-output penalties only as a separately reported sensitivity; currently wrong costs foregone reward. Distinguish paid observation, feedback and independent invariant. Native R6–R8 still unverified; no Rust run or CI result in this turn. B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r8_trust_local_repair.mjs
