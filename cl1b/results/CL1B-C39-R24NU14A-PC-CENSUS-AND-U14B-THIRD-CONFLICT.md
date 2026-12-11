# R24N-U14a interim paid-PC audit and U14b preregistration

2026-12-11 UTC. [U14a run 48787589923](https://github.com/iFrankStudio/cioc/actions/runs/48787589923) at 13ef1c34: both native jobs (sham 149991888811, resume 149991888254) passed their U13 frozen-log equality and accounting checks. Comparison job 149995195686 was still queued at extraction; no final workflow acceptance claimed here. Independently parsed all eight paired post-fork histograms from the full job logs.

## Paid-path localization

Each of eight deterministic matched configurations (not IID) has identical counts:

| Per exposure | Sham | Resume | Delta |
|---|---:|---:|---:|
| Pre-marker world instructions | 2743 | 2743 | 0 |
| Post-marker seller instructions | 35 | 1932531 | 1932496 |
| Post-marker buyer instructions | 14 | 14 | 0 |
| Total world instructions in request | 2792 | 1935288 | 1932496 |

All excess is actor-paid execution, not extra buyer work, transfer or locked inventory. Neither arm issues an additional query or saves a checkpoint in these requests. The extra actor work is distributed over 274 PCs with nonzero count differences. Signed delta in initial-source PC ranges: 0–895 = 1,168,687; 896–934 = 622,822; 935–1905 = 111,078; 1906 onward = 29,909. Sum = 1,932,496. The range 896–934 alone accounts for 32.23% of the excess. PC896–901 each execute 21,433 additional times; PC902–921 each execute 17,694 additional times. Initial graph PC913 and PC925 are PatchNext operations, with 17,694 and 3,739 additional attempts respectively. This is a census indexed by initial PC/op label, not a proof of successful physical mutations, invariant runtime opcode identity, or a causal deletion ablation. Do not suppress these operations based on the histogram alone. The same counts across all eight configurations do not establish independent generalization.

## U11 vs U13 retrospective comparison

Independently parsed native U11 corrupt sham/resume jobs 149928851893 and 149928851895 and U13 sham/resume 149985373631 and 149985373148. All eight within-context comparisons agree.

| Per pair, epoch30 | Old corruption U11 | Current corruption U13 |
|---|---:|---:|
| Replay prefix at conflict | 3 | 1 |
| Request budget | 2000000 | 2000000 |
| Paid estimated cost | 2268958 | 2268958 |
| Sham world cost | 2884 | 2792 |
| Resume world cost | 2003909 | 1935288 |
| Additional fresh queries | 0 | 0 |
| New checkpoint from resume | 1 | 0 |
| Lifetime resume minus sham sales | +1 | 0 |
| Lifetime resume minus sham seller net | +6477386 | -1932496 |
| Lifetime resume minus sham world cost | -477152 | +1932496 |

Thus new external observations are not a necessary condition for productive paid computation: U11 generated a new partial checkpoint without any fresh query. Conversely U13 consumed substantial work without a checkpoint. Identical budget and estimate do not make the two cases equivalent. Conflict position, observed values, stored values and prior world histories covary. A rule to restart after three replay observations is not supported on new cases.

## U14b protocol (implemented, results pending)

[U14b run 48788548970](https://github.com/iFrankStudio/cioc/actions/runs/48788548970), source d9f0572. Move only epoch30 fault input to 9,1,-5 (third replayed input); epoch27 publication remains clean. Compare new equal-paid sham/resume plus a same-world U10 provisional reference to retain all U11 behavior and overhead gates. Compare both policies with their original U11 clean traces before the response fork, and compare old corruption U11 descriptively at matching replay prefix 3. Three new jobs, 108 planned lives and 6912 requests. Fault input and cutoff are observer-only; actor gets no truth, schedule or new resources. Existing audit defaults unchanged, with a narrowly specified epoch30 fault input override.

If U14b fails its expected exposure or pre-fork checks, record the failed design rather than force-match. If it generates a checkpoint and net gain, this challenges the hypothesis that current corruption alone makes re-entry unproductive; if it does not, prefix length alone is insufficient. Even a matching result is not a proof that prefix length is sufficient, because old/current evidence values and earlier history differ. This is a diagnostic environmental intervention, not a new actor policy or unseen heldout validation. No changes to native actor behavior or world kernel beyond temporary environmental instrumentation. U14a formal compare and U14b remain pending at this checkpoint. B3/B4 NOT MET.
