# C38-R25e — sparse and reversed demand boundary

Parent 242f7a9c18782ec94205aa1deae716abe26416df. SUBSET_PREFLIGHT_OBSERVED / NATIVE_PENDING. No actor or kernel changes: exact four R25d corrected producer graphs and buyer reused, frozen source above. Only schedule distribution changes. Keep all R25d regimes, width7/28, slope±2, price6/100, horizon84, reward480, initial100000, buyer300000, strict capacity640. Six schedules: stride2, stride3, reverse (descending adjacent), reverse2, alternating full traversals, sparse_burst (repeat each stride2 key thrice). 288 paired scenarios x4 = 1152 worlds. No adaptation of schedules by host policy beyond fixed exogenous demand. All verified output, budget, anchor key, graph and query assertions retained. Subset preflight is not native CI; fixed arithmetic caps and no fresh matched control. This is a deliberately enriched stress grid, not a population-weighted estimate or evidence for an autonomous gate.

|schedule|R24 net|R25d net|table net|off net|R24 strict|R25d strict|
|---|---:|---:|---:|---:|---:|---:|
|stride2|87304|237220|85856|114228|34|32|
|stride3|175960|285974|171536|197156|36|36|
|reverse|-37644|143544|-35704|-63986|24|28|
|reverse2|87312|234532|85864|110992|34|32|
|alternating|131536|158128|10960|3924|28|28|
|sparse_burst|352940|282900|343808|263208|38|32|

Subset totals: {"table_repair":{"net":662320,"strict":190,"probes":6140,"attempt":0,"diag":0,"rebuild":0,"bad":0,"failed":0,"domain_bad":0,"peak":221,"own":10624420},"experience":{"net":797408,"strict":194,"probes":5940,"attempt":0,"diag":112,"rebuild":88,"bad":0,"failed":16,"domain_bad":4,"peak":416,"own":10499932},"experience_arbitrary":{"net":1342298,"strict":188,"probes":4626,"attempt":912,"diag":858,"rebuild":704,"bad":0,"failed":130,"domain_bad":24,"peak":636,"own":10024684},"experience_arbitrary_off":{"net":625522,"strict":188,"probes":5778,"attempt":1144,"diag":1050,"rebuild":496,"bad":0,"failed":134,"domain_bad":24,"peak":636,"own":10680404}}. Do not select by regime oracle; only consider bounded observable trigger (rejected keys' direction/spacing, measured income, actual credits) after targeted native results. R25d graph remains near 640 capacity even when arithmetic inactive; skipping a path is not reclaiming code space. No implementation of on-demand graph creation, no low-credit proof. B3/B4 NOT_MET.

Reproduce: cd cl0 && cargo test --locked -p cl0-world --test cl1b_c38_r25e_native_sparse_demand -- --nocapture
