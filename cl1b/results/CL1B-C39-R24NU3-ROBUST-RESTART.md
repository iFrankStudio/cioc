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

## Initial observer run: audit failure, offline diagnosis and repair

Run https://github.com/iFrankStudio/cioc/actions/runs/48722590955: all three native steps succeeded, all three audit steps failed. Do not mark the original workflow green. PC2242 is revisited during search, not a once-per-request gate. The observer emitted up to 3739 gate snapshots in a single request; the auditor incorrectly rejected duplicate (life, epoch, kind) keys. Original artifacts preserved.

Independently downloaded all three native ZIPs and their historical references. A streaming offline check matched every ordered SALE/LIFE/FULL/CENSORED/QUERY/DECISION/MARKER line exactly (ignoring trailing whitespace). For gate snapshots, retain first occurrence only; conflict snapshots must be unique and match every affected feedback-mismatch row and actual query count. Results:

| Case | Original state lines | First-per-kind snapshots | Conflicts | Matched native trace lines |
|---|---:|---:|---:|---:|
| baseline | 191792 | 144 | 40 | 4598 |
| clean27 | 191792 | 144 | 40 | 4698 |
| move27 | 196360 | 156 | 48 | 4638 |

24 spent-retry terminal conflicts (8 per scenario). Baseline and clean27 occur at epoch27, move27 at epoch33. Every conflict has VALID=0, query pointer cell304=2096, but already issued one query (baseline) or two queries (clean27/move27). All 111 sampled cells match the first fresh gate at the next same-target request (epoch30 or36 respectively). This is not full-state equality: credits, current-request query ledger and other cells differ. A direct jump to the resource gate would leave the pointer inconsistent with already-paid query count. The current replay responses must be retained as current-request evidence, not overwritten or queried twice. Responses can still be corrupted; no trust or correctness guarantee follows.

Repair observer to emit only first PC2242 visit per request; auditor also accepts historical repeated gate records by selecting first, while retaining strict uniqueness for conflict records. A fresh CI run is required for the corrected observer. Next U4 tests the minimal paid pointer promotion independently of actual restart. No B3/B4 claim.
