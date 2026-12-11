# R24N-U3 — robust envelope and restart-state preflight

Offline envelope executed locally against the downloaded T, U1 and U2 paired ZIPs. The script r24nu3_robust_envelope.py deduplicates historical baselines, checks identical repeated metrics, and reconstructs 10 selected scenarios × 8 matched life keys × 4 policies = 320 distinct scenario/key/policy rows. Reproduce: python cl1b/analysis/r24nu3_robust_envelope.py T.zip U1.zip U2.zip. No assumed real-world scenario probabilities; the equally weighted means are descriptive only.

| Policy | Minimum hard sales | Maximum hard-sale regret vs best of four | Mean hard sales | Mean world spend | Mean first fresh epoch |
|---|---:|---:|---:|---:|---:|
| 00 | 6 | 2 | 7.2 | 23598369.15 | 18 |
| 01 | 6 | 1 | 6.9 | 23011187.0 | 18 |
| 10 | 6 | 2 | 7.1 | 23427504.6 | 20 |
| 11 | 6 | 1 | 6.9 | 22826381.8 | 20 |

00 maximizes sampled mean hard sales; 01/11 minimize sampled worst regret; 11 minimizes sampled mean spend but delays first fresh response. No fixed policy is universally best across objectives. Do not choose a universal fitness weighting or tune a policy from this retrospective sample.

Next native preflight: inspect whether the second conflict's forced discard could be followed by a safe fresh restart in the same request. U2 clean27/01 showed that even clean current responses can invalidate a stale checkpoint. Merely clearing the valid bit is not enough to establish safe re-entry: search cells, query pointer and already paid feedback must be consistent; a repeated query may violate current request protocol. Snapshot the known search ranges, query buffer, continuation flags, query count and credits at actual feedback_bad and 2242 resource gate events. Compare spent-retry conflicts to the next fresh gate for the same target in the same life; intervening requests and paid credit changes mean this is diagnostic, not a direct state-equivalence test. No new actor reads/writes, no new capacity, no kernel change. Verify exact parsed native trace equality to historical same-policy artifacts. Three scenarios × 36 lives = 108 lives, 6912 planned requests. Only 01, both affected arms, and unchanged other arms; selected to observe the known retry path, not a factorial efficacy test.

If preflight passes, use the differences and actual CIL entry semantics to design a paid bounded restart or a fresh-search alternative. Preserve refusal on insufficient credit and all correctness, settlement, query uniqueness, and capacity invariants. No reuse of invalid executable state. Compare with original refusal, and equal-overhead sham where feasible. Do not claim restart safety or autonomous learning from the observer. Native results pending; B3/B4 NOT MET.
