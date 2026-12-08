# R24N-L terminal latch result / R24N-M recovery timing protocol

## Verified native result

Run [48076775497](https://github.com/iFrankStudio/cioc/actions/runs/48076775497) at 52f2c5a49f8b011b8718eaf69b552e63bbf809ff, persistent job 147513746161 and recovering job 147513745370 passed. Focused run 48076776003 passed. Per mode 36 lives, 1656 planned/attempted opportunities; zero stranded or unarrived. Four matched lives per arm, 184 opportunities (72 hard). All original arms reproduce K aggregate metrics.

| Mode | Arm | Sales | Hard sales | Terminal events | Pauses | Terminal conflicts | World spent | Seller net | Full adjusted world saving |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| persistent | 7 |112|0|28|28|0|42719610|76321742|160431374|
| persistent | 8 |112|0|4|52|0|38800386|80240966|164350598|
| recovering | 7 |140|28|4|4|4|79668762|207379142|407907062|
| recovering | 8 |140|28|4|4|4|79668762|207379142|407907062|

At unchanged service, sticky latch saves 3,919,224 paid world credits (9.1743% of arm7 world spend) across four persistent lives. Eliminates 24 terminal re-executions; not all revalidation costs. In recovering lives both arms first solve at epoch27, including the two no-advance lives, and each subsequently reuses six times. Every life still receives fresh training/replay before any pause. No claim that matching finite replay proves all feedback is unchanged. Retain arm8 as candidate for this specific fault model; no universal dominance or B3/B4 acceptance.

## R24N-M prospective matched timing sensitivity

L only tested recovery at epoch16, shortly after the first terminal event at12 and pause14. Vary only the environment's exclusive fault cutoff (epochs10,22,30,38). Preserve L's 46-demand streams, feedback perturbation magnitude/input, all nine arms, four finance/order configurations, fixed budget and storage. Epoch16 and persistent controls already available from L. Four new matrix cells, 144 lives, 6624 planned opportunities; keep each cell separate rather than pooling as independent replicates. No actor access to the cutoff; each experiment uses the same native VM policy. Shared L audit gains a parameter defaulting to16; L's original behavior remains the default and its workflow can regress it.

Recovery at10 probes before the terminal latch is set; at22/30 probes accumulated terminal history; at38 leaves only three clean hard demands (39,42,45), so absence of acquisition is right-censored rather than proof of inability. Record planned, completed and correctly served hard opportunities after recovery, first clean correct sale and number of clean hard opportunities needed, search markers, reserve/credit and full world economics. Compare arm8 vs7 within each timing/finance pair; compare against arm3/4 immediate invalidation and arm0/2 no effective retention. Inspect native trajectories for conflicts and correct reuse, not just totals. No generalization beyond a fixed input/target with observable replay conflict; a later experiment must address recovery that replay cannot detect, possibly bounded periodic retry. No new mechanism is being introduced in M.
