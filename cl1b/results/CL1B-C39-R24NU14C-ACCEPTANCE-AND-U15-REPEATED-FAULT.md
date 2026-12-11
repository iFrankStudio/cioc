# R24N-U14c acceptance and U15 repeated-current-fault test

2026-12-11 UTC. [U14c run 48790802270](https://github.com/iFrankStudio/cioc/actions/runs/48790802270): native job 150003042279 and compare job 150006282474 SUCCESS. Independently parsed the full native retention log and matched frozen U14b discard (149995168508), and U12 retention/discard (149932431113/149932430501). Each log contains 36 lives and 2304 completed requests. U14c adds 36 native lives. All eight affected deterministic configurations have the same results:

| Metric | Third-conflict retention | Third-conflict discard |
|---|---:|---:|
| Epoch30 paid world steps | 2875 | 2878 |
| Epoch33 successful restore | 1 | 0 |
| First subsequent hard sale | 42 | 45 |
| Lifetime correct sales | 48 | 47 |
| Retention minus discard seller net | +8315893 | reference |
| Retention minus discard world expenditure | -2315659 | reference |

The lifetime deltas equal those under U12 first-response corruption; these are matched configurations, not independent random trials. Bounded retention is profitable in both these single-current-fault contexts, but not a general solution: U10's old-corruption case favors discard, and U11 showed profitable re-entry when current evidence was clean. Neither the origin of the error nor a future clean response is available free to the actor. Retained checkpoint is unvalidated until paid replay passes. No learned mechanism or B3/B4 attainment.

## U15: repeated current corruption, preregistered

Source d6df8a0e31dec5a807082fe36338951896cda248. Use the unchanged U12 paid retention and one-strike discard policies, and extend only the environment recovery cutoff from 31 to 34. Epoch27 remains clean, first replay conflict occurs at epoch30, and the next hard demand at epoch33 remains subject to corruption at input 9,1,-6. Only two new native jobs (72 planned lives, 4608 requests); reuse U10 clean and U12 single-fault traces. Require exact pre-epoch33 behavior, query and decision equality within each fixed policy against U12, matched epoch30 paid conflict, and explicit observer checks for a second corrupted replay in retention. At epoch33 the existing bounded retry is spent; do not assume whether paid restart saves a checkpoint or benefits later recovery. Existing settlement, resource conservation, fault-law, query uniqueness and native correctness checks remain. The only audit extension is the explicit allowable cutoff 34; existing defaults unchanged. Compare complete lifecycle sales, net, world steps and first clean hard sale. No extra actor information, resources or policy changes.

The question is whether a one-retry retention window has sufficient option value when the very next paid observation remains wrong. It may fail; retain negative results. Even if profitable, longer persistence and competing memory occupancy remain untested; this is a deterministic stress case, not an independent generalization cohort. U15 implemented; native verification pending at this checkpoint. B3/B4 NOT MET.
