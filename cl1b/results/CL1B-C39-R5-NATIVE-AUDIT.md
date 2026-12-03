# C39-R5 — native audit: retained counterexamples and resumption

Source 0de98cad42bce11f9d5ef858593db2a8a7ae0987; dedicated [run 47087982226](https://github.com/iFrankStudio/cioc/actions/runs/47087982226), job 144189071356, SUCCESS, 1/1 test, 128 worlds; native results matched pinned R4 expectations for all uncensored runs. Raw per-world CI excerpts in CL1B-C39-R5-NATIVE-EVIDENCE.log.

| arm | correct | wrong | rejected | budget censored | paid steps | training | probes | probe mismatches | peak |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| no audit | 56 | 5 | 2 | 1 | 11514610 | 10386870 | 0 | 0 | 481 |
| eight probes | 57 | 3 | 3 | 1 | 13998899 | 12888125 | 485 | 30 | 513 |

Total paid steps +21.57%; training +24.08%; false accepts 5 -> 3. Target n5 k3128: first arm selects [2,2,5,2] after 753 candidates, 57/998 incorrect; audit arm selects [2,2,2,5,2] after 4641 candidates, 0/998 incorrect, 872118 vs 140164 paid steps. Out-of-family piecewise n0 k3: 190 wrong outputs becomes rejection after 5 probes, 9288 candidates, 1738727 steps vs 19208 steps; this is a substantial safety/resource tradeoff, not free improvement. Both parity arms censored at 2M (9013 candidates), not rejected. Three residual in-grammar aliases persist (n5 k1210,1895,2854). Host R4 exact reference matched; fixed probe ordering and oracle costs remain researcher-authored, not autonomous probe selection or fully priced ecology. No B3/B4. Broad focused workflow in_progress/pending, not a full pass. Prior broad R3 logs show 28/63 independent observers failed; no claim of repair.

Next: characterize residual aliases and prospectively screen cheap geometric probes versus extra search or a bounded uncertainty refusal rule, then use a disjoint target family to test transfer before native changes. Avoid optimizing probes on the same three remaining failures and calling that generalization.
