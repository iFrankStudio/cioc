# R24N-Q native acceptance / R24N-R recurrence timing protocol

## Evidence

Source e6d38e0c6f1297efd37500dcc14aa7932d5fbc69; [native run 48104737340](https://github.com/iFrankStudio/cioc/actions/runs/48104737340). All four jobs passed. Independent aggregation from timestamped SALE/LIFE/QUERY lines found 2304 completed requests and 36 lives per cell (9216/144 total), 7548 query records, all 6112 sales correct. The ordered 864 pre-24 SALE records were directly compared after removal of CI timestamps and are exactly equal across all four cells (not merely equal hashes). Each cell has four matched finance/order lives per arm.

| Mode | Pattern | Job | Correct sales | Queries |
|---|---|---:|---:|---:|
| persistent | migrating | 147613288048 | 1432 | 1838 |
| persistent | reverting | 147613287945 | 1432 | 1334 |
| recovering | migrating | 147613288077 | 1620 | 2234 |
| recovering | reverting | 147613287369 | 1628 | 2142 |

All nine arms encountered actual noisy A after recurrence (8 queries per arm in recovering; 56 persistent). No hard sales before epoch30 or in persistent cells. Recovering mode per-arm hard target sales after cutoff (48 opportunities/arm), first hard sale epoch (all four lives agree) and summed LIFE world_spent:

| Arm | Hard sales M/R | First hard sale M/R | World cost M/R |
|---|---:|---:|---:|
| 0 | 0/0 | -/- | 185464629/185465015 |
| 1 | 28/28 | 45/45 | 114382095/117463783 |
| 2 | 0/0 | -/- | 185465331/185464815 |
| 3 | 28/28 | 45/45 | 99195066/102276754 |
| 4 | 28/28 | 45/45 | 99195066/102276754 |
| 5 | 24/32 | 48/42 | 96062762/91176002 |
| 6 | 24/32 | 48/42 | 92950754/90522798 |
| 7 | 28/24 | 45/48 | 92969318/98492610 |
| 8 | 28/24 | 45/48 | 90510514/98492610 |

M=migrating, R=reverting. Arm8 persistent cost 49644382/58294626, hard sales 0/0, terminal events 8/12, pauses 64/52, terminal conflicts 4/8. Arm8 recovering terminal events 8/8, pauses 16/8, terminal conflicts 8/8. All four arm8 lives in R have terminal events at12 and20 and terminal conflicts at16 and24; the first differing replay input at24 is A, observed 2 versus truth1. In persistent R a third terminal event occurs at30. In recovering R the conflict at30 is feedback_mismatch rather than terminal_conflict (the state saved at27 is nonterminal). Thus counting only terminal_conflict would miss an actual recovery signal.

### Trace-level explanation and scope

Representative stream0/advance0 SALE trace, recovering R: arm6 terminal at21; mismatches at24 (deferred) and27 (not deferred); fresh clean search saves frontier at30, restores at33/36/39, first sale42. Arm8 terminal at20, pause21, conflict24 (not deferred), fresh faulty search saves at27, mismatch30 (deferred) and33 (not deferred), fresh clean search36, restores39/42/45, first sale48. In migrating control arm6 conflicts at30/33 and starts clean at36, first sale48; arm8 conflicts at30 and starts clean33, first sale45. This is an observed path explanation, not yet an isolated causal ablation of the deferral or terminal policies. Reversal: arm6 beats arm8 by eight hard sales and 7969812 resource units (8.09% relative to arm8) in recovering R; arm8 beats arm6 by four hard sales and 2440240 units in M. Arm7/8 are identical on recovering R aggregate metrics. Evidence supports observable recurrence and a deterministic policy ranking reversal, not general superiority or learned adaptation of the policy itself. No B3/B4 acceptance.

## R24N-R preregistration: recurrence timing sensitivity

Test if the Q reversal depends on alignment between the recurrence and the checkpoint/deferral cycle. Retain all nine arms, four finance/order settings, 64 requests per life, exact truth gate, cost/storage limits and cutoff30. Recovering only: migrating control (A before16, B until30) and three return cases (A before16, B until return epoch21/24/27, A until30). Both return24 and migrating duplicate Q for positive reproduction checks. Four cells of 36 lives/2304 opportunities. Persistent recurrence already established in Q and is not repeated in this screening experiment. No new policy, no actor-visible phase information or truth feedback. Exact scheduled-noise audit parameterized by return epoch; original mode/pattern defaults remain unchanged.

Preregistered: migrating and return24 should reproduce Q normalized SALE/LIFE/QUERY records; each return case should match migrating before its own return epoch. Arm8's stored A,B evidence at20 predicts observable A mismatch at first eligible replay after each return (record actual exposure and any earlier mismatch). Direction of arm6/8 ranking for return21/27 is deliberately not predicted: the specific phase alignment hypothesis predicts that clean-search start/deferral timing and relative rank can change, not that recurrence always favors arm6. If both additional return cases show same rank reversal, that is evidence across this limited timing grid, not generalization. Compare per-life first clean fresh query, mismatch and deferral sequence, first hard sale, hard sales out of actual post30 opportunities, all correct sales, total resource cost. Explicitly compare arm5/6 and7/8; report if equal, crossing or nonexposure. Do not promote a policy on one fixture or infer learning of a meta-policy from fixed arm differences. Only consider a targeted policy ablation after these results, not a new mechanism before verification.

R native results pending.
