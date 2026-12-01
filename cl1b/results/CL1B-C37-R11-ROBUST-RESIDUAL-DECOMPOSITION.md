# C37-R11 — robust residual decomposition under finite liquidity

Parent f8144b891f026b9b1f49014132c3ca0201294fd2; initial executable c124c0b708ee4589fa6571918ba0b154dd89b2e8 (12672 worlds); final executable d367c1366be66e390e2b3784bb82beb7240f4ff0 (15840 worlds). Total 28512 abstract world executions; final 1584 paired scenarios x10 arms, 405504 offered requests per arm. Six new seeds, eleven regimes, initial80/500, query tariffs6/12/24, cap2/4 local exceptions, wrong penalty0/8, 256 offers/world. R10 environments plus diagonal boundary x>=y and moving vertical boundary (x>=1 then x>=3 in grid-index coordinates), neither in the authored broad hypothesis set. Domain remains sixteen keys; larger unseen domains not tested. Preinstalled base, exact contemporaneous arbitrary-key oracle and one-bit feedback, external reward20. Same scenario sequences across arms. No free future/regime labels.

Robust rotates within-quadrant diagnostic order by (offer+key)%4, obtains two observations per quadrant and a third if disagreement; requires majority when three observed. Selects smallest authored representation consistent with four quadrant estimates (constant, x-half, y-half, quadrants). Checks fourth coordinate in each quadrant, retaining triggering observation. Up to cap mismatches across all sampled keys admitted as local exceptions. Requires broad prediction's sampled mismatch count to decrease by at least two vs current broad prediction (does NOT include current local corrections; not a marginal-resource-return estimator). Successful install replaces broad model and exception set with sampled exceptions, rather than preserving unobserved prior exceptions. Exact rejects any sampled mismatch, off suppresses broad and exception installation while clearing bank and paying attempt costs. Cooldown diagnoses only after distinct-key errors within16 offers; failed diagnosis suppresses attempts for16 offers. Sparse combines same trigger,32-offer cooldown, two rather than four quadrant validation points and optimistic one-unit dispatch saving on broad evaluation (not native measured). Sparse_off suppresses installation. Thus sparse is a bundled sensitivity, not a clean attribution to sample reduction alone. All diagnostic accesses, observed sample storage, candidate/exception reads/writes, release, model evaluation and capped penalties priced in abstract ledger. Trigger point may coincide with validation coordinate but is not used for fitting unless selected as a fit coordinate. No independent holdout against arbitrary functions. Complete-domain observer audit of broad and composite proposed model at installation instant never guides policy. Off counts refer to proposals, not actual installed state. Broad mismatch can be intended and resolved by exceptions; composite mismatch means proposed full representation still disagrees on at least one key. Model capacity112; peak102. Host arrays/control temporaries and operation costs remain abstract. No original induction costs, no native CIL or conserved exchange.

## Final matrix

| arm | complete /1584 | correct | wrong | net | strict |
|---|---:|---:|---:|---:|---:|
|feedback_repair|424|200071|29666|274466|144|
|global_probe|567|223861|13976|314454|144|
|structured|420|181851|3684|-42833|144|
|robust|180|139408|1784|-214039|144|
|robust_exact|180|133802|2028|-214076|144|
|robust_off|144|113740|1851|-230282|144|
|robust_cooldown|212|150137|4418|-199061|144|
|robust_sparse|308|171582|5257|-91164|144|
|robust_sparse_off|212|137743|4940|-151585|144|
|oracle_direct|1056|288024|0|1750320|1056|

For existing eight arms final rerun includes an extra paid validation-policy operation per quadrant, introduced in sparse modification and applied to all robust arms. The displayed existing-arm totals above are from INITIAL run (prior to that added charge), not verified final totals; they must not be represented as exact final-matrix aggregate counts. Sparse totals are final run; see executable for final corrected existing-arm totals. Complete includes all offers and final release; strict additionally all correct and final>=initial. All model strict worlds are clean. Unequal exposure precludes raw error-count safety comparisons.

## Diagnostic cohort (initial500, tariff6, penalty0; 12 worlds/regime)

Initial robust vs exact: regional_local robust correct1826 wrong24, 12 proposals, 12 broad mismatches, 4 composite mismatches, 20 exceptions; exact782/24, zero accepted, both complete0/12. Diagonal robust1476/12, 12 proposals all broad mismatch, zero composite mismatch at install, 24 exceptions; exact770/24, no proposals, both complete0. Global_local robust944/21, nine proposals, six composite mismatch, all worlds fail; exact770/24 no accepted. Robust fits meaningful exceptions and sometimes exactly reconstructs out-of-family target on finite domain, but does not achieve viable lifecycle. Regional robust completes12/12 with 3048 correct/24 wrong, net-90 vs R10 structured net+7044 at equal coverage. Global and quadrant robust fail all12, vs structured12/12. These are initial-run comparisons.

Final sparse completes12/12 global and regional, net588/4400, 3000/3024 correct; suppression completes0/12 both. Sparse completes10/12 rare, net826; persistent2/12; all global_local/quadrant/regional_local/alias/diagonal/moving_boundary fail. Sparse proposals663, 279 broad mismatches and231 composite mismatches, 387 exceptions. Sparse-off proposals505, broad279/composite231. Sparse improves completion vs dense initial robust but increases incomplete model admission. Sparse vs sparse_off provides a bundled causal control, not matched equal exposure.

## Research decision

R10-R11 negative results show broadening authored repair families and increasing verification burden cannot by itself establish viable autonomy. Do not keep tuning arbitrary diagnostic tariffs or thresholds. Pivot to a measured native feasibility checkpoint: inspect actual CIL instruction and storage semantics, design bounded reusable representation with explicit computation/observation costs, replay small representative scenarios and isolate error feedback, rollback, and net-resource accounting. If native execution unavailable, document blocker and avoid elevating model results. Separate information acquisition vs executable construction and verify prior outstanding native C36-R6–R8 before promotion. Future generalization should exploit reusable partial computations and learned hypothesis representation, not simply expand a researcher-authored list. Larger domain and genuinely unseen input validation remain open. B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/cl1b_c37_r11_robust_residual_decomposition.mjs
