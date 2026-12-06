# Post-promotion verification — 2026-12-06 UTC

Promoted source `7638787445ecd98f874b9f2d0f58055d74f090c7`: 167 observed Actions runs, 163 success, 3 failure, CL-0 Rust kernel still running at inspection. Focused CL-1B [47647269418](https://github.com/iFrankStudio/cioc/actions/runs/47647269418) and C39 multislot [47647269430](https://github.com/iFrankStudio/cioc/actions/runs/47647269430) passed. Do not equate candidate acceptance with every dedicated workflow passing.

- C14 [47647269197](https://github.com/iFrankStudio/cioc/actions/runs/47647269197): exact historical negative sentinel passed, but obsolete dedicated positive observer attempted to read the intentionally absent 274-world JSON. Dedicated workflow now explicitly replays the negative and records positive replay NOT EXECUTED. No positive assertion, world rule or scientific result is changed.
- CL-1 Study81 [47647269291](https://github.com/iFrankStudio/cioc/actions/runs/47647269291): exact `duplicate seeded code genome: 5400026` matches [historical aborted experiment](../../cl1/results/study81-aborted-preregistered-lcg-low-bits-duplicate-genome.md) run 43592644179. Preserve negative, do not repair sampler or count as positive. No new CL-1 research.
- CL-1 Study123 [47647269199](https://github.com/iFrankStudio/cioc/actions/runs/47647269199): native corpus generation completed; independent audit rejected with `ValueError: child transfer mismatch` at analyze_study123.py:173. Baseline replay on exact pre-format ed9e1599045a286e6c11e1848db967d753d52c42 has been registered, no relaxation of audit or genome selection. Cause unresolved until baseline evidence is inspected.

Hold new native CL-1B studies pending post-promotion disposition. B3/B4 NOT MET.

## Follow-up disposition

C14 exact archived rejection compatibility [47649478736](https://github.com/iFrankStudio/cioc/actions/runs/47649478736) and focused replay [47649478683](https://github.com/iFrankStudio/cioc/actions/runs/47649478683) passed. Study123 [47649478654](https://github.com/iFrankStudio/cioc/actions/runs/47649478654), exact pre-format source ed9e1599045a286e6c11e1848db967d753d52c42, independently reproduced the same child transfer mismatch, audit exit 1. The defect predates formatting; its scientific cause remains unresolved and the historical audit remains failed. No changes to CL-1 hypotheses, corpus, or acceptance. CL-0 long workspace job 47647271275 still running at this inspection; do not claim complete post-promotion pass. Proceed with frozen-log resource accounting only; new native policies still gated.
