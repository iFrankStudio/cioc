# R24N-U6 horizon value — retrospective analysis while U7 runs

2026-12-11. Frozen source run [48738423213](https://github.com/iFrankStudio/cioc/actions/runs/48738423213). U7 [48757167477](https://github.com/iFrankStudio/cioc/actions/runs/48757167477) was still running when this analysis began; no U7 outcome is assumed.

Independently fetched and parsed the complete six U6 native job logs, joined SALE, LIFE and EXPOSE by life key and epoch, and computed cumulative restart minus sham seller balance, sales and world expenditure from the first spent-retry exposure to the end. Final seller balance deltas equal lifetime seller net deltas. Eight affected pairs within each scenario have identical trajectories; these are deterministic configurations, not 24 IID samples. The two clean-prefix scenarios have identical relative trajectories on their common horizon (offsets 0–30); first exposure is epoch27 in baseline/clean27 and epoch33 in move27.

| Offset after exposure | Clean-prefix delta sales | Clean-prefix delta seller net | Clean-prefix world saving | Baseline delta seller net | Baseline world saving |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | -2000902 | -2000902 | -1932496 | -1932496 |
| 3 | 0 | -2113311 | -2113311 | -1932496 | -1932496 |
| 6 | 0 | -2026063 | -2026063 | -1932496 | -1932496 |
| 9 | 0 | -2180739 | -2180739 | -1932496 | -1932496 |
| 12 | 1 | 4459710 | -1540524 | -1932496 | -1932496 |
| 15 | 1 | 6314986 | 314752 | -1932496 | -1932496 |
| 30 | 1 | 6314986 | 314752 | -1932496 | -1932496 |

Offsets measure request sequence, not elapsed wall time. Intermediate offsets not listed have unchanged cumulative metrics. Baseline never recovers costs during the observed horizon. Clean27/move27 first recover individual balance at offset12 and world expenditure at offset15. Immediate reward-only attribution would penalize all restart events. The world and seller objectives differ because transfers redistribute credits but do not create world compute.

## Two-point hypothetical value envelope

Let p be a hypothetical probability of the observed beneficial trajectory type, NOT a measured frequency or the probability of clean feedback. Let G_h and -L_h be the cumulative gains for favorable and adverse types at horizon h, and c>=0 any additional paid decision overhead. Then expected gain is p G_h - (1-p)L_h - c. Strictly positive expected gain requires p>(L_h+c)/(G_h+L_h) when G_h>c. Otherwise no p in [0,1] can yield strictly positive gain. Apply separately to the seller balance and world-saving objectives.

At offset12 seller break-even p=1932496/(4459710+1932496)=0.3023206699; neither observed type saves world compute at this horizon. At offset15 and beyond in this observed common window, seller break-even p=1932496/8247482=0.2343134547; world break-even p=1932496/2247248=0.8599389119, assuming c=0. At earlier horizons both types lose on both objectives. The threshold gap is an incentive alignment concern, not an instruction to optimize the actor for world welfare. There is no evidence that the two-point model covers other futures or that p is identifiable from actor observations. U7 explicitly challenges the sufficiency of the decision evidence.

## Implication for future tests

Keep the actual actor resource accounting separate from observer-only counterfactual evaluation. For any learned policy, evaluate delayed credit assignment over full matched request sequences, reserve adequacy before return, actual policy overhead, and world-cost as well as seller-net effects. Vary opportunity horizon and feedback regime prospectively, with paired controls, before claiming improved adaptation. Do not feed future outcomes, horizon-specific oracle probabilities, fault labels, or sham trajectories to the actor. This is an offline diagnostic, not a new native experiment, no world-law or actor changes. Companion script reconstructs the trajectories from six original artifacts, with paired checks and exact rational thresholds; the calculations here were independently executed against the GitHub job logs, not a claimed run of the newly written Python script. Native U7 remains pending; B3/B4 NOT MET.
