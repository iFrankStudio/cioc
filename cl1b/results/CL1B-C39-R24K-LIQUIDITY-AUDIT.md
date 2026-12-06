# C39-R24k frozen per-request liquidity audit

Status: **observed log reconstruction, not a new native experiment**. Original source 047b6e8521cb8567695ef48cb6abe14d67801261, run 47528534028 job 145700362912; exact refactor candidate replay run 47646107339 job 146071297901. All 28 metric records match. The accompanying [ledger](CL1B-C39-R24K-LIQUIDITY-AUDIT.json) retains raw metric records and all 20 attempted-request rows across four lives.

## Exact accounting

For completed sales, seller debit = opening balance + actual advance + verified final payment - ending balance; includes the one-credit native wake transfer. Buyer charged instructions = reported buyer cost - actual payment + wake credit. World charged steps = seller debit - wake transfer + buyer charged instructions. For the three censored requests, wake=0; reconstruct from remaining lifetime sums. All 20 rows satisfy world accounting, all four lifetime sums reconcile, and attempted + unarrived = 16 in each life. Transfers are not burned world compute.

| Case | Epoch | Opening | Actual incoming | Seller debit | Closing |
|---|---:|---:|---:|---:|---:|
| easy-first, zero advance | 0 | 6,000,000 | 1,000,000 | 1,851,770 | 5,148,230 |
| hard-first, zero advance | 0 | 6,000,000 | 0 | 6,000,000 | 0 |
| hard-first, 2M advance | 0 | 6,000,000 | 2,000,000 | 8,000,000 | 0 |
| hard-first, 5M advance | 0 | 6,000,000 | 6,000,000 | 10,176,745 | 1,823,255 |
| hard-first, 5M advance | 1 | 1,823,255 | 0 | 1,823,255 | 0 |

The next easy request's opening balance is 28,515 below the measured *whole-request seller debit* of the first easy request in the easy-first reference. This is not an exact pre-settlement funding gap: ordering/history can change work, and the reference debit includes post-payment instructions. The independent cold solver cost 1,833,055 is also not a complete seller debit. Neither number is a native estimate or a justified admission threshold.

Hard-first exhaustion is observed before terminal status publication (`status=None`); the customer had parked its credits and receives no wake. The existing runner logs only per-request aggregates. These cannot identify the exact last PC, pre-payment minimum balance, or phase-specific costs. A further observer-only replay should record event-derived prefix balances and phase markers (entry PC496, native search, cell65 terminal publication, PC2188 wake, customer transfer, acknowledgement return PC496). Use the same four frozen lives, no change to native code, budgets, offers, demand or timing; explicitly distinguish a phase marker from an independently validated phase classification. Require the 28 original records to remain identical, and do not treat a refusal or an imputed fallback as a service. Only then choose the next pilot.

B3/B4 NOT MET.
