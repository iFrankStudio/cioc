# C37-R10 — structured residual repair, regional drift and diagnostic aliasing

Parent 16024113179265d16c1d16299a439b637e75deb0; executable 58192960bfe646b4d2b715766f99449573261248. 1296 paired scenarios x7 arms =9072 abstract worlds, 331776 offered requests per arm, 256 per world. Six new seeds x nine regimes x initial80/500 x query tariff6/12/24 x cache capacity2/4 x wrong penalty0/8. R9 preinstalled base, paid exact contemporaneous arbitrary-key diagnostic oracle, feedback, reward20, capped penalty and finite private ledger. Same input schedules across arms. Clean/persistent/global/regional/global_local/rare retained; quadrant uses four different piecewise constant residuals, changed at128 and reverted at192; regional_local combines x-half offset and two local exceptions; alias uses alternating parity offsets in each x-half during64..191, specifically to fool fixed anchor/validation points. Regime labels and future hidden. Not a representative frequency sample.

Structured fits the smallest of four authored representation types (global constant, x-half, y-half, four quadrants), using four anchor residual observations (keys0,2,8,10), plus triggering error residual. Checks candidate against triggering point and separate keys5,7,13,15 before installing, or all16 keys in structured_full. Reuses paid observations within each diagnostic. Local FIFO exceptions relative to active representation supplement it, but successful structural install clears old exceptions, so composition with exceptions is limited. Structured_trigger diagnoses only after errors on distinct keys within16 offers, otherwise updates local exception. Structured_off pays attempted replacement and clears exceptions but suppresses type/value change; subsequent execution/occupancy differs; not a native effect-only matched trajectory. Counters installs and falseInstalls refer to accepted/attempted proposals even in off. False proposal audit computes whether proposed structural component alone matches every key at current instant, observer-only and without local exceptions; it does not imply every future prediction will be wrong. Full validation eliminates false structural proposals on the finite stationary-within-offer exact oracle, not arbitrary future functions. All repairs happen AFTER an erroneous publication and cannot prevent the triggering error. Costs include queries, base evaluation, modeled dispatch, storage, comparison, reads/writes and release. Capacity96, modeled peak81. Host transient JS arrays (including compact conversion temporaries), control logic and tariff assumptions not complete native metering. No initial induction cost, no native CIL execution or conserved exchange, no preregistered native gate.

| arm | complete /1296 | correct | wrong | net | strict |
|---|---:|---:|---:|---:|---:|
|feedback_repair|432|178346|23088|374323|144|
|global_probe|604|203916|10661|420457|144|
|structured|424|161729|2924|43639|144|
|structured_off|144|102409|2870|-146519|144|
|structured_trigger|364|168670|5061|-22969|144|
|structured_full|148|111607|2504|-145222|144|
|oracle_direct|864|235656|0|1432080|864|

Complete = all256 offers processed and final release paid; strict = complete, all256 correct, final>=initial. All model-based strict worlds are clean. No abstentions in compared arms. Aggregate exposure differs; fewer wrong outputs not by itself safer. Structured accepted948 proposals, of which92 are false on full current key domain; trigger788/98; full168/0. Off accepted678/112 but effects suppressed. Full's lower total wrong is confounded by lower exposure, not a superior safety outcome. Peak feedback52/global57/structured69/trigger74/full81/off69/oracle40.

## Diagnostic cohort: initial500, query6, penalty0, 12 worlds per regime

| regime | local correct/wrong/complete | global correct/wrong/complete | structured correct/wrong/complete | structured net |
|---|---|---|---|---:|
|clean|3072/0/12|3072/0/12|3072/0/12|15312|
|persistent|2956/116/12|2956/116/12|202/42/0|-5971|
|global|853/420/0|3036/36/12|3036/36/12|5424|
|regional|2171/498/7|1160/194/0|3048/24/12|7166|
|global_local|853/420/0|2931/141/12|792/58/0|-5996|
|rare|2884/188/12|2884/188/12|1397/51/0|-5995|
|quadrant|1034/437/0|881/203/0|3036/36/12|258|
|regional_local|1528/486/0|1065/199/0|812/58/0|-5974|
|alias|1085/442/0|869/189/0|796/62/0|-5981|

Regional: structured correct3048/3072 (99.21875%), completes12/12, net7166, 24 accepted and zero false proposals. Off completes0/12, correct808/wrong40, net-5960. Quadrant: structured correct3036/3072 (98.828125%), complete12/12, net258 (aggregate, not individual strict); 36 accepted/zero false; off completes0/12. Trigger completes12 regional but only6 quadrant, no universal savings. Global structured and simple global equal correct3036/wrong36, net5424 vs19248, so generalization has a measurable extra cost. Structured fails all persistent, rare, global_local and regional_local worlds here; exact anchor fit rejects useful broad structures when exceptions contaminate samples, and frequent diagnostic attempts exhaust credit. Global probe remains better on global_local. Full validates all16 current keys, but completes only4/12 regional, 0/12 global and quadrant; full cohort total16/108 completed (12 clean). Alias structured accepts10 false proposals (all10 accepted there) and completes0/12; full accepts none, also completes0/12. Full is a correctness control, not economic winner. Oracle_direct completes all108 with zero wrong, net276480 (answer purchase cost10). 

Across query tariffs6/12/24 (432 worlds each), structured completes168/160/96; global219/207/178; local151/143/138; full52/48/48; oracle432/432/0. No model-based policy universally dominates. Exact oracle baseline dominates safe full completion at low/medium prices and is unsustainable at high price. Positive aggregate net for some policies does not establish safety or indefinite viability.

Decision: retain R9 simple global and local controls, and R10 structural repair as bounded capability evidence only. Next investigate robust sparse decomposition and selection: cheap local/constant/region discriminating probes, tolerate isolated inconsistent witnesses as provisional exceptions, validate withheld points and compare against actual priced per-input oracle; amortize diagnosis only if credible savings cover it. Include rotated/heldout region geometry, fixed-sample aliases, transient noise and larger unseen domains. Do not treat additional authored representation families as open-ended autonomous evolution. Native R6–R8 validation remains outstanding; B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r10_structured_residual.mjs
