# C37-R1 — costed canonical and factorized induction, active elimination

Parent f5e35c146171bc6a94e412f10698027a6b066add; executable 76cda2d04306da46194c1c7407d15b2685faf057. 48 paired scenarios, 288 abstract worlds, 18688 offered requests per arm. Eight new seeds, 4 announced epochs, horizon4/32/256, initial8000/100000, reward20 per correct output, cap112, emission tariff2. Task, random training and production PRNG streams are separated; full 256 requests generated per epoch and sliced to horizon, so same seed has identical target and training sequences across horizons. 567 authored DAG descriptors, reduced to315 by commutative operand ordering (not full semantic canonicalization). Task target unknown to policies; exact outputs obtained only via charged observations or external scorer. All arms use three postselection fixed checks, then heldout production; no failed checks or wrong production observed. Not a proof of general semantic equivalence.

Raw and canonical use same eight random samples, first consistent descriptor. Factored retains first-node output per training sample lazily, reuses for each second-node candidate in same first-node group. Charges enumeration, group comparison, cache checks/reads/writes/release. Its enumeration charge4+group1 vs raw/canonical7 is an explicit modeling assumption, so cost advantage is not uniquely attributable to caching. Active starts with 315 live candidates in ten 32-bit words, finds first up to four survivors, chooses remaining diagnostic input with most distinct predictions among those hypotheses, obtains paid answer, scans entire live bitset and eliminates inconsistent candidates. Up to eight fixed diagnostic points, possible early stop after only one survivor; no large guest table of descriptors. Active probe selection and bit operations charged abstractly; host raw/canonical descriptor arrays, generator and control logic implement assumed grammar and tariffs. Candidate recipe kept in six fields. Factorized construct emits two four-unit nodes; fused uses same recipe and optimistically assumes zero decode cost, not an established native implementation. All arms charge input, dispatch, arithmetic, feedback and storage release. Abstract state capacity includes sample/cache/bitset/witness, not host arrays and loop temporaries. No native CIL or CI.

| arm | complete | correct | wrong | paid | net-positive complete | peak |
|---|---:|---:|---:|---:|---:|---:|
|raw|31|15916|0|738209|4|83|
|canonical|37|18144|0|614559|6|83|
|factored|43|18576|0|547004|10|99|
|active|24|9344|0|1753053|0|64|
|factored_construct|43|18608|0|514486|14|99|
|factored_fused|43|18608|0|509836|14|99|

Complete = all offers correct and final release paid. Net-positive complete means final credit >= initial (not necessarily strictly positive). Aggregate costs differ in coverage. All 24 high-credit scenarios are the all-arm complete subset (9344 correct each).

| arm | setup total | observations | candidate evaluations/attempts | paid | net |
|---|---:|---:|---:|---:|---:|
|raw|339264|1056|14856|451968|-265088|
|canonical|210912|1056|8790|323616|-136736|
|factored|164700|1056|8790|277404|-90524|
|active|1448361|858|36183|1561065|-1374185|
|factored_construct|165948|1056|8790|260732|-73852|
|factored_fused|164124|1056|8790|258140|-71260|

Factored setup cost decreases ~51.45% vs raw, at extra peak16 units. Canonical alone reduces setup ~37.83%. Factored vs canonical setup saves46212 under stated charge model. Active uses198 fewer observations (~18.75%) but more than 4x raw setup cost; its counted attempts exclude probe-selection prediction evaluations, charged separately. Active dies in all24 low-credit scenarios; no net-positive complete worlds. This negative result is for the particular four-survivor heuristic and charged full scans, not all active learning. Lower observation count is not a proxy for lower total resource cost.

## Matched high-credit long horizon (8 seeds x 4 epochs x 256 offers =8192 each)

| arm | paid | net |
|---|---:|---:|
|raw|211584|-47744|
|canonical|168800|-4960|
|factored|153396|10444|
|active|581283|-417443|
|factored_construct|137684|26156|
|factored_fused|136820|27020|

For factored construction 7/8 long high-credit scenarios finish with nonnegative net vs5/8 factored and2/8 raw. Fused ties construct on that count and saves864 credits (construction/release overhead avoided). At horizons4 and32 all high-credit arms lose aggregate resources; no complete nonnegative world. This is a finite reward-model result, not indefinite sustainability or conservation in native environment. All-arm complete subset is only high-credit and should not be taken as unconditional economics.

Next: avoid costly full candidate elimination; test sparse symbolic identification from exact finite differences or factored semantic signatures under explicitly bounded storage, without assuming a free symbolic solver. Separate query price sensitivity from computation overhead and compare equal enumeration tariffs, with shared task/sample streams. Investigate persistent knowledge reuse across repeated/related tasks; require new heldout targets and semantic counterexamples. Verify whether zero-decode interpreter is feasible under actual CIL register/dispatch constraints before claiming executable construction necessary. Native R6–R8 verification not obtained in this turn; no Rust execution, B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r1_costed_induction.mjs
