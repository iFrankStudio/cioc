# C39-R24 follow-up — paid admission and recoverable cold start

Status: **prospective design only; native execution BLOCKED pending refactor closeout**. Audit of the frozen main source `2bb9afb962dad7b9220ba6671b8e60b32cbeab24`. Do not change VM rules or launch experiments on the format candidate. B3/B4 NOT MET.

## Avoid repeating existing experiments

Audit source: `cl0/crates/world/tests/c39_multislot/r24{a..k}.rs`. The following are historical results/limitations recorded in those source headers, not new measurements.

| Study | Existing mechanism | Implication |
| --- | --- | --- |
| a/b | fixed and receipt-activated reserves | premature reserves reduced service; receipt activation did not beat no reserve |
| c/d | unpaid pretraining removed; bounded search and balance-triggered escalation | hard-first at 6M exhausted; a fixed cap does not guarantee a total-cost floor |
| e/f | failed-signature memory, larger retry, 40-request demand | memory helped on designed streams; already tests delayed retries and eventual acquisition |
| g/h | indefinite refusal vs retry, transient/persistent demand and count threshold | cheaper refusal sometimes wins; count threshold is not general ROI inference |
| i/j | reward sensitivity, accumulated announced offers | quoted demand is not spendable credit; neither value nor count alone establishes return |
| k | actual paid advance, hard-first 6M seller endowment | 0M/2M exhausted before first sale, 5M enabled first hard sale but not subsequent service; easy-first 16/16 |

Thus another reserve threshold, failure counter, reward sweep or advance sweep alone is not a scientifically discriminating next study.

## Preflight: distinguish solvency from adaptation

For each request, record seller balance before decision, actual native debit of admission, recognition, search, verification and settlement, realized advance and subsequent payment. With seller starting balance B, received advance A, decision cost D, remaining pre-settlement expenditure C, post-verification payment P, reserve R, the necessary accounting condition for nonexhausting completion is B + A - D - C >= R; after completion B_next = B + A - D - C + P (assuming no other seller transfer). Check the event ledger rather than using total promised price as available liquidity. If transfers are interleaved, verify every prefix, not only the terminal balance. A profitable completed transaction can still be infeasible before settlement. R is a declared working reserve, not a new world law.

Before authoring another native policy, replay the existing R24k exact metrics and inspect the post-first-sale balance and the next request's debit path. Separate recognition/replay, cold search, wake and settlement failures. A structurally insolvent hard-first stream cannot be solved by learning a better threshold alone. Do not choose a convenient larger advance or initial balance after seeing outcomes. If the recorded trace does not contain the necessary accounting fields, instrument the observer or existing event ledger without changing native decisions and run the same frozen conditions first.

## Candidate follow-up after engineering acceptance

Question: does within-life revision of an admission-cost estimate from **paid, actually observed** expenditure improve continued valid service under a matched resource flux, beyond the already implemented scripted retry and quote gates?

1. First engineering pilot on known R24 workloads: verify native metering and an explicit defer/refuse terminal response that frees the cooperative customer according to the existing wake/settlement protocol. Report refusal separately from service; no host restore, transfer or simulated service counts. Do not silently claim a cooperative protocol supplies robust refunds.
2. Use the existing single paid actor and graph/cell primitives. Establish whether retained observed costs can inform a paid admission decision, with no task-ID oracle, future demand, guaranteed payment, free lookup or host-selected policy. Any externally authored estimator or policy menu is a positive engineering control, not endogenous invention.
3. Matched arms: frozen existing policy (R24e/f retry where compatible), no revision of an initially identical estimate, paid within-life revision, and retention ablation with identical decision opportunities. Equal initial compute/storage, grammar, buyer budgets, offers and advance rule; report all control costs. If an arm must be given privileged information or extra credit, stop and redesign.
4. Only after passing the pilot, freeze code, parameter choices, training schedule, exact acceptance thresholds, and a prospective holdout generation rule. Evaluate new demand orders in matched worlds, with horizon and denominator declared before execution. Include feasible and structurally infeasible orders; do not filter worlds on observed survival or successful sales. Preserve held-out outcomes even if unfavorable.
5. Score both persistence and valid service across multiple declared windows, independently reproduce resource and event provenance, count exhaustion and unmet/unarrived demand, distinguish observed from imputed fallback, and separately report realized seller and system cost. Improvements in only the seller balance through refusal or buyer transfers are not sufficient. A gain disappearing under prospective holdout or at matched opportunity is a negative finding.

No B3 claim from a hand-authored estimator; any stronger inference requires native retention and causal adaptation evidence under the accepted gate. No new B4 claim.

## Engineering prerequisite snapshot (2026-12-06 UTC)

Candidate `29456a7de172249a841c11e4f3cd424fb75781d8`, [run 47640100043](https://github.com/iFrankStudio/cioc/actions/runs/47640100043): strict lint and exact-candidate format/provenance checks passed; focused replay completed with 104 selected native targets and zero observer failures (focused job 146052352478). Eleven of thirteen workspace shards completed success at inspection; shards 1 and 7 still in progress. Study122 dedicated run 47640099975 passed. This is an intermediate observation, not full acceptance. Confirm complete workspace/dedicated scope and R24k exact metric comparison, preserve failure evidence, and promote only after closeout gates in [checkpoint](../results/2026-12-06-refactor-closeout-checkpoint.md) are satisfied. This planning note does not authorize research execution before that gate.
