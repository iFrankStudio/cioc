# R24N-J result / R24N-K prospective recovery-horizon experiment

## Verified R24N-J result

Native [run 47972118605](https://github.com/iFrankStudio/cioc/actions/runs/47972118605) at a642041b98ddbbcd5cb7cbc85000c5357024f298: persistent job 147160501258 and recovering job 147160500856 passed; focused run 47972118569 also passed. Each arm has four matched lives (88 planned requests, 40 hard); the following sums compare arms 6 and 7 only. In both modes each arm has 48 correct services, zero hard sales, no unarrived or stranded requests.

| Mode | Arm | Seller net | Full adjusted world saving |
|---|---:|---:|---:|
| persistent | 6 | 15413054 | 46230686 |
| persistent | 7 | 15413054 | 46230686 |
| recovering | 6 | 362206 | 31179838 |
| recovering | 7 | -8103566 | 22714066 |

Recovering arm7 invalidates on the first terminal-history conflict at epoch16 in all four matched lives, whereas arm6 defers once and invalidates at18. Persistent arms are identical on these outcomes; no terminal-history conflict occurs. Recovering arm7 spends 2116443 more world credits per life (8465772 aggregate) with no additional service; the added search is real, not cost-free recovery. Two no-advance lives remain negative. Hard-first no-advance trajectory: arm6 clean restart at20 (1529 markers), restore at21 (ordinal1529, 1224 markers). Arm7 restart at18, restore at20, restore at21 (ordinal2752, 100 fresh markers). Both remain unsolved. This rejects a fixed-22-opportunity economic improvement, not necessarily the possibility of later recovery. Do not promote arm7 as the default. B3/B4 not met.

## R24N-K: prospective matched horizon extension

Keep all eight J arms and four finance/order conditions, both persistent and recovering faults, and the first 22 demands unchanged. Append eight repetitions of [easy0,easy0,hard1] to both streams, yielding 46 requests (18 hard) per life and 1472 planned opportunities per mode. The existing per-customer deposit and settlement rules finance the additional demand normally; no change to initial seller credits, advance, price, reserve, fixed 2M search cap, VM program, feedback, storage, or fault cutoff. More easy work can replenish seller credits, so this is a *recurring-demand recovery* intervention, not a pure time-only treatment. There is no host recovery signal, no free exploration, no automatic new frontier. Persistent mode remains the negative control.

Report first independently verified hard service, suffix hard services and attempts/censoring, full denominator and net/world cost, matched 7 vs 6; also compare prefix trace with J to identify unintended horizon exposure. Distinguish eventual acquisition from cost effectiveness and reuse; positive net alone is insufficient, and a single hard sale is not a general learning breakthrough. If neither arm acquires despite added opportunities, inspect native frontier progression, terminal failures and resource gate before proposing another mechanism. No scientific acceptance before native evidence.
