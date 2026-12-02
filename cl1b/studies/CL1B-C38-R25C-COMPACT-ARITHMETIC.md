# C38-R25c — compact native arithmetic

Parent 05ec7f4a32973b39f86c52a9e4a8a2ea4fc08905. R25b native result archived. SUBSET_PREFLIGHT_OBSERVED, NATIVE_PENDING. Same input, integer semantics, caps, output commit marker, 6000 admission gate, capacity and frozen matrix as R25b. No kernel change. Loop over input bounds, swap endpoints in registers, reuse one signed division routine with stage flag; unit denominator direct result, other denominators consume blocks of 8 then single steps, reject nonzero remainder. Exact signed cap checked per stage; intermediate magnitude bounded, loop aborts when quotient exceeds 256. No host arithmetic in actor. Native observer asserts expected result and aggregate step totals. Isolated fixture only; no paid samples/holdout, no full production graph or low-credit bootstrap. Subset comparison against exact prior graph on 3795 matched cases and 10000 deterministic pseudorandom triples (many out of range), no mismatched results. Fuzz not native or exhaustive.

|case|n|R25b steps|R25c steps|R25b max|R25c max|win/tie/loss|
|---|---:|---:|---:|---:|---:|---|
|stable|2292|1088336|976908|912|623|1299/31/962|
|mixed|1488|509069|365902|2470|630|889/0/599|
|edge|15|12892|2435|2269|245|10/1/4|

Nodes 243 -> 224; fuzz maximum 940. Stable lower cost is not guaranteed for every case. Preserve R25b if actual integration is uneconomic. Next compare bounded arithmetic plus R24 graph/storage envelope and implement a single-holdout matched reuse/refresh pilot only if feasible; keep verified publication mandatory. Historical 28 observer failures unresolved; B3/B4 NOT_MET.

Reproduce: cd cl0 && cargo test --locked -p cl0-world --test cl1b_c38_r25c_native_arithmetic -- --nocapture
