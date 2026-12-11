# R24N-U15 acceptance and U16 signed-conflict test

2026-12-11 UTC. [U15 run 48798742451](https://github.com/iFrankStudio/cioc/actions/runs/48798742451) native jobs 150030744019 (control) and 150030743473 (provisional) and comparison 150034350278 all SUCCESS. Independently parsed both native logs: 36 lives and 2304 completed requests each. All eight affected deterministic configurations have these identical deltas:

| Per configuration | Retention | Immediate discard |
|---|---:|---:|
| Epoch33 request cost | 2786 | 2003435 |
| Epoch33 new checkpoint | 0 | 1 |
| First clean hard sale | 48 | 54 |
| Lifetime correct sales | 46 | 44 |
| Retention minus discard net | +13992529 | reference |
| Retention minus discard world steps | -1992061 | reference |

The retained checkpoint conflicts on epoch30 and again on epoch33; its bounded retry is exhausted, it is invalidated at the second conflict, and a fresh clean checkpoint is made at epoch36. The discard arm instead makes a new checkpoint at epoch33 using a corrupted observation. This is consistent with a benefit from avoiding premature contaminated search, not merely from preserving a valid checkpoint until recovery. No claim of a uniquely isolated mediation effect. Retention did not preserve the original checkpoint through the two faults. Single-fault U12/U14c retention gain was +8315893; U10 old corruption retention loss was -5996039 with one fewer correct sale. The policy is context-dependent.

## Diagnostic economics, not actor knowledge

For only the two fixed historical single-conflict contexts (old corruption and current corruption), write p as a hypothetical probability of the current-corruption context. Expected net difference of fixed retention versus immediate discard is p*8315893-(1-p)*5996039. Break-even p=0.4189538491. This is an illustrative sensitivity calculation, not an empirical prevalence, posterior, policy bound across other worlds, or actor-readable probability. U15 shows a third outcome class and different payoff; no distribution is identified. No policy is promoted based on this calculation.

A confound remains: the historical fault adds +1 to the response, so the old-corruption mismatch moves from 2 to 1, while the current-corruption mismatch moves from 1 to 2. Direction is not guaranteed to reveal the source. No truth label is provided to the actor.

## U16 protocol, pending

Source f5f41d852baca2c6c6fda25732591d27cdeace4c. Use identical U14c retention and U14b immediate-discard reference policies. At epoch30 only, reverse the fault sign from +1 to -1 on the third replay input 9,1,-5. The clean stored value remains 1 and the current corrupt observation becomes 0, giving a downward conflict without old corruption. All other responses, resources, demand, actor code and budget unchanged. Keep existing observer accounting with explicit opt-in sign override (defaults remain +1). Compare both policies with frozen clean U10 and positive-fault U14b/c logs, require exact paid prefixes before epoch30 and exact first changed input and signed difference; no correctness/settlement exemptions. Two new native jobs, 72 lives / 4608 planned requests. No outcome preselected. This rejects or narrows a simple direction-only explanation if the result warrants it, but does not create an observationally identical full state or validate a learned policy. U16 pending. B3/B4 NOT MET.
