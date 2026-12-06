# CL-1B — Continuous individual evolution

## Current verified checkpoint (2026-12-05 UTC)

**C39-R24k — customer-financed cold start, limited mechanism evidence.** Native CI [47528534028](https://github.com/iFrankStudio/cioc/actions/runs/47528534028) passed all 30 tests on source `047b6e8521cb8567695ef48cb6abe14d67801261`. With initial seller credits 6M and hard-first demand, 0M/2M advances led to exhaustion before the first sale; the 2M advance was lost. A 5M advance enabled the first correct hard sale, but the seller exhausted on the next request. Easy-first, no advance: 16/16 correct sales. This demonstrates a finite acquisition barrier, not sustainable hard-first growth. The first structural refactor [47529282058](https://github.com/iFrankStudio/cioc/actions/runs/47529282058) passed the same 30 tests with identical R24k reported metrics; C38 R25g, R25j, R25k dedicated native runs also passed. The registration audit has since been repaired: [run 47603776239](https://github.com/iFrankStudio/cioc/actions/runs/47603776239) passed 104 focused native targets and 63 observers at `ed9e1599045a286e6c11e1848db967d753d52c42`; all 214 targets have routing ownership, not full execution evidence. Refactor closeout remains **BLOCKED** on workspace format/lint and format-sensitive source contracts; see [2026-12-06 closeout checkpoint](results/2026-12-06-refactor-closeout-checkpoint.md). Research execution resumes only after acceptance. **B3/B4 NOT MET.**

## Thesis and nonrequirements

Study whether **one logically continuous native digital organization** can maintain activity, alter its own executable information, recover from harmful internal changes, and accumulate effective adaptation under bounded compute/storage and environmental perturbations.

Birth, copy/launch, genetic inheritance, populations, aging, externally specified life rewards, and an immutable 'essential core' are **not necessary acceptance requirements**. Individual continuity is an empirically tested organizational relation, not process-ID equality, byte equality, uptime, or an observer's subjective attribution.

An organism-level conclusion must not be inferred solely from self-modifying code, an automatic rollback instruction, increasing output, a better hand-designed algorithm, or survival of a selected subset.

## Rules of the world

- Keep the accepted CL-0 Rust/CIL VM and generic, resource-accounted graph/information/compute primitives. No host `LIFE`, `REPAIR`, `FITNESS`, `OPTIMIZE`, or dedicated rollback oracle.
- Host snapshots/replay are **observer/laboratory instrumentation** unless a native agent itself constructs, owns, accesses and pays for corresponding recoverable information. Host test-harness restoration does not count as native recovery.
- Allow native code changes via existing CIL operations, including `PatchNext`, `PatchConst`, graph edits and normal writes. Trace internal vs external origin and debit every attempted instruction.
- A candidate may consist of several coupled processes or graph objects **within one causal organization**; do not define separate processes as separate lives by fiat. Account for all component state and storage.
- Researcher-authored seed code, descriptor layouts, protected monitors, repair scripts, and chosen perturbations must be labeled external. They may be used as *positive engineering controls*, never scored as spontaneous invention.

## Necessary resource feasibility condition (B18 source-level audit)

Finite **instantaneous** compute/storage capacity is compatible with long-term life, but a permanently closed world with finite **total lifetime** compute inventory is not: native CIL instruction charges eventually exhaust that inventory. Before interpreting B2–B4 as *ongoing* self-maintenance, establish an identity-neutral, auditable world-side **resource flux** and show that the individual itself accesses it through charged native actions. Host-targeted top-ups, initial endowment and merely having unspent credits at the observation cutoff must not count as endogenous resource acquisition. See [B18](results/B18-finite-compute-source-audit.md). This is a necessary condition, not sufficient evidence of cyberlife.

## Research phases / acceptance gates

| Gate | Exact question | Required evidence | Forbidden inference |
| --- | --- | --- | --- |
| B0 substrate | Can one CIL actor change its **own running** code, with causal behavior and finite charges? | single-actor self-edit vs mutation-disabled sham, intact actor identity, event/provenance/credit checks | that an authored edit is self-improvement |
| B1 functional continuity | Does a changing actor retain an independently declared function across multiple nontrivial internal code transitions? | matched initial worlds, measured pre/post function and code hashes, traps and losses retained | that a persistent PID equals persistent life |
| B2 native recovery | After a harmful perturbation, can internal operations recover relevant function without laboratory restore? | damage/sham/disabled-repair/resource-ablated arms, native snapshot provenance and complete resource accounting | that a host replay is self-healing |
| B3 cumulative adaptation | Do retained native changes improve persistence or task performance on **unseen environmental conditions**? | prospective training/holdout split, randomized order, matched edit opportunity/compute and negative controls | that externally selected best-of-N equals endogenous selection |
| B4 endogenous organization | Do the organization and adaptation policy arise from world-local interactions rather than a scripted repair/reward apparatus? | preregistered causal component ablations, multi-window self-maintenance, non-scripted provenance, independent replication | that a single good trace establishes life |

These gates are **sequential scientific claims**, not mandatory complexity of initial software releases. Negative results count. Do not quietly relax criteria or discard failed worlds.

## Evidence validation status

**Full native mechanism verification PASS at source SHA `5f4ce96ed596e434d89e5f74ac0aa2b05944fc7e`.** [GitHub Actions full-scope run 43723559666](https://github.com/iFrankStudio/cioc/actions/runs/43723559666): **22/22 native Rust targets PASS, 8/8 independent observer analyses PASS, source/toolchain-pinned artifacts published**. See [complete verified checkpoint](results/CI-2026-11-15-full-native-verification.md) and [verification ledger](VALIDATION.md). These results validate deterministic **engineered mechanisms and negative controls**, not endogenous organization, open-ended evolution, or cyberlife. B3/B4 scientific acceptance remains **NOT MET**; future source changes require new verification.

## First implementation and scientific caveats

See the archived study index below. Historical compatibility checks for CL-1A do not authorize new CL-1A experiments.

## Historical research index

Detailed historical checkpoints and original evidence remain in the following files. Add new study results to the relevant study/result files rather than growing this overview.

- [C1–C27 and refill checkpoints](history/overview-c-series.md)
- [Policy and G3Q checkpoints](history/overview-policy.md)
- [B49–B56 historical checkpoints](history/overview-b-series.md)
- [First implementation: study index and scientific caveats](history/overview-initial-studies.md)
