# C38-R21 native reuse boundary results

NATIVE_CI_OBSERVED. Revised test f411340ee08df5cc2fe4da71abb19f9b7190c13c, run46820413029 job143252433480 success 2026-12-02 05:54 UTC. Frozen protocol 3cf61f062af86ce538a577b6cff1ba08a0675a76, amendment 6ac98fd290d8d49de815891443facae956767a5b. Original run46820276848 job143251985267 failed at 98 vs112 receipts after369 complete rows; 36 stable-affine paired predictions had36 signs correct, max error52, all logged service258/266. Uniform reserve increase30000->100000 selected from independent preflight before reading native outputs. Original partial data not pooled. Revised all864 rows,51936 receipts, no wrong formal outputs, no wrong admitted coefficients, native ledger and private equation checked. Query service258, correct verification266 in every world, independent of input; excludes idle/dispatch and failed verification. Own-step measurement includes polling. Buyer finite budget and artificial padding; reward480. No kernel changes, no independent full native trace replay. 72 subset preflight runs separate. No low-credit comparison.

## Frozen prediction (Q=260)

{"n":72,"sign":72,"mae":20.666666666666668,"max_error":52,"exact":24,"positive":64,"negative":8,"posthoc262_exact":72}

|a|reg|width|horizon|price|schedule|predicted|actual|error|
|---|---|---|---|---|---|---|---|---|
|-2|affine|2|2|6|spread|-18|-18|0|
|-2|affine|2|2|6|grouped|-18|-18|0|
|-2|affine|2|2|100|spread|-18|-18|0|
|-2|affine|2|2|100|grouped|-18|-18|0|
|-2|affine|2|56|6|spread|360|360|0|
|-2|affine|2|56|6|grouped|360|360|0|
|-2|affine|2|56|100|spread|360|360|0|
|-2|affine|2|56|100|grouped|360|360|0|
|-2|affine|2|112|6|spread|752|752|0|
|-2|affine|2|112|6|grouped|752|752|0|
|-2|affine|2|112|100|spread|752|752|0|
|-2|affine|2|112|100|grouped|752|752|0|
|-2|affine|7|7|6|spread|1417|1427|10|
|-2|affine|7|7|6|grouped|1417|1427|10|
|-2|affine|7|7|100|spread|1887|1897|10|
|-2|affine|7|7|100|grouped|1887|1897|10|
|-2|affine|7|56|6|spread|1760|1770|10|
|-2|affine|7|56|6|grouped|1760|1770|10|
|-2|affine|7|56|100|spread|2230|2240|10|
|-2|affine|7|56|100|grouped|2230|2240|10|
|-2|affine|7|112|6|spread|2152|2162|10|
|-2|affine|7|112|6|grouped|2152|2162|10|
|-2|affine|7|112|100|spread|2622|2632|10|
|-2|affine|7|112|100|grouped|2622|2632|10|
|-2|affine|28|28|6|spread|7444|7496|52|
|-2|affine|28|28|6|grouped|7444|7496|52|
|-2|affine|28|28|100|spread|9888|9940|52|
|-2|affine|28|28|100|grouped|9888|9940|52|
|-2|affine|28|56|6|spread|7640|7692|52|
|-2|affine|28|56|6|grouped|7640|7692|52|
|-2|affine|28|56|100|spread|10084|10136|52|
|-2|affine|28|56|100|grouped|10084|10136|52|
|-2|affine|28|112|6|spread|8032|8084|52|
|-2|affine|28|112|6|grouped|8032|8084|52|
|-2|affine|28|112|100|spread|10476|10528|52|
|-2|affine|28|112|100|grouped|10476|10528|52|
|2|affine|2|2|6|spread|-18|-18|0|
|2|affine|2|2|6|grouped|-18|-18|0|
|2|affine|2|2|100|spread|-18|-18|0|
|2|affine|2|2|100|grouped|-18|-18|0|
|2|affine|2|56|6|spread|360|360|0|
|2|affine|2|56|6|grouped|360|360|0|
|2|affine|2|56|100|spread|360|360|0|
|2|affine|2|56|100|grouped|360|360|0|
|2|affine|2|112|6|spread|752|752|0|
|2|affine|2|112|6|grouped|752|752|0|
|2|affine|2|112|100|spread|752|752|0|
|2|affine|2|112|100|grouped|752|752|0|
|2|affine|7|7|6|spread|1417|1427|10|
|2|affine|7|7|6|grouped|1417|1427|10|
|2|affine|7|7|100|spread|1887|1897|10|
|2|affine|7|7|100|grouped|1887|1897|10|
|2|affine|7|56|6|spread|1760|1770|10|
|2|affine|7|56|6|grouped|1760|1770|10|
|2|affine|7|56|100|spread|2230|2240|10|
|2|affine|7|56|100|grouped|2230|2240|10|
|2|affine|7|112|6|spread|2152|2162|10|
|2|affine|7|112|6|grouped|2152|2162|10|
|2|affine|7|112|100|spread|2622|2632|10|
|2|affine|7|112|100|grouped|2622|2632|10|
|2|affine|28|28|6|spread|7444|7496|52|
|2|affine|28|28|6|grouped|7444|7496|52|
|2|affine|28|28|100|spread|9888|9940|52|
|2|affine|28|28|100|grouped|9888|9940|52|
|2|affine|28|56|6|spread|7640|7692|52|
|2|affine|28|56|6|grouped|7640|7692|52|
|2|affine|28|56|100|spread|10084|10136|52|
|2|affine|28|56|100|grouped|10084|10136|52|
|2|affine|28|112|6|spread|8032|8084|52|
|2|affine|28|112|6|grouped|8032|8084|52|
|2|affine|28|112|100|spread|10476|10528|52|
|2|affine|28|112|100|grouped|10476|10528|52|

Post-hoc observation: using Q262 rather than260 would account for 2*(W-2) error in 72/72 pairs; this is descriptive, not a new preregistered prediction. No universal critical threshold: formula applies only exact affine stable, matched implementations, same tariff/protocol and complete exposure, D=W in this design. For W=D=2, formula 7N-32, predicts positive at N>=5; N2 and N56/112 tested, N5 not tested. No claim about guest acquiring formula.

## Aggregate

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|216|216|0|12984|14723208|7361712|12984|0|-1817544|129|16|0|0|4048|
|memo|216|216|114|12984|10657512|5328864|3808|1144|701632|233|72|0|0|4048|
|table_repair|216|216|166|12984|9946848|4973532|2076|1644|1148760|221|48|0|0|4048|
|cheap_cool|216|216|152|12984|10021264|5010740|2852|852|1070424|410|57|392|392|4048|

## By regime

### affine

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|72|72|0|4328|4907736|2453904|4328|0|-605848|129|16|0|0|888|
|memo|72|72|44|4328|3126936|1563504|888|0|466872|233|72|0|0|888|
|table_repair|72|72|64|4328|2700760|1350416|144|0|719392|221|48|0|0|888|
|cheap_cool|72|72|64|4328|2660264|1330168|144|0|739640|403|50|0|0|888|

### slow

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|72|72|0|4328|4907736|2453904|4328|0|-605848|129|16|0|0|1040|
|memo|72|72|40|4328|3296568|1648320|1040|152|374000|233|72|0|0|1040|
|table_repair|72|72|64|4328|2952088|1476080|368|224|581856|221|48|0|0|1040|
|cheap_cool|72|72|64|4328|2764864|1382468|268|44|680768|410|57|20|20|1040|

### fast

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|72|72|0|4328|4907736|2453904|4328|0|-605848|129|16|0|0|2120|
|memo|72|72|30|4328|4234008|2117040|1880|992|-139240|233|72|0|0|2120|
|table_repair|72|72|38|4328|4294000|2147036|1564|1420|-152488|221|48|0|0|2120|
|cheap_cool|72|72|24|4328|4596136|2298104|2440|808|-349984|410|57|372|372|2120|

## By schedule

### spread

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|108|108|0|6492|7361604|3680856|6492|0|-908772|129|16|0|0|2612|
|memo|108|108|48|6492|5851044|2925576|2372|1040|64868|233|72|0|0|2612|
|table_repair|108|108|76|6492|5433444|2716776|1448|1232|322640|221|48|0|0|2612|
|cheap_cool|108|108|68|6492|5238364|2619236|1728|504|405340|410|57|252|252|2612|

### grouped

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|108|108|0|6492|7361604|3680856|6492|0|-908772|129|16|0|0|1436|
|memo|108|108|66|6492|4806468|2403288|1436|104|636764|233|72|0|0|1436|
|table_repair|108|108|90|6492|4513404|2256756|628|412|826120|221|48|0|0|1436|
|cheap_cool|108|108|84|6492|4782900|2391504|1124|348|665084|410|57|140|140|1436|

## Regime x schedule

### affine / spread

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|36|36|0|2164|2453868|1226952|2164|0|-302924|129|16|0|0|444|
|memo|36|36|22|2164|1563468|781752|444|0|233436|233|72|0|0|444|
|table_repair|36|36|32|2164|1350380|675208|72|0|359696|221|48|0|0|444|
|cheap_cool|36|36|32|2164|1330132|665084|72|0|369820|403|50|0|0|444|

### affine / grouped

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|36|36|0|2164|2453868|1226952|2164|0|-302924|129|16|0|0|444|
|memo|36|36|22|2164|1563468|781752|444|0|233436|233|72|0|0|444|
|table_repair|36|36|32|2164|1350380|675208|72|0|359696|221|48|0|0|444|
|cheap_cool|36|36|32|2164|1330132|665084|72|0|369820|403|50|0|0|444|

### slow / spread

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|36|36|0|2164|2453868|1226952|2164|0|-302924|129|16|0|0|592|
|memo|36|36|18|2164|1728636|864336|592|148|143008|233|72|0|0|592|
|table_repair|36|36|32|2164|1516436|758236|220|148|268824|221|48|0|0|592|
|cheap_cool|36|36|32|2164|1389596|694816|144|24|336272|410|57|12|12|592|

### slow / grouped

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|36|36|0|2164|2453868|1226952|2164|0|-302924|129|16|0|0|448|
|memo|36|36|22|2164|1567932|783984|448|4|230992|233|72|0|0|448|
|table_repair|36|36|32|2164|1435652|717844|148|76|313032|221|48|0|0|448|
|cheap_cool|36|36|32|2164|1375268|687652|124|20|344496|410|57|8|8|448|

### fast / spread

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|36|36|0|2164|2453868|1226952|2164|0|-302924|129|16|0|0|1576|
|memo|36|36|8|2164|2558940|1279488|1336|892|-311576|233|72|0|0|1576|
|table_repair|36|36|12|2164|2566628|1283332|1156|1084|-305880|221|48|0|0|1576|
|cheap_cool|36|36|4|2164|2518636|1259336|1512|480|-300752|410|57|240|240|1576|

### fast / grouped

|arm|worlds|complete|strict|receipts|steps|own_steps|probes|rejected|net|peak|data|diag|rebuilds|distinct|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|36|36|0|2164|2453868|1226952|2164|0|-302924|129|16|0|0|544|
|memo|36|36|22|2164|1675068|837552|544|100|172336|233|72|0|0|544|
|table_repair|36|36|26|2164|1727372|863704|408|336|153392|221|48|0|0|544|
|cheap_cool|36|36|20|2164|2077500|1038768|928|328|-49232|410|57|132|132|544|

Pairwise eager wins/ties/losses (216 worlds): {"direct":{"win":168,"tie":0,"lose":48},"memo":{"win":144,"tie":0,"lose":72},"table_repair":{"win":174,"tie":0,"lose":42}}. Eager vs memo per regime/schedule: {"affine / spread":{"win":32,"tie":0,"lose":4},"affine / grouped":{"win":32,"tie":0,"lose":4},"slow / spread":{"win":28,"tie":0,"lose":8},"slow / grouped":{"win":32,"tie":0,"lose":4},"fast / spread":{"win":14,"tie":0,"lose":22},"fast / grouped":{"win":6,"tie":0,"lose":30}}. Fully crossed group net sums two slopes, distinct column is mean sum of distinct input keys per stable segment.

|reg|width|horizon|price|schedule|phase distinct|direct|memo|table_repair|cheap_cool|
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|
|affine|2|2|6|spread|2|-370|-450|-488|-486|
|affine|2|2|6|grouped|2|-370|-450|-488|-486|
|affine|2|2|100|spread|2|-746|-826|-864|-862|
|affine|2|2|100|grouped|2|-746|-826|-864|-862|
|affine|2|56|6|spread|2|-10414|18666|18844|19386|
|affine|2|56|6|grouped|2|-10414|18666|18844|19386|
|affine|2|56|100|spread|2|-20942|18290|18468|19010|
|affine|2|56|100|grouped|2|-20942|18290|18468|19010|
|affine|2|112|6|spread|2|-20830|38490|38892|39994|
|affine|2|112|6|grouped|2|-20830|38490|38892|39994|
|affine|2|112|100|spread|2|-41886|38114|38516|39618|
|affine|2|112|100|grouped|2|-41886|38114|38516|39618|
|affine|7|7|6|spread|7|-1300|-1580|1232|1274|
|affine|7|7|6|grouped|7|-1300|-1580|1232|1274|
|affine|7|7|100|spread|7|-2616|-2896|856|898|
|affine|7|7|100|grouped|7|-2616|-2896|856|898|
|affine|7|56|6|spread|7|-10414|15766|18774|19306|
|affine|7|56|6|grouped|7|-10414|15766|18774|19306|
|affine|7|56|100|spread|7|-20942|14450|18398|18930|
|affine|7|56|100|grouped|7|-20942|14450|18398|18930|
|affine|7|112|6|spread|7|-20830|35590|38822|39914|
|affine|7|112|6|grouped|7|-20830|35590|38822|39914|
|affine|7|112|100|spread|7|-41886|34274|38446|39538|
|affine|7|112|100|grouped|7|-41886|34274|38446|39538|
|affine|28|28|6|spread|28|-5206|-6326|8456|8666|
|affine|28|28|6|grouped|28|-5206|-6326|8456|8666|
|affine|28|28|100|spread|28|-10470|-11590|8080|8290|
|affine|28|28|100|grouped|28|-10470|-11590|8080|8290|
|affine|28|56|6|spread|28|-10414|3586|18480|18970|
|affine|28|56|6|grouped|28|-10414|3586|18480|18970|
|affine|28|56|100|spread|28|-20942|-1678|18104|18594|
|affine|28|56|100|grouped|28|-20942|-1678|18104|18594|
|affine|28|112|6|spread|28|-20830|23410|38528|39578|
|affine|28|112|6|grouped|28|-20830|23410|38528|39578|
|affine|28|112|100|spread|28|-41886|18146|38152|39202|
|affine|28|112|100|grouped|28|-41886|18146|38152|39202|
|slow|2|2|6|spread|2|-370|-450|-488|-486|
|slow|2|2|6|grouped|2|-370|-450|-488|-486|
|slow|2|2|100|spread|2|-746|-826|-864|-862|
|slow|2|2|100|grouped|2|-746|-826|-864|-862|
|slow|2|56|6|spread|2|-10414|18666|18844|19386|
|slow|2|56|6|grouped|2|-10414|18666|18844|19386|
|slow|2|56|100|spread|2|-20942|18290|18468|19010|
|slow|2|56|100|grouped|2|-20942|18290|18468|19010|
|slow|2|112|6|spread|4|-20830|36234|36624|35194|
|slow|2|112|6|grouped|2|-20830|38490|37758|38836|
|slow|2|112|100|spread|4|-41886|35482|35872|33690|
|slow|2|112|100|grouped|2|-41886|38114|37194|38272|
|slow|7|7|6|spread|7|-1300|-1580|1232|1274|
|slow|7|7|6|grouped|7|-1300|-1580|1232|1274|
|slow|7|7|100|spread|7|-2616|-2896|856|898|
|slow|7|7|100|grouped|7|-2616|-2896|856|898|
|slow|7|56|6|spread|7|-10414|15766|18774|19306|
|slow|7|56|6|grouped|7|-10414|15766|18774|19306|
|slow|7|56|100|spread|7|-20942|14450|18398|18930|
|slow|7|56|100|grouped|7|-20942|14450|18398|18930|
|slow|7|112|6|spread|14|-20830|27694|30884|35004|
|slow|7|112|6|grouped|8|-20830|34462|34286|35004|
|slow|7|112|100|spread|14|-41886|25062|29192|33500|
|slow|7|112|100|grouped|8|-41886|32958|33158|33500|
|slow|28|28|6|spread|28|-5206|-6326|8456|8666|
|slow|28|28|6|grouped|28|-5206|-6326|8456|8666|
|slow|28|28|100|spread|28|-10470|-11590|8080|8290|
|slow|28|28|100|grouped|28|-10470|-11590|8080|8290|
|slow|28|56|6|spread|28|-10414|3586|18480|18970|
|slow|28|56|6|grouped|28|-10414|3586|18480|18970|
|slow|28|56|100|spread|28|-20942|-1678|18104|18594|
|slow|28|56|100|grouped|28|-20942|-1678|18104|18594|
|slow|28|112|6|spread|56|-20830|-8174|6776|34206|
|slow|28|112|6|grouped|28|-20830|23410|22652|34206|
|slow|28|112|100|spread|56|-41886|-18702|1136|32702|
|slow|28|112|100|grouped|28|-41886|18146|19644|32702|
|fast|2|2|6|spread|2|-370|-450|-488|-486|
|fast|2|2|6|grouped|2|-370|-450|-488|-486|
|fast|2|2|100|spread|2|-746|-826|-864|-862|
|fast|2|2|100|grouped|2|-746|-826|-864|-862|
|fast|2|56|6|spread|14|-10414|5130|5236|-9374|
|fast|2|56|6|grouped|8|-10414|11898|12040|9978|
|fast|2|56|100|spread|14|-20942|2498|2604|-16518|
|fast|2|56|100|grouped|8|-20942|10394|10536|7722|
|fast|2|112|6|spread|28|-20830|9162|9408|-22326|
|fast|2|112|6|grouped|14|-20830|24954|24150|22536|
|fast|2|112|100|spread|28|-41886|3898|4144|-37366|
|fast|2|112|100|grouped|14|-41886|22322|21330|18964|
|fast|7|7|6|spread|7|-1300|-1580|1232|1274|
|fast|7|7|6|grouped|7|-1300|-1580|1232|1274|
|fast|7|7|100|spread|7|-2616|-2896|856|898|
|fast|7|7|100|grouped|7|-2616|-2896|856|898|
|fast|7|56|6|spread|49|-10414|-31610|-28854|-10074|
|fast|7|56|6|grouped|7|-10414|15766|14238|4616|
|fast|7|56|100|spread|49|-20942|-40822|-37126|-17218|
|fast|7|56|100|grouped|7|-20942|14450|13110|856|
|fast|7|112|6|spread|98|-20830|-67058|-64372|-23756|
|fast|7|112|6|grouped|14|-20830|27694|26348|9376|
|fast|7|112|100|spread|98|-41886|-85482|-81856|-38796|
|fast|7|112|100|grouped|14|-41886|25062|23904|2044|
|fast|28|28|6|spread|28|-5206|-6326|-9688|-7326|
|fast|28|28|6|grouped|28|-5206|-6326|-9688|-7326|
|fast|28|28|100|spread|28|-10470|-11590|-13072|-11086|
|fast|28|28|100|grouped|28|-10470|-11590|-13072|-11086|
|fast|28|56|6|spread|56|-10414|-9950|-13272|-13014|
|fast|28|56|6|grouped|28|-10414|3586|336|-13014|
|fast|28|56|100|spread|56|-20942|-17470|-18912|-20158|
|fast|28|56|100|grouped|28|-20942|-1678|-3048|-20158|
|fast|28|112|6|spread|112|-20830|-21710|-24976|-29762|
|fast|28|112|6|grouped|28|-20830|23410|18116|-29762|
|fast|28|112|100|spread|112|-41886|-34494|-35880|-44802|
|fast|28|112|100|grouped|28|-41886|18146|14356|-44802|

Workload grouping preserves total distinct support and multiplicity but changes exposure per regime segment. This demonstrates why repeated tasks and full-horizon support alone cannot predict learning value in a changing environment. D_phase not equal actual miss count; some old values remain valid or are not revisited. No causal effect attributed to a single factor beyond matched schedules. Eager learning implementation and exact memo differ in hit overhead as well as knowledge content. Future: isolate prospective choice using bounded observed distinct-key demand and inexpensive one-time paid model creation versus memo, validate on new unseen schedule patterns and noisy/out-of-family cases, avoid more continuous metrology. Historical observer regression unresolved; B3/B4 NOT_MET.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46820413029/job/143252433480
Original incomplete: https://github.com/iFrankStudio/cioc/actions/runs/46820276848/job/143251985267
