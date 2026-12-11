# R24N-U14a/b acceptance and U14c bounded retention gate

2026-12-11 UTC. U14a [48787589923](https://github.com/iFrankStudio/cioc/actions/runs/48787589923) native jobs and final comparison 149995195686 all SUCCESS. Accept the earlier paid-PC census without upgrading its descriptive initial-op labels to causal deletion evidence.

U14b [48788548970](https://github.com/iFrankStudio/cioc/actions/runs/48788548970) at d9f0572: sham 149995167845, resume 149995168343, reference 149995168508, and compare 149998953209 all SUCCESS. Independently parsed all three native logs: each 36 lives, 2304 completed requests. 108 native worlds, 6912 completed requests. Pre-fork and same-world matched intervention accounting gates passed. In each of eight affected deterministic configurations, publication at epoch27 contains three correct observed responses; epoch30 has replay observations [1,1,2], truths [1,1,1], conflict on third input 9,1,-5. No new query, sale or checkpoint at that request in any arm.

| Per affected configuration | U11 old corruption | U13 first current corruption | U14b third current corruption |
|---|---:|---:|---:|
| Replay prefix | 3 | 1 | 3 |
| Sham epoch30 world cost | 2884 | 2792 | 2884 |
| Resume epoch30 world cost | 2003909 | 1935288 | 1964723 |
| Resume new checkpoint | 1 | 0 | 0 |
| Resume minus sham lifetime correct sales | +1 | 0 | 0 |
| Resume minus sham seller net | +6477386 | -1932496 | -1961839 |
| Resume minus sham world expenditure | -477152 | +1932496 | +1961839 |

U14b same-world discard reference costs 2878 at epoch30; both sham and resume first subsequent hard sale at epoch45, as does reference. All lifetime excess of resume versus sham is incurred at epoch30. Eight configurations are not IID. A three-observation prefix is **not sufficient** to make immediate search productive. This rejects the proposed simple prefix-only gate; it does not identify the optimal use of evidence or establish that the actor can distinguish old/current corruption. U11 and U14b have different current response values and earlier histories despite matching prefix length. The same paid current observations used for search may themselves be erroneous. No general policy promotion, no heldout generalization claim.

## U14c experiment, pending

[Run 48790802270](https://github.com/iFrankStudio/cioc/actions/runs/48790802270) at 12915b5. Test the existing bounded-retry retention control (U10/U12) without changing its actor logic, now under the exact U14b third-response environment. Only one new native job (36 lives / 2304 planned requests), reusing U14b's same-world provisional discard reference, U10 clean controls and U12 first-response noise controls. U12 comparison is parameterized by fault input, old default unchanged. Require the same paid prefix before feedback fork, all unaffected lives identical, three replay observations with first two correct, conflict on third, one deferred retry with no sale, no restoration and no new checkpoint at exposure. Preserve existing accounting and settlement assertions, compare subsequent restore/sale timings and lifetime correct sales, net and world expenditure. No requirement that the policy outperform the comparator; any adverse outcome is retained.

This is the minimal existing quarantine-like control (retention followed by paid revalidation, not permission to execute unvalidated state). It is not a new learned mechanism. If retention succeeds in both current-noise cases, it still needs old-corruption tradeoff and multi-conflict/demand-horizon tests before considering a policy improvement. No independent probe storage added, and non-destructive concurrent search feasibility is still unresolved. U14c queued when recorded. B3/B4 NOT MET.
