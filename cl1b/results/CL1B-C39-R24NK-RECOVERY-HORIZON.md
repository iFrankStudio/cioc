# R24N-K recovery result / R24N-L terminal-latch pilot

## Verified native result

[Run 48021947526](https://github.com/iFrankStudio/cioc/actions/runs/48021947526) at 177740681a263571118fd30a4200a4cc0219efe0: persistent job 147324941877 and recovering job 147324942398 succeeded. Focused run 48021947397 passed. Per mode, 32 lives and 1472 planned/attempted requests; zero stranded or unarrived. Compared the first 22 request log records per life against J: all 704 rows identical in each mode after normalizing log prefix. No detected horizon leakage in this observable trace. Four matched lives per arm, 184 opportunities of which 72 hard.

| Arm | Persistent hard sales | Persistent net | Persistent world saving | Recovering hard sales | Recovering net | Recovering world saving |
|---:|---:|---:|---:|---:|---:|---:|
|0|0|-22407457|58345767|0|-22407059|58346165|
|1|0|55907376|140017008|23|160893718|340632658|
|2|0|-22407477|58345747|0|-22407829|58345395|
|3|0|71094402|155204034|28|206071014|406598934|
|4|0|71094402|155204034|28|206071014|406598934|
|5|0|71749314|155858946|24|182742190|366638926|
|6|0|76321742|160431374|24|183395394|367292130|
|7|0|76321742|160431374|28|207379142|407907062|

Recovering arms6/7: first hard service at epoch30/27 respectively in all four matched lives (including no advances), zero cache hits and 336 search markers on acquisition; subsequent six/five hard services respectively for arm7/6 reuse the solution with zero markers. Relative to arm6, arm7 saves one hard opportunity before acquisition, adds four correct sales across four lives, increases seller net by 23,983,748 and full adjusted world saving by 40,614,932. This reverses the fixed short-horizon economic result of J. Arm3/4 match arm7 acquisition count, so the history policy is not necessary for recovery; arm7 improves persistent cost versus3/4. Retention ablation arm2 and no-continuation arm0 both fail acquisition under the same recurring demand. This is a bounded, deterministic native recovery and acquisition result, not new search operators, arbitrary problem generalization, self-designed policy, or B3/B4 acceptance. Suffix easy sales replenish credit; recovery is externally enabled by clean feedback, not repair of the faulty source itself.

Persistent arm7: 28 genuine terminal events and 28 pauses across four lives, zero terminal conflicts. Hard-first no-advance life repeatedly restores ordinal3437 and executes 303 markers, alternated with one-marker pauses, despite increasing credit. Thus repeated paid execution on an unchanged terminal frontier remains an identifiable waste.

## R24N-L prospective single-factor intervention

Retain K's 46-request streams, fault modes, four finance/order conditions, and eight controls; add arm8, identical to arm7 except it reads sticky TERMINAL_SEEN rather than consumed TERMINAL at the post-revalidation pause branch. No added state cell, same paid instruction path, no host signal. The pause still consumes TERMINAL; sticky history resets on fresh publication. Full fresh training/feedback revalidation remains mandatory before any pause, and arm8 immediately invalidates a terminal-history feedback conflict like arm7. Never return a solution merely because evidence matches. Nine arms, 36 lives, 1656 planned opportunities per mode. Audit the latch and full service/censoring denominator. Compare arm8 vs7, especially persistent terminal repeats, world spending at matched service, recovering first hard sale, reuse, seller net and adjusted world saving. Revalidation can miss some environmental changes; indefinite pausing can therefore suppress useful retries if replay is insufficient. Do not generalize to permanent quarantine or accept a policy without empirical results; consider a finite periodic retry as a later control.
