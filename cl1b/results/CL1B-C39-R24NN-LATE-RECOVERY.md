# R24N-N late-recovery prediction acceptance

Native [run 48086536030](https://github.com/iFrankStudio/cioc/actions/runs/48086536030) at 6b8cf8e0e6342f1af910cde5c10e780fc9c0bfe0: recovering job 147548447814 and persistent job 147548448241 both succeeded. Per mode 36 matched lives, 2304 planned and attempted opportunities, zero stranded/unarrived. The first46 native SALE records per life are exactly identical to M cutoff38 (recovering) and L persistent (1656 rows each); no observed prefix leakage.

| Arm | Persistent hard sales | Persistent world spend | Recovering hard sales | Recovering first acquisition epoch | Recovering world spend | Recovering seller net |
|---:|---:|---:|---:|---:|---:|---:|
|0|0|185465214|0|none|185465056|-22407552|
|1|0|67429712|16|54|102371828|160690908|
|2|0|185464711|0|none|185464929|-22407425|
|3|0|52242686|16|54|87184802|175877934|
|4|0|52242686|16|54|87184802|175877934|
|5|0|51587774|12|57|86512690|152549110|
|6|0|45055734|12|57|83246670|155815130|
|7|0|45055734|16|54|83263858|179798878|
|8|0|39176898|16|54|79997838|183064898|

Four lives per arm, 256 total opportunities, 96 hard; 36 clean hard opportunities in recovering mode. Acquisition on the sixth clean hard opportunity (epoch54) in all four arm7/8 lives, 336 native search markers at acquisition, followed by three correct zero-marker reuses per life at57/60/63. Matches the prospectively registered prediction in M/N protocol. Arm6 first acquisition at57, one clean request later, all four lives. No hard sales in either no-retention control or any persistent arm. Arm8 saves 3,266,020 world credits vs7 in recovering mode with identical 176 sales and increases seller net by the same amount. Persistent arm8 saves 5,878,836 vs7 with 160 identical services and terminal events reduced from40 to4. Full adjusted world saving for arm8: 373,668,266 recovering; 251,960,726 persistent.

This closes the late-recovery opportunity-censoring question for the tested deterministic fixture: cutoff38 failure in M was not evidence of permanent inability. It does not establish recovery under arbitrary environmental change or a new self-generated learning policy. Recovery still depends on externally restored feedback on a replay-visible input; repeated service of the same task is not arbitrary generalization. No B3/B4 promotion. The next R24N-O experiment has already been registered to measure actual replay coverage passively without changing the VM or world rules (run 48087272581); use its evidence before choosing any blind-recovery perturbation.
