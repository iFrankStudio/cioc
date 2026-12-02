# C38-R20 native reuse scale results

NATIVE_CI_OBSERVED. Tested workflow commit 4731d3b8231a20f4d0ebae41a2bd00aa6c1a66b4, test 280c9875042f7b54189a08cd68353b32a64a6c5b. Run46802870720 job143193482147 success 2026-12-02 03:30 UTC. Frozen protocol 3b852cd7546e617225038f9f77089dc25b5a4cc6. All 960 native rows parsed; 92160 offered opportunities, unequal realized exposure. Formal output, ledger, sale constraints and unchanged code assertions passed. All high-credit worlds complete, zero incorrect admitted broad coefficients. 120 separate high-credit instruction-subset preflight worlds at horizon144/price100 passed, not independent full native replay. No kernel changes. Reward360, shared128/total640; not directly comparable with R19 reward or shared capacity. Fixed finite buyer. Strict=full horizon receipts and final producer credits>=initial. Width increases both distinct input support and native evaluation/polling cost; these factors are not orthogonal.

## Aggregate

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|192|176|160|16976|8969568|16992|0|793584|117|16|0|0|0|
|memo|192|150|126|15054|6582684|5368|2664|1872074|221|72|0|0|0|
|table_repair|192|154|128|15224|6635264|4122|3738|1959768|209|48|0|0|0|
|cheap_cool|192|164|160|15808|5920568|3828|1172|2540964|398|57|568|568|0|
|lazy_refit|192|156|144|15152|6747808|3344|1028|1916272|424|82|484|484|0|

## High credit

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|96|96|80|9216|4991584|9216|0|333472|117|16|0|0|0|
|memo|96|96|74|9216|4308576|3488|1920|978560|221|72|0|0|0|
|table_repair|96|96|72|9216|4203344|2680|2488|1074000|209|48|0|0|0|
|cheap_cool|96|96|92|9216|3423664|2064|624|1496488|398|57|312|312|0|
|lazy_refit|96|96|84|9216|4189152|2064|624|1113744|424|82|312|312|0|

## Low credit

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|96|80|80|7760|3977984|7776|0|460112|117|16|0|0|0|
|memo|96|54|52|5838|2274108|1880|744|893514|211|62|0|0|0|
|table_repair|96|58|56|6008|2431920|1442|1250|885768|209|48|0|0|0|
|cheap_cool|96|68|68|6592|2496904|1764|548|1044476|398|57|256|256|0|
|lazy_refit|96|60|60|5936|2558656|1280|404|802528|424|82|172|172|0|

## Equal-exposure high-credit by regime

### affine

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|24|20|2304|1247896|2304|0|83368|117|16|0|0|0|
|memo|24|24|24|2304|833672|392|0|391816|221|72|0|0|0|
|table_repair|24|24|24|2304|716136|48|0|468816|209|48|0|0|0|
|cheap_cool|24|24|24|2304|694200|48|0|479784|391|50|0|0|0|
|lazy_refit|24|24|24|2304|809464|48|0|422152|417|75|0|0|0|

### quadratic

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|24|20|2304|1247896|2304|0|83368|117|16|0|0|0|
|memo|24|24|24|2304|833672|392|0|391816|221|72|0|0|0|
|table_repair|24|24|20|2304|950520|440|392|330848|209|48|0|0|0|
|cheap_cool|24|24|24|2304|738728|192|48|449888|398|57|24|24|0|
|lazy_refit|24|24|24|2304|846232|192|48|396136|424|82|24|24|0|

### slow

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|24|20|2304|1247896|2304|0|83368|117|16|0|0|0|
|memo|24|24|20|2304|1065736|784|392|255008|221|72|0|0|0|
|table_repair|24|24|22|2304|950552|440|392|330832|209|48|0|0|0|
|cheap_cool|24|24|24|2304|743736|192|48|447384|398|57|24|24|0|
|lazy_refit|24|24|24|2304|935096|192|48|351704|424|82|24|24|0|

### fast

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|24|20|2304|1247896|2304|0|83368|117|16|0|0|0|
|memo|24|24|6|2304|1575496|1920|1528|-60080|221|72|0|0|0|
|table_repair|24|24|6|2304|1586136|1752|1704|-56496|209|48|0|0|0|
|cheap_cool|24|24|20|2304|1247000|1632|528|119432|398|57|264|264|0|
|lazy_refit|24|24|12|2304|1598360|1632|528|-56248|424|82|264|264|0|

## By width

### 7

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|32|3072|1270816|3072|0|307680|117|16|0|0|0|
|memo|32|32|28|3072|1067616|896|672|524608|179|30|0|0|0|
|table_repair|32|32|30|3072|1046736|792|728|540560|188|27|0|0|0|
|cheap_cool|32|32|32|3072|895120|688|208|621880|377|36|104|104|0|
|lazy_refit|32|32|32|3072|1021072|688|208|558904|382|40|104|104|0|

### 14

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|32|3072|1565600|3072|0|160288|117|16|0|0|0|
|memo|32|32|24|3072|1395232|1216|768|343840|193|44|0|0|0|
|table_repair|32|32|24|3072|1369120|992|928|368768|195|34|0|0|0|
|cheap_cool|32|32|32|3072|1082272|688|208|528304|384|43|104|104|0|
|lazy_refit|32|32|28|3072|1299712|688|208|419584|396|54|104|104|0|

### 28

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|16|3072|2155168|3072|0|-134496|117|16|0|0|0|
|memo|32|32|22|3072|1845728|1376|480|110112|221|72|0|0|0|
|table_repair|32|32|18|3072|1787488|896|832|164672|209|48|0|0|0|
|cheap_cool|32|32|28|3072|1446272|688|208|346304|398|57|104|104|0|
|lazy_refit|32|32|24|3072|1868368|688|208|135256|424|82|104|104|0|

## By horizon

### 48

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|48|48|40|2304|1243568|2304|0|85520|117|16|0|0|0|
|memo|48|48|40|2304|1094496|1092|308|224292|221|72|0|0|0|
|table_repair|48|48|36|2304|1047136|688|592|269384|209|48|0|0|0|
|cheap_cool|48|48|46|2304|854848|528|144|374008|398|57|72|72|0|
|lazy_refit|48|48|42|2304|1087232|528|144|257816|424|82|72|72|0|

### 144

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|48|48|40|6912|3748016|6912|0|247952|117|16|0|0|0|
|memo|48|48|34|6912|3214080|2396|1612|754268|221|72|0|0|0|
|table_repair|48|48|36|6912|3156208|1992|1896|804616|209|48|0|0|0|
|cheap_cool|48|48|46|6912|2568816|1536|480|1122480|398|57|240|240|0|
|lazy_refit|48|48|42|6912|3101920|1536|480|855928|424|82|240|240|0|

## By query tariff

### 6

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|48|48|48|4608|2495792|4608|0|383312|117|16|0|0|0|
|memo|48|48|40|4608|2154288|1744|960|571248|221|72|0|0|0|
|table_repair|48|48|38|4608|2101672|1340|1244|599980|209|48|0|0|0|
|cheap_cool|48|48|48|4608|1711832|1032|312|796748|398|57|156|156|0|
|lazy_refit|48|48|44|4608|2094576|1032|312|605376|424|82|156|156|0|

### 100

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|48|48|32|4608|2495792|4608|0|-49840|117|16|0|0|0|
|memo|48|48|34|4608|2154288|1744|960|407312|221|72|0|0|0|
|table_repair|48|48|34|4608|2101672|1340|1244|474020|209|48|0|0|0|
|cheap_cool|48|48|44|4608|1711832|1032|312|699740|398|57|156|156|0|
|lazy_refit|48|48|40|4608|2094576|1032|312|508368|424|82|156|156|0|

## Fully crossed high-credit private net (two slopes per cell)

|regime|width|horizon|tariff|direct|memo|table_repair|cheap_cool|lazy_refit|best|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
|affine|7|48|6|14086|21202|22558|23010|21570|cheap_cool|
|affine|7|48|100|5062|19886|22182|22634|21194|cheap_cool|
|affine|7|144|6|42422|66766|68498|69914|67126|cheap_cool|
|affine|7|144|100|15350|65450|68122|69538|66750|cheap_cool|
|affine|14|48|6|9578|16722|20204|20642|17702|cheap_cool|
|affine|14|48|100|554|14090|19828|20266|17326|cheap_cool|
|affine|14|144|6|28506|57578|61444|62842|58558|cheap_cool|
|affine|14|144|100|1434|54946|61068|62466|58182|cheap_cool|
|affine|28|48|6|562|5702|15500|15910|7900|cheap_cool|
|affine|28|48|100|-8462|438|15124|15534|7524|cheap_cool|
|affine|28|144|6|674|37150|47332|48702|39348|cheap_cool|
|affine|28|144|100|-26398|31886|46956|48326|38972|cheap_cool|
|quadratic|7|48|6|14086|21202|19660|21288|19966|cheap_cool|
|quadratic|7|48|100|5062|19886|17968|19784|18462|memo|
|quadratic|7|144|6|42422|66766|65608|68192|65522|cheap_cool|
|quadratic|7|144|100|15350|65450|63916|66688|64018|cheap_cool|
|quadratic|14|48|6|9578|16722|13036|18766|16098|cheap_cool|
|quadratic|14|48|100|554|14090|10028|17262|14594|cheap_cool|
|quadratic|14|144|6|28506|57578|54276|60966|56954|cheap_cool|
|quadratic|14|144|100|1434|54946|51268|59462|55450|cheap_cool|
|quadratic|28|48|6|562|5702|-4324|13726|6296|cheap_cool|
|quadratic|28|48|100|-8462|438|-9964|12222|4792|cheap_cool|
|quadratic|28|144|6|674|37150|27508|46518|37744|cheap_cool|
|quadratic|28|144|100|-26398|31886|21868|45014|36240|cheap_cool|
|slow|7|48|6|14086|21202|22558|23010|21570|cheap_cool|
|slow|7|48|100|5062|19886|22182|22634|21194|cheap_cool|
|slow|7|144|6|42422|61062|62702|66578|62550|cheap_cool|
|slow|7|144|100|15350|57114|59694|63946|59918|cheap_cool|
|slow|14|48|6|9578|16722|20204|20642|17702|cheap_cool|
|slow|14|48|100|554|14090|19828|20266|17326|cheap_cool|
|slow|14|144|6|28506|43402|47108|58802|50538|cheap_cool|
|slow|14|144|100|1434|35506|41468|56170|47906|cheap_cool|
|slow|28|48|6|562|5702|15500|15910|7900|cheap_cool|
|slow|28|48|100|-8462|438|15124|15534|7524|cheap_cool|
|slow|28|144|6|674|-2162|7684|43262|20104|cheap_cool|
|slow|28|144|100|-26398|-17954|-3220|40630|17472|cheap_cool|
|fast|7|48|6|14086|6930|8068|14304|9796|cheap_cool|
|fast|7|48|100|5062|-966|1112|8288|3780|cheap_cool|
|fast|7|144|6|42422|18230|19240|40812|27520|direct|
|fast|7|144|100|15350|-5458|-3508|21260|7968|cheap_cool|
|fast|14|48|6|9578|-310|-388|9994|2700|cheap_cool|
|fast|14|48|100|554|-9334|-8284|3978|-3316|cheap_cool|
|fast|14|144|6|28506|-7918|-8188|27666|5708|direct|
|fast|14|144|100|1434|-34990|-34132|8114|-13844|cheap_cool|
|fast|28|48|6|562|310|-1716|2210|-7884|cheap_cool|
|fast|28|48|100|-8462|-6458|-6604|-3806|-13900|cheap_cool|
|fast|28|144|6|674|-2162|-4092|3082|-27612|cheap_cool|
|fast|28|144|100|-26398|-17954|-18004|-16470|-47164|cheap_cool|

Best aggregate private-net cell counts by regime (12 cells each): {"affine":{"direct":0,"memo":0,"table_repair":0,"cheap_cool":12,"lazy_refit":0},"quadratic":{"direct":0,"memo":1,"table_repair":0,"cheap_cool":11,"lazy_refit":0},"slow":{"direct":0,"memo":0,"table_repair":0,"cheap_cool":12,"lazy_refit":0},"fast":{"direct":2,"memo":0,"table_repair":0,"cheap_cool":10,"lazy_refit":0}}. Ties would select first listed arm, not evidence of strict win. Pairwise individual-world wins/ties/losses (96 high-credit paired worlds): {"cheap_cool":{"direct":{"win":92,"tie":0,"lose":4},"memo":{"win":94,"tie":0,"lose":2},"table_repair":{"win":96,"tie":0,"lose":0},"lazy_refit":{"win":96,"tie":0,"lose":0}},"lazy_refit":{"direct":{"win":72,"tie":0,"lose":24},"memo":{"win":76,"tie":0,"lose":20},"table_repair":{"win":48,"tie":0,"lose":48},"cheap_cool":{"win":0,"tie":0,"lose":96}}}.

The economic boundary depends on number of distinct inputs per stable regime, not repeated receipts alone: exact memo pays once per input per stable phase, while materialized induction pays samples and rebuild cost. Lazy generation invalidation is cheap at update but shifts paid computation into subsequent cache misses. In these contiguous cyclic workloads no storage bound forces eviction, and per-input recurrence is O(x); lazy is not a general storage or speed advantage. Fixed reward360 and larger x cause verification overhead. No claim of causal critical threshold from confounded support width and input magnitude. Next: isolate distinct input count from evaluation difficulty with equal-cost query/verification, and contrast densely reused vs sparse input schedules at equal support and workload. Freeze prediction of learning payback based on number of distinct newly demanded keys and compare under metered resource ledger, no new elaborate metrology. B3/B4 NOT_MET; historical observer regression unresolved.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46802870720/job/143193482147
