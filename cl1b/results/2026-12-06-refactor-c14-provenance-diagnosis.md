# CL-1B refactor candidate: C14 initial-success provenance diagnosis

Date: 2026-12-06

## Evidence boundary

- Candidate round 13: `ef681ba37ec99504fd0303446774d5bf608fd84d`, workflow run 47610280549, focused-replay passed (104 native targets, 63 independent observers), formatting passed; strict clippy and full workspace remained red.
- The unmodified pre-format structural baseline `ed9e1599045a286e6c11e1848db967d753d52c42` reproduces the C14 failure. The original C14 test introduced at `2ec1e73a620ea72af7d3db9fd58df77f8fbe5dc9` already contains the same two unconditional timestamp unwraps.
- Candidate `055af63fd2c5248da342fcb83cdfbf2772cbfd37` replaces the failing double unwrap with an equivalent fail-closed predicate and diagnostic. It does not change any world rule, frozen graph, case, feedback, or acceptance threshold.

## Source-derived counterexample

Inputs are the exact C10 frozen rollback graph and C14 frozen case matrix at candidate SHA. The first case is `c14_double_reversal_a0_d0`, arm `truth_success_restore`, first target 0. C14 extends the C10 graph at PC180..183 and sends the nonzero feedback branch at PC6 to PC180.

A narrow independent deterministic evaluation of the first nine instructions (only Const, Write, Read, Branch; initial registers zero and no cells; host delivers truthful feedback immediately after PC3) gives:

| Paid step | PC | Consequence |
| --- | --- | --- |
| 1 | 0 | r2=11 |
| 2 | 3 | writes 0 to cell11; external truthful feedback cell20=1 |
| 3 | 4 | r2=20 |
| 4 | 5 | reads feedback 1 into r0 |
| 5 | 6 | takes nonzero branch to PC180 |
| 6 | 180 | r2=41 |
| 7 | 181 | reads missing cell41 as 0 |
| 8 | 182 | r2=44 |
| 9 | 183 | writes 0 to cell44 without prior PC173 or PC52 |

At this point both timestamp options are None and cell41 is absent. Thus the original success-memory assertion cannot be satisfied. The read of a missing cell yields a default zero, not proof of a prior source witness. This calculation is a source-level counterexample, not a new native run or full C14 replay.

## Disposition

Do not equate task correctness with source attestation. Do not initialize cell41 from the host, fabricate timestamps, change first goals, count an unwitnessed default value as a successful source record, silently skip worlds, or modify the frozen C14 graph in a format-only candidate. Those would change the original causal experiment.

Keep the historical original case fail-closed; obtain the precise native diagnostic from round 14. A scientifically revised C14 experiment would require separately versioned prospective protocol/source and replay, or an explicitly documented historical-negative disposition in the closeout. Neither is asserted complete here. Full workspace and strict clippy remain open; no merge or research acceptance follows from this record alone.
