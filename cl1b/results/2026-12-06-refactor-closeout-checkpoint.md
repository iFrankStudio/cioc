# CL-1B structural refactor closeout checkpoint — 2026-12-06 UTC

Status: **structural refactor frozen; verification closeout BLOCKED; research execution not yet resumed.** This is a checkpoint archive, not a final acceptance or a new scientific result.

## Verified main baseline

Source: `ed9e1599045a286e6c11e1848db967d753d52c42`.

- [Focused run 47603776239](https://github.com/iFrankStudio/cioc/actions/runs/47603776239): routing, full focused native campaign, and evidence publication all succeeded. Source-pinned summary on `cl1b-ci-evidence`: `run-records/ed9e1599045a286e6c11e1848db967d753d52c42-47603776239-1/summary.txt`. Scope full, 104 selected native targets, 63 independent observers, zero reported target/observer failures.
- Routing audit: 104 focused + 26 legacy dedicated + 84 registered dedicated = 214; 53 modular targets and 517 dependency references. Ownership coverage is not execution coverage.
- C19a [47603776276](https://github.com/iFrankStudio/cioc/actions/runs/47603776276), C19b [47603776226](https://github.com/iFrankStudio/cioc/actions/runs/47603776226), C20 [47603776227](https://github.com/iFrankStudio/cioc/actions/runs/47603776227), C21 [47603776240](https://github.com/iFrankStudio/cioc/actions/runs/47603776240): completed success on the same source.
- Preceding lab refactor source `b732c0aa5064b3830a5339595836dac41f2a92e4`: [CL-0 run 47603200147](https://github.com/iFrankStudio/cioc/actions/runs/47603200147) world-native and lab-native passed; strict workspace formatting failed. [Historical CL-1 run 47603200158](https://github.com/iFrankStudio/cioc/actions/runs/47603200158) also failed strict checks. No full workspace acceptance.

## Isolated repair candidate and falsification

Branch: `cl1b-refactor-format-candidate-20261206`. Do not merge while required gates are red or unverified. The candidate-only workflow does not push to main.

[Run 47604478537](https://github.com/iFrankStudio/cioc/actions/runs/47604478537) produced candidate `00c6219f07f0ed195b114e9e3433052d1d9489a3`, formatted 274 Rust files using rustc 1.100.1 / rustfmt 1.11.0; committed workspace format check passed. This broad textual change is **not** assumed equivalent to frozen evidence. Strict Clippy failed with 8 diagnostics across B24, C38-R23 and C39-R5. Workspace tests failed at B56-F1d0/F1d1a: literal source checks assumed compact Rust syntax (e.g. PC98 Branch and B53 receipt check).

Candidate follow-up commits preserve Debug evidence fields (explicit narrowly scoped dead-code expectations), replace two boolean equality assertions with equivalent assertions, disambiguate assignment spacing and group C38-R23 trial arguments without changing axes. Round 2 [47604644767](https://github.com/iFrankStudio/cioc/actions/runs/47604644767) is not yet accepted. B56 follow-up `a36329388b60393851b04332ef2c61daf96c3a6b` normalizes whitespace and optional trailing field commas before checking the same opcode literals; no PC, numeric operand or branch destination intentionally changed. Round 3 workflow trigger: `908a408141b2aa4f5cc81e75bb480dacdcd3d0b7`. These repairs are unverified at this checkpoint. Preserve failures and inspect independent observers for similar source-text assumptions; if normalization would weaken a contract, retain the exact frozen fixture instead.

## Closure gates

1. Verify exact candidate SHA, workspace formatting, strict Clippy, workspace tests, all 104 focused targets and 63 observers; retain raw failure logs. Do not confuse a format-only success with semantic equivalence.
2. For every altered source-dependent observer or dedicated campaign, verify its actual source/provenance contract and native execution; report exact coverage. A full workspace test command may terminate at first failure; absence of later results is unverified.
3. Compare the C39-R24k frozen metrics and causal controls with the pre-refactor record. Promote only verified changes to main without the temporary workflow and without overwriting concurrent work.
4. Update README/VALIDATION from the actual resulting SHA and runs; record any remaining scoped legacy debt explicitly. No weakening of scientific gates or new CL-1A research.

## Research handoff (prospective, not executed)

Resume from C39-R24k, not a new architecture. Verified R24k source `047b6e8521cb8567695ef48cb6abe14d67801261`, [run 47528534028](https://github.com/iFrankStudio/cioc/actions/runs/47528534028): initial 6M, hard-first 0M/2M advance failed before first sale, 5M permitted first correct hard sale but exhausted on next request; easy-first without advance 16/16. This is a resource acquisition barrier, not sustainable individual evolution.

Proposed next discriminating question: can the same paid native individual use its own prior observed costs and retained knowledge to choose between affordable acquisition, deferral and service, then survive repeated hard-first demand without host-targeted rescue? First audit the existing R24 series so the protocol is not redundant. Preregister matched initial budgets, identical prospective demand schedules, fixed exogenous buyer advance/credit rules across arms, native paid policy revision versus static and disabled-revision controls, full denominators including exhaustion, exact per-request resource accounting, and held-out demand orders. Count only native causally attributable decisions; no host optimizer, guaranteed revenue, privileged extra energy, or success-only selection. Require multiple independently declared windows, improved persistence AND valid service at matched resource opportunity before making any cumulative-adaptation claim. If gains vanish on held-out orders or under retention ablation, record the negative result and pivot. **B3/B4 NOT MET.**
