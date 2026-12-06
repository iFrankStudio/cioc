# CL-1B native verification ledger — experiment code versus evidence

## Current verified checkpoint (2026-12-05 UTC)

**C39-R24k — customer-financed cold start, limited mechanism evidence.** Native CI [47528534028](https://github.com/iFrankStudio/cioc/actions/runs/47528534028) passed all 30 tests on source `047b6e8521cb8567695ef48cb6abe14d67801261`. With initial seller credits 6M and hard-first demand, 0M/2M advances led to exhaustion before the first sale; the 2M advance was lost. A 5M advance enabled the first correct hard sale, but the seller exhausted on the next request. Easy-first, no advance: 16/16 correct sales. This demonstrates a finite acquisition barrier, not sustainable hard-first growth. The first structural refactor [47529282058](https://github.com/iFrankStudio/cioc/actions/runs/47529282058) passed the same 30 tests with identical R24k reported metrics; C38 R25g, R25j, R25k dedicated native runs also passed. The registration audit has since been repaired: [run 47603776239](https://github.com/iFrankStudio/cioc/actions/runs/47603776239) passed 104 focused native targets and 63 observers at `ed9e1599045a286e6c11e1848db967d753d52c42`; all 214 targets have routing ownership, not full execution evidence. Refactor closeout remains **BLOCKED** on workspace format/lint and format-sensitive source contracts; see [2026-12-06 closeout checkpoint](results/2026-12-06-refactor-closeout-checkpoint.md). Research execution resumes only after acceptance. **B3/B4 NOT MET.**

## Live SHA-pinned verification and archival channel

The [focused workflow](../.github/workflows/cl1b-focused.yml) now has two separated jobs: the Rust test job remains **read-only** and runs the selected native targets (**all** targets for full verification), accumulating failures rather than aborting the campaign on the first one; an independent *push-to-main-only* reporting job has narrowly scoped `contents:write` and writes a source-SHA/run-ID result record plus downloadable raw target logs to a separate **`cl1b-ci-evidence` branch**. This branch is not a trigger for the CL-1B focused workflow. No PR code receives a write-privileged reporting job.

**This route has now been observed completing successfully:** `cl1b-ci-evidence` contains the SHA-pinned full-run evidence for run 43723559666. For future commits, do not infer that a native run succeeded merely because the workflow exists. To retrieve evidence through the GitHub connector, search for branch `cl1b-ci-evidence`, then read `run-records/<main-SHA>-<run-ID>-<attempt>/result.txt` and `summary.txt` using `ref="cl1b-ci-evidence"`. Corroborate with the named per-target logs. If the evidence branch does not exist, it may indicate a queued workflow, a disabled Actions workflow, insufficient repository permissions or a job failure; report **UNVERIFIED** and inspect the Actions UI rather than guessing.

**CI false-green remediation:** On a routine changed-only run, a newly added `cl1b_*.rs` file **not present in the native test manifest** now fails rather than allowing a green workflow with zero executed targets. At B54 the full source-pinned verification manifest expects and has verified exactly 55 native integration targets and 42 independent observers (full run44070542217) (older counts describe historical checkouts). These manifest counts must be updated deliberately whenever another native study is introduced.

**No zero-test green verification:** Since B28b, a changed-only run aborts when no native Rust targets are selected; edits to `cl1b/analysis/*.mjs` select matching Rust target(s) by Study prefix, or run the full suite if no match. This closes the observed false-green run [43783131994](https://github.com/iFrankStudio/cioc/actions/runs/43783131994) which executed 15 observers but zero Rust tests. Any claimed native acceptance must inspect `selected_native_targets` in the source-pinned result.

## Scope-aware CI note

The native workflow (62 declared Rust targets, 50 observer programs as of B56-F1d0) now selects only the modified `cl1b_*.rs` test and known direct imported dependents for routine code changes; a CL-0 VM source/Cargo/workflow change or **manual workflow dispatch** forces the full suite. The `summary.txt` artifact records `scope`, `selected_native_targets` and changed paths. A successful **changed-only** run must never be represented as a passing B00–B40 campaign. The full source-pinned run 43723559666 was directly inspected; future changed-only passes certify only their selected targets.

## Native verification runbook

Use [the dedicated focused Actions workflow](../.github/workflows/cl1b-focused.yml), configured to run explicitly named B00–B56-F1 founder-cut native targets and B56-F1a trace observer, with B30 tests inside B29's native integration target (all on a full-scope run, selected targets on a routine change). The job records the source commit `GITHUB_SHA`, workflow ID/attempt, Rust/Cargo toolchain versions, per-target exact `cargo test --locked -p cl0-world --test ... -- --nocapture` stdout/stderr and explicit PASS/FAIL lines.

1. Open **Actions → CL-1B focused native experiments** in GitHub and locate the run corresponding to the intended **source SHA** (a run being queued, skipped, cancelled or absent does **not** pass).
2. Require a completed **success** conclusion for that exact source revision, with all target lines PASS. A failure must remain archived, not silently reclassified. Note that the very first compilation may fail before later experiments are reached: absence of a result for later targets is neither pass nor fail.
3. Download the automatically uploaded `cl1b-native-<run ID>-<attempt>` artifact (uploaded **even on failed jobs**, if any file was produced). Preserve `provenance.txt`, `summary.txt`, all target logs and corresponding commit SHA in immutable experimental storage, where possible.
4. Check scientific content before promotion: human-authored seed programs, externally supplied interventions, resource charges, exact denominators, and no latent host repair oracle. A green Rust test is **engineering consistency**, not evidence of endogenous life.
5. If no run or artifact is visible, leave status **UNVERIFIED**. Do not infer GitHub execution from a successful commit or an empty commit-status response.

**Next-stage B55 scope (not native-executed):** [B55 scientific evidence tiers and stop/pivot criteria](studies/B55-endogenous-monitor-meta-policy-variation-preregistration.md) require a single paid native actor to modify **its own monitoring/search meta-policy**, not just execute another researcher-authored nonce or watchdog layer. Distinguish seeded monitor-menu engineering (Tier1, NOT B3) from truly source-generated and subsequently revised control topology (Tier2, candidate evidence only). Keep the reported B54 55/42 full regression frozen as historical exact-source evidence; future B55 claims need their own CI and independent replay. **B3/B4 NOT MET.**

## Policy on future studies

**Do not launch an unbounded series of scripted guards and call it progress toward open-ended evolution.** Native evidence should be recovered before accepting mechanism claims. Subsequent studies must introduce a *scientifically discriminating* change such as agent-constructed competing hypotheses, within-individual policy revision based on paid native evidence, prospective holdouts or substantial falsification. Pre-register assumptions and keep all failures. Maintain CL-1A archive; avoid rerunning its hundreds of studies on each new CL-1B push.

## Historical research index

Detailed historical checkpoints and original evidence remain in the following files. Add new study results to the relevant study/result files rather than growing this overview.

- [C-series and refill verification history](history/verification-c-series.md)
- [Policy and G3Q verification history](history/verification-policy.md)
- [B-series native verification checkpoints](history/verification-b-series.md)
- [B00–B46 baseline evidence ledger](history/verification-baseline-ledger.md)
