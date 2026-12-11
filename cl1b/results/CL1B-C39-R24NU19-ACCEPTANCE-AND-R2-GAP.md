# R24N-U18/U19 acceptance and residual witness diagnosis

2026-12-11 UTC. U18 [48809135677](https://github.com/iFrankStudio/cioc/actions/runs/48809135677) native jobs 150067501180 and 150067501826 and comparison 150071265101 all SUCCESS. U19 [48810092366](https://github.com/iFrankStudio/cioc/actions/runs/48810092366) static grammar and native jobs 150070847653 and 150070848269 SUCCESS. Both Python grammar and superset consistency analyses passed CI. U19-R1 [48814395248](https://github.com/iFrankStudio/cioc/actions/runs/48814395248), job 150086031363 SUCCESS: reran the original source-pinned coverage analyzer on the downloaded original native log and obtained byte-identical coverage.json. No new native lives in R1.

## U18 accepted termination provenance

Each of eight affected deterministic configurations has the following counters; no IID generalization. All historical parsed behavior/accounting checks passed.

| Case | Epoch | Marker | Admitted | Resource stop | count315 | counter308 | Terminal |
|---|---:|---:|---:|---:|---:|---:|---:|
| Correlated error | 27 | 2331 | 2330 | 1 | 2330 | 1670 | 0 |
| Correlated error | 30 | 1409 | 1409 | 0 | 3739 | 261 | 1 |
| Clean | 27 | 1806 | 1805 | 1 | 1805 | 2195 | 0 |
| Clean | 30 | 957 | 956 | 1 | 2761 | 1239 | 0 |

Thus the correlated-error terminal occurs before the search counter is exhausted. Counts alone do not establish distinct coverage or evidence consistency. Clean versus correlated contexts differ in prior paid evidence, not a single-factor policy ablation.

## U19 accepted observer coverage

One prespecified life (arm6, stream0, advance0), epochs27 and30, reproduced in a 36-life native job.

| Epoch | Distinct admitted | Verified distinct rejection | Missing observed outcome |
|---|---:|---:|---:|
| 27 | 2330 | 2269 | 0 |
| 30 | 1409 | 1409 | 0 |
| Union | 3739 | 3678 | 0 |

Every static grammar candidate appears exactly once in the combined admission census. All 3678 counted rejections have an independently verified native computed mismatch against a record in the final evidence. Remaining 61 recipes have lengths 3/4/5 in counts 4/30/27. No excluded records or outside-grammar candidates. Admission coverage 100%, observed verified rejection coverage 98.37%. This is a traced single life, not proof across all worlds. The remaining witnesses cannot be replaced by the fact that an offline exhaustive evaluator has zero survivors. A terminal state is not yet an actor-side inconsistency certificate.

## U19-R2 accepted

Source 13470ad6428c8fcd83e5e99caa5cd9a9ac14f3b1. Read the existing raw candidate/pass/reject records, require their full one-to-one mapping and classify the 61 unrejected recipes by evidence length at the native pass and by independently computed contradictions in earlier versus later evidence. No new native trials. The independent evaluator is observer-only; it cannot be counted as paid native work. The aim is to distinguish a missing trace path from incomplete closure when a new observation arrives after some candidates already passed. [U19-R2 run 48814665181](https://github.com/iFrankStudio/cioc/actions/runs/48814665181), job 150086998812 SUCCESS. All 61 missing recipes correspond to native passes at epoch27 with exactly two paid query records. None contradicts any of the 24 training records or first two queries in the independent evaluator. All 61 contradict only the third query (zero-based evidence index 26), which arrived later. This is an evidence-extension coverage gap: the original trace has no paid rejection witness for those earlier survivors under the final evidence. It is not proof that every alternate execution path lacks any possible rejection; no such witness is counted without a trace. The offline evaluator closes the mathematical contradiction but the actor has not paid to close these 61 witnesses.

## Next gate: native residual witness closure

Use a bounded, explicitly charged survivor ledger or equivalent sufficient representation. Every admitted candidate must either have a verified rejection under a retained evidence prefix or be tracked as an unresolved survivor. Evidence is append-only within the proof scope; replacement, training-context change, or checkpoint inconsistency invalidates the certificate. When a new paid observation arrives, evaluate prior survivors against it using native CIL and count the real compute and storage charges. A valid no-model certificate requires exact coverage of the declared grammar, zero unresolved survivors, and no overflow or incomplete work. Unknown, budget stop, and capacity exhaustion must remain distinct from contradiction. The ledger must originate from actual actor evaluation outcomes, not an externally supplied list of the known 61, and its capacity must be justified independently of this observed count. First measure available storage and verify non-destructive bounded representation, then compare with an equal-cost sham; do not tune capacity to this frozen case and claim generality. This is a proposed mechanism only, not yet implemented. No fixed retry or oracle rule installed. B3/B4 NOT MET.
