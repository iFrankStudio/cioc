# R24N-R native acceptance / causal deferral ablation preregistration

## Provenance and acceptance
Source 6915830fe3b2082d2c943cf54e9bcaa63886e1cf; [native run 48207325623](https://github.com/iFrankStudio/cioc/actions/runs/48207325623). All four jobs succeeded. Independently parsed timestamp-stripped ordered SALE/LIFE/QUERY lines, rather than relying only on CI success. Each cell has 36 lives, 2304 completed requests, no missing post30 hard opportunities (48 per arm). 9216 requests, 144 lives, 8700 query records and 6516 correct sales across the four cells. LIFE sales equals correct_sales. Migrating and return24 exactly reproduce Q recovering ordered SALE/LIFE/QUERY records after timestamp removal; all three return cases have exactly equal ordered SALE/QUERY prefix to migrating before their respective return epochs.

| case | job | sales (all correct) | queries |
|---|---:|---:|---:|
| migrating | 147974415065 | 1620 | 2234 |
| return21 | 147974415695 | 1620 | 2098 |
| return24 | 147974415408 | 1628 | 2142 |
| return27 | 147974415618 | 1648 | 2226 |

## Per-arm result
Each entry is hard sales / first hard sale epoch / summed LIFE world_spent. Hard means target=1 and epoch>=30 (not target=3). Denominator 48 for each entry. '-' means no sale. First sale epoch is identical across all four finance/order settings for each arm and case.

| arm | migrating | return21 | return24 | return27 |
|---|---|---|---|---|
| 0 | 0/-/185464629 | 0/-/185465015 | 0/-/185465015 | 0/-/185464782 |
| 1 | 28/45/114382095 | 28/45/115657979 | 28/45/117463783 | 32/42/111938715 |
| 2 | 0/-/185465331 | 0/-/185464815 | 0/-/185464815 | 0/-/185465108 |
| 3 | 28/45/99195066 | 28/45/100470950 | 28/45/102276754 | 32/42/96751686 |
| 4 | 28/45/99195066 | 28/45/100470950 | 28/45/102276754 | 32/42/96751686 |
| 5 | 24/48/96062762 | 24/48/96683870 | 32/42/91176002 | 28/45/93619382 |
| 6 | 24/48/92950754 | 24/48/96030666 | 32/42/90522798 | 28/45/90507374 |
| 7 | 28/45/92969318 | 28/45/99162798 | 24/48/98492610 | 32/42/92984742 |
| 8 | 28/45/90510514 | 28/45/99162798 | 24/48/98492610 | 32/42/90525938 |

Correct sales by arm (0..8): migrating [156,188,156,188,188,184,184,188,188]; return21 same; return24 [156,188,156,188,188,192,192,184,184]; return27 [156,192,156,192,192,188,188,192,192]. Arm5/6 have equal recovery throughput in every cell, arm6 cheaper in all. Arm7/8 have equal recovery throughput in every cell; equal cost at return21/24, arm8 cheaper in migrating and return27. Arm6 vs arm8: return21 arm6 cheaper but fewer sales; return27 arm6 marginally cheaper (18564 units) but fewer sales. The return24 Pareto advantage of arm6 does not reproduce at either adjacent sampled timing.

## Exposure and temporal mechanism
All four lives per arm agree on first post30 fresh nonreplay query and first hard sale epochs. Arm5/6 first fresh query: 36/36/30/33 for migrating/return21/24/27; arm7/8: 33/33/36/30. Arms 1/3/4: 33/33/33/30; arms 0/2: 30 in all cells without hard sale. For each arm5-8 life the first actual noisy A after return is at the return epoch; arm0/2 first encounter A at24 in return21. All nine arms encounter the returned fault in every return case. Counts per arm: return21 8 for arm0/2, 12 for others; return24 8 for all; return27 4 for all.

Representative stream0/advance0: arm6 return21 ordinary mismatch at21 (deferred),24 (not deferred), saves faulty frontier27, ordinary mismatch30 (deferred),33 (not), fresh36. Arm8 return21 terminal conflict21 (not deferred), saves24, terminal27, terminal conflict30 (not deferred), fresh33. Return24: arm6 terminal conflict24 (deferred),27 (not), fresh30; arm8 terminal conflict24 (not deferred), saves27, ordinary mismatch30 (deferred),33 (not), fresh36. Return27: arm6 terminal conflict27 (deferred),30 (not), fresh33; arm8 terminal conflict27 (not deferred), fresh30. Migrating: arm6 terminal conflicts30 and33 (first deferred), arm8 terminal conflict30 (not deferred). First successful sale follows first fresh post30 query by 12 epochs in both arms in every cell. This is deterministic timing evidence, not isolated causality; recurrence time changes which state is held at cutoff and which deferral is consumed.

## Decision
Accept R as timing sensitivity evidence within the fixed schedule only. Reject timing-independent rank reversal; do not infer policy learning, general superiority, or B3/B4 acceptance. No actor policy changed in R. The actual scientific next question is whether conditional mismatch deferral alone explains the phase-dependent inversion or whether terminal latch, pause and history interactions are necessary.

## Proposed R24N-S: controlled deferral intervention (not yet implemented or run)
Keep the R fixture, all four matched finance/order lives, all four timing cases, original cost/storage/truth gates and 64-request horizon. First inspect graph construction to isolate the mismatch branch predicate (terminal history/current status, deferral state); do not modify the world fault, truth gate, fresh-search implementation or pause/latch path. Compare native arm6/8 controls with matched variants which change only deferral eligibility on terminal conflict (arm6 bypass, arm8 restore single deferral), preserving ordinary nonterminal mismatch deferral. Include exact unmodified controls, audit branch and opcode differences, record additional paid VM costs and ensure no actor-visible phase or oracle. If changing the predicate requires graph or audit updates, explicitly separate instrumentation assertions from policy semantics and check exposure before interpretation. If original predicate cannot be isolated, report non-identifiability rather than interpreting a bundled ablation. Compare first post30 fresh query, first sale, actual hard denominator, total world cost, per-life mismatch/deferral and terminal/pause trace. Hypothesis: reducing terminal deferral advances fresh search in cells where terminal conflict immediately precedes recovery, but can consume a fresh attempt under noisy feedback in return24, delaying recovery; restoring deferral may shift the opposite trajectory. A changed first clean search should correspond to changed first sale if subsequent search length remains fixed. No predicted global winner. Preserve exact matched prefix until the first actually changed branch, not until a calendar-defined point. Native evidence pending; protocol alone is not scientific acceptance.
