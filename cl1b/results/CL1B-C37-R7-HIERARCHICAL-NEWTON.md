# C37-R7 — incremental degree identification and sample alias counterexamples

Parent 30f4e50111aac1a3851ab7db10f68a000183409c. Initial executable a3a0414a010dd85f98b24d4651aa437b648f57f8 (1008 worlds); corrected observer audit and monomial production arms 12f38490f41c9df196e373c882a69a100ddb051b (1440 worlds). Total 2448 abstract model world executions; final 144 paired scenarios x10 arms, 165888 offers per arm. Six new seeds, six regimes, 16 announced task epochs, horizons16/128, initial8000/100000, reward20 and exact observation cost6. R6 related/novel/extended/mixed/unsupported regimes unchanged; new alias regime uses same novel base functions, adding +1 at a single production point in every odd epoch. Trap is selected by observer from production points outside the simplex; production points already distinct from random training and fixed checks. Deliberate adversarial sample alias, not a representative frequency estimate. Neither trap nor regime labels exposed to learner. Alias and unsupported are outside bounded polynomial class. Observer audit initially missed most traps because fixed [-2,2]^3 grid insufficient outside class; final audit explicitly checks trap in both search and direct arms. Audit is not policy information.

Newton recurrence constructs integer coefficients a_p from paid observations on successive degree layers, subtracting contributions of earlier coefficients using small binomial table; all scans, arithmetic, reads, writes and checks priced abstractly. Full always learns degree4 before checks. Layered tries degree0..4 in order, reuses previously acquired lattice observations, caches three fixed check outputs, on passing them obtains eight additional paid training/check observations (stops at first failure, escalates on failure; can repeat paid observations in later layer). No guarantee that first accepted degree is true degree outside class. Newton engine evaluates binomial factors at signed inputs with charged recurrence and divmod. Expensive arm charges32 instead of4. Mono variants convert the accepted Newton coefficients to sparse monomial representation via R6 metered Stirling conversion, then evaluate by repeated multiplication. Verification in Newton representation precedes conversion; observer audit checks actual production representation, not an additional paid post-conversion guest verification. Gate buys exact expected output and compares before each publication, refuses mismatches, no recovery from rejected production. It is a strong external oracle, not self-contained verification or useful cheaper independent calculation. No claim of native CIL feasibility; host index tables, grammar, solver and degree bound authored. Model capacity136, exact abstract ledger, external rewards rather than conserved native resource exchange.

| arm | complete | fullCorrect | correct | wrong | nonnegative full | paid | peak |
|---|---:|---:|---:|---:|---:|---:|---:|
|two_inverse|88|36|98468|157|12|3660018|124|
|two_inverse_hybrid|82|54|117741|157|12|5415911|124|
|direct_compact|72|48|85309|108|0|5978050|117|
|newton_full|6|0|23112|51|0|8101509|100|
|newton_layered|30|18|43881|78|0|7254350|100|
|newton_layered_gate|30|18|41526|0|0|7255566|100|
|newton_layered_expensive|11|5|19096|46|0|7999233|100|
|newton_full_mono|61|37|77586|96|0|7952423|117|
|newton_layered_mono|66|42|86095|113|0|5912803|117|
|newton_layered_mono_gate|64|40|82006|0|0|6275098|117|

Complete = reaches horizon and final release paid, including abstentions; fullCorrect requires correct on every offer; nonnegative full additionally requires end credit>=initial. Lower aggregate paid not necessarily better given unequal coverage. All aggregate nets negative. No nonnegative complete+all correct direct/Newton world. Direct Newton production is uneconomic, and expensive divmod worsens it.

## High-credit regime comparison (12 paired worlds, 13824 offers per regime)

| regime | two_inverse paid / correct | compact paid / correct | full_mono paid / correct | layered_mono paid / correct |
|---|---|---|---|---|
|related|290774 / 13824|828354 / 13824|1219690 / 13824|579978 / 13824|
|novel|439430 / 13824|832794 / 13824|1220696 / 13824|693860 / 13824|
|extended|320206 / 0|1092330 / 13824|1391319 / 11037|1373776 / 11336|
|mixed|393218 / 6912|968224 / 13824|1378945 / 13154|1143384 / 13824|
|unsupported|440778 / 6912|660180 / 6912|843030 / 6912|599106 / 6912|
|alias|439430 / 13728|832794 / 13728|1220696 / 13728|693860 / 13728|

Layered monomial production reduces costs vs full monomial on matched related/novel tasks, also vs compact (248376 and138934 saved respectively), but remains more expensive than specialized grammar search. Mixed equal work layered costs175160 more than compact; hybrid929142, all13824 correct. Extended compact completes12/12, layered6/12. Do not compare unequal extended output costs as efficiency. Layered monomial accepted degree histogram among reached non-alias high-credit epochs: d0=10,d1=164,d2=346,d3=90,d4=234 (844 accepted). Distribution conditioned on reached epochs, not all target population. Unsupported: all 96 designated unsupported epochs rejected by compact and layered mono in high-credit cohort; two authored types only.

## Important counterexample: finite validation is not sufficient

On high-credit alias cohort, two_inverse, hybrid, compact, full_mono and layered_mono each publish 96 wrong outputs despite passing training/checks, one per modified epoch. Correct13728, wrong96, all13824 published. Final observer trap audit identifies96 bad accepted models for each; initial grid-only audit identified only two for compact/search. Layered_mono_gate also accepts96 bad models but publishes zero wrong, correct13728, abstains96; paid790532 vs ungated693860 (96672 more = query+comparison on all13824 plus abstain on96, minus publish+feedback on96). Thus verification of every output protects publication under assumed reliable oracle, not model validity. All non-alias high-credit regimes had zero observed wrong outputs. No global guarantee from bounded samples, and no claim of open-ended evolution.

Next: separate model identification from trust and online error recovery. Test paid sparse independent validation and fail-closed publication with feedback-triggered invalidation/quarantine, include arbitrary alias functions, variable observation price and finite liquidity. Need distinguish prevention from detection after publication, and compare exact oracle gate against cheaper independently derived invariants. For induction, retain R5 search and R6 compact as strongest economic references; layered only promising at low degree. Consider cheap degree/representation screening and data/compute co-design rather than tuning dense Newton arithmetic. No native VM run or CI verification this turn. B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r7_hierarchical_newton.mjs
