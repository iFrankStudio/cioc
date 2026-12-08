# R24N-P native acceptance / R24N-Q recurrent feedback protocol

## R24N-P evidence

Native [run 48092236487](https://github.com/iFrankStudio/cioc/actions/runs/48092236487), source 9ac17ee7053fa50c5d4e796635701e2d6cad8cf2. All four jobs passed the independent correctness checks, lifecycle accounting and exact scheduled-noise audit. Each cell has 36 lives, 2304 completed SALE records, 36 LIFE records, no missing opportunities. Counts below independently aggregated from timestamped SALE, LIFE and QUERY log lines. World cost is summed LIFE world_spent; terminal means terminal_marked, not terminal_conflict. Correct services are sales, not fallback services. Four pre-16 SALE sequences each have 576 records and the same normalized FNV-1a checksum (not a cryptographic or byte-for-byte equality claim).

| Mode | Pattern | Job | Correct sales | Query records |
|---|---|---:|---:|---:|
| persistent | stationary | 147568693951 | 1432 | 1240 |
| persistent | migrating | 147568693494 | 1432 | 1838 |
| recovering | stationary | 147568694075 | 1620 | 2032 |
| recovering | migrating | 147568694141 | 1620 | 2234 |

All 6104 recorded sales were correct. Totals: 144 lives, 9216 completed opportunities and 7344 query records. This is a specific deterministic matched pilot, not population-level inference.

### Per-arm matched aggregation

Each arm has four lives and 48 hard-target opportunities at or after epoch30 in each cell. Entries are stationary/migrating, world cost in exact resource units.

| Arm | Persistent world cost | Recovering world cost | Recovering hard sales after cutoff |
|---|---:|---:|---:|
| 0 | 185465214 / 185470471 | 185464876 / 185464629 | 0 / 0 |
| 1 | 67429712 / 103021599 | 100459652 / 114382095 | 28 / 28 |
| 2 | 185464711 / 185464949 | 185465501 / 185465331 | 0 / 0 |
| 3 | 52242686 / 87834570 | 85272626 / 99195066 | 28 / 28 |
| 4 | 52242686 / 87834570 | 85272626 / 99195066 | 28 / 28 |
| 5 | 51587774 / 84719262 | 84600514 / 96062762 | 24 / 24 |
| 6 | 45055734 / 66854430 | 81987698 / 92950754 | 24 / 24 |
| 7 | 45055734 / 66856010 | 82004886 / 92969318 | 28 / 28 |
| 8 | 39176898 / 49644382 | 80045274 / 90510514 | 28 / 28 |

No hard-target sales in any persistent cell or in any recovering cell before cutoff. In arm8 all four migrating lives show the same sequence: terminal at12, replay conflict at16, terminal at20. B is actually reached: 4 fresh noisy B queries plus 64 replay noisy B queries persistent; 4 fresh plus 16 replay recovering. Terminal replay expands from A to A,B. In recovering mode all four conflict again at30 and first sell hard target at45 (same first-sale epoch as stationary); arm8 delivers 188 correct sales in either pattern. In persistent mode 160 correct sales in either pattern and no hard sale. Arm8 terminal events 4->8 in both modes; pauses 76->64 persistent and 28->16 recovering; conflicts 0->4 and 4->8 respectively. Arm8 recovering cost increases 13.07%; persistent increases 26.72%. Arm8 remains cheaper than arm7 with equal correct sales in each matched cell, including migrating recovering (90,510,514 vs 92,969,318). Arms3/4 equal within each cell; arms5/6 recover later at48 and deliver four fewer hard sales than arms7/8. Arms0/2 do not acquire the hard target by64, so absence of recovery is not evidence of unexposed migration (noisy B was actually queried).

Conclusion: a replay mismatch can trigger a second failed acquisition under migrating corruption, and terminal evidence can be rebuilt and subsequently invalidated. No false acceptance observed. Migration is not recovery; no claim of general reliability, no B3/B4 acceptance and no periodic reset introduced.

## R24N-Q preregistration: recurrence rather than one-way migration

Test whether feedback returning to a previously invalidated value creates another costly failed search, and whether current replay retains sufficient evidence to detect recurrence. Keep all nine arms, four matched finance/order settings, 64 opportunities per life, original resource cap/storage and correctness gate. Factorial: persistent/recovering x migrating/reverting. Migrating repeats P (A until16, B thereafter); reverting has A until16, B at16<=epoch<24, A at/after24. Both remove all corruption at30 only in recovering mode. Same target1 and same +1 perturbation of exactly one input, no actor signal or order dependence. A=(9,1,-6), B=(-9,1,-9). Four cells of 36 lives/2304 opportunities. Code changes only environment fixture and independent coverage audit; no actor modification.

Preregistered predictions: matched trajectories before24 should coincide; arm8's second terminal evidence includes A and B at20 in P, so on its next replay at/after24 recurrence should be observable, with another conflict/restart possible rather than guaranteed recovery. In persistent reverting, no successful hard acquisition is predicted without valid truth-gated solution; any correct acquisition is a legitimate counterexample. Recovering reverting may incur additional cost and/or delay first hard sale relative to P; no specific first-sale epoch claimed. Report exact pre24 normalized SALE equality, actual changed query exposure, which input first differs, terminal/paused/conflict counts, hard sales and first post-cutoff successful epoch per matched life, true correctness and total cost. Distinguish absence of exposure from adaptation. Compare arm8 vs7 and no-effective-retention controls. If expected recurrence is not observed, record negative result before changing policy. B3/B4 remain unaccepted.

Q native results pending; no result is inferred from preregistration.
