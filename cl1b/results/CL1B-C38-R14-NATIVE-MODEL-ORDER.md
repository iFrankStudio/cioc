# C38-R14 native model order results

NATIVE_CI_OBSERVED. Tested commit 9e1fb5b579b87a69778560c10eda3905311461bc; run46796779284 job143172743241 success 2026-12-02 02:41 UTC. Frozen protocol 4b748c965c1f08d103dcd2cfcbf7516e4cb48f69. All2880 native rows parsed, 138240 offered tasks, unequal realized exposure. Every formal output independently audited; zero wrong formal outputs admitted. Strict=48 receipts and private net>=initial balance change zero (final>=initial). All high-credit worlds complete. Proposal counters are pre-installation markers; degree_off does not install. Down counts proposed zero curvature when retained curvature nonzero. Independent subset preflight 360 high-credit price100/reward180 cases passed correctness and frozen assertions, not included in native totals, no full native trace replay. No kernel changes.

## Aggregate

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|320|160|0|9288|3755208|9428|0|-1000252|20|106|15|0|0|0|0|0|0|
|memo|320|192|70|10480|3557232|3694|1694|-423048|0|168|29|0|0|0|0|0|0|
|table_repair|320|200|66|11528|3745228|2996|2388|-339886|30|177|26|0|0|0|0|0|0|
|refit_cheap|320|192|52|11284|3715756|4990|1922|-474470|26|265|31|818|80|0|0|0|0|
|degree_adapt|320|198|88|11474|3528536|3846|1282|-293444|20|353|35|486|242|0|76|166|16|
|degree_each|320|204|100|11340|3509316|4752|954|-341002|18|343|35|794|270|0|80|190|16|
|degree_off|320|176|36|10872|4070172|6434|2142|-804522|20|353|35|918|674|0|222|452|0|
|degree_affine|320|184|48|11176|3802588|5628|1904|-572446|20|353|35|776|76|0|76|0|0|
|degree_fixed|320|198|88|11474|3531496|3846|1282|-294924|20|353|35|486|242|0|76|166|16|

## Initial credit/reward

### Initial 800, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|80|0|0|400|168920|460|0|-62300|20|106|15|0|0|0|0|0|0|
|memo|80|0|0|540|205280|360|0|-64000|0|166|27|0|0|0|0|0|0|
|table_repair|80|0|0|1086|321952|240|110|-62880|28|177|26|0|0|0|0|0|0|
|refit_cheap|80|0|0|1180|337796|270|116|-62522|18|264|30|4|0|0|0|0|0|
|degree_adapt|80|0|0|1174|337124|262|120|-62738|18|347|29|0|0|0|0|0|0|
|degree_each|80|0|0|1028|307300|306|100|-62690|18|343|35|16|8|0|0|8|0|
|degree_off|80|0|0|1174|337124|262|120|-62738|18|347|29|0|0|0|0|0|0|
|degree_affine|80|0|0|1174|337124|262|120|-62738|18|347|29|0|0|0|0|0|0|
|degree_fixed|80|0|0|1174|337124|262|120|-62738|18|347|29|0|0|0|0|0|0|

### Initial 800, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|80|0|0|1208|502224|1288|0|-64000|0|106|15|0|0|0|0|0|0|
|memo|80|32|32|2260|757200|814|294|-3232|0|168|29|0|0|0|0|0|0|
|table_repair|80|40|30|2762|899324|732|574|17122|2|177|26|0|0|0|0|0|0|
|refit_cheap|80|32|24|2424|780488|952|398|11372|8|265|31|134|16|0|0|0|0|
|degree_adapt|80|38|32|2620|811700|832|330|29886|2|353|35|86|50|0|12|38|0|
|degree_each|80|44|44|2632|781824|846|198|47464|0|343|35|122|70|0|16|54|0|
|degree_off|80|16|16|2018|675656|852|318|-6248|2|353|35|94|58|0|14|44|0|
|degree_affine|80|24|20|2322|759112|918|376|4092|2|353|35|96|12|0|12|0|0|
|degree_fixed|80|38|32|2620|812100|832|330|29686|2|353|35|86|50|0|12|38|0|

### Initial 30000, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|80|80|0|3840|1542032|3840|0|-590576|0|106|15|0|0|0|0|0|0|
|memo|80|80|0|3840|1297376|1260|700|-331508|0|168|29|0|0|0|0|0|0|
|table_repair|80|80|0|3840|1261976|1012|852|-300664|0|177|26|0|0|0|0|0|0|
|refit_cheap|80|80|0|3840|1298736|1884|704|-365260|0|265|31|340|32|0|0|0|0|
|degree_adapt|80|80|0|3840|1189856|1376|416|-283896|0|353|35|200|96|0|32|64|8|
|degree_each|80|80|0|3840|1210096|1800|328|-316488|0|343|35|328|96|0|32|64|8|
|degree_off|80|80|0|3840|1528696|2660|852|-521368|0|353|35|412|308|0|104|204|0|
|degree_affine|80|80|0|3840|1353176|2224|704|-410500|0|353|35|340|32|0|32|0|0|
|degree_fixed|80|80|0|3840|1191136|1376|416|-284536|0|353|35|200|96|0|32|64|8|

### Initial 30000, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|80|80|0|3840|1542032|3840|0|-283376|0|106|15|0|0|0|0|0|0|
|memo|80|80|38|3840|1297376|1260|700|-24308|0|168|29|0|0|0|0|0|0|
|table_repair|80|80|36|3840|1261976|1012|852|6536|0|177|26|0|0|0|0|0|0|
|refit_cheap|80|80|28|3840|1298736|1884|704|-58060|0|265|31|340|32|0|0|0|0|
|degree_adapt|80|80|56|3840|1189856|1376|416|23304|0|353|35|200|96|0|32|64|8|
|degree_each|80|80|56|3840|1210096|1800|328|-9288|0|343|35|328|96|0|32|64|8|
|degree_off|80|80|20|3840|1528696|2660|852|-214168|0|353|35|412|308|0|104|204|0|
|degree_affine|80|80|28|3840|1353176|2224|704|-103300|0|353|35|340|32|0|32|0|0|
|degree_fixed|80|80|56|3840|1191136|1376|416|22664|0|353|35|200|96|0|32|64|8|

## Fully funded reward180 cohorts

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|80|80|0|3840|1542032|3840|0|-283376|0|106|15|0|0|0|0|0|0|
|memo|80|80|38|3840|1297376|1260|700|-24308|0|168|29|0|0|0|0|0|0|
|table_repair|80|80|36|3840|1261976|1012|852|6536|0|177|26|0|0|0|0|0|0|
|refit_cheap|80|80|28|3840|1298736|1884|704|-58060|0|265|31|340|32|0|0|0|0|
|degree_adapt|80|80|56|3840|1189856|1376|416|23304|0|353|35|200|96|0|32|64|8|
|degree_each|80|80|56|3840|1210096|1800|328|-9288|0|343|35|328|96|0|32|64|8|
|degree_off|80|80|20|3840|1528696|2660|852|-214168|0|353|35|412|308|0|104|204|0|
|degree_affine|80|80|28|3840|1353176|2224|704|-103300|0|353|35|340|32|0|32|0|0|
|degree_fixed|80|80|56|3840|1191136|1376|416|22664|0|353|35|200|96|0|32|64|8|

### Five unpolluted quadratic-containing regimes,40 paired worlds per arm

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|40|0|1920|771016|1920|0|-141688|0|106|15|0|0|0|0|0|0|
|memo|40|40|16|1920|667736|680|400|-24328|0|168|29|0|0|0|0|0|0|
|table_repair|40|40|14|1920|672512|612|532|-23112|0|177|26|0|0|0|0|0|0|
|refit_cheap|40|40|4|1920|708136|1196|456|-71876|0|265|31|220|16|0|0|0|0|
|degree_adapt|40|40|32|1920|579592|568|168|25680|0|353|35|80|80|0|16|64|8|
|degree_each|40|40|32|1920|556184|560|96|37808|0|343|35|96|80|0|16|64|8|
|degree_off|40|40|4|1920|863192|1636|532|-172724|0|353|35|256|256|0|52|204|0|
|degree_affine|40|40|4|1920|742912|1416|456|-100924|0|353|35|220|16|0|16|0|0|
|degree_fixed|40|40|32|1920|580232|568|168|25360|0|353|35|80|80|0|16|64|8|

### clean

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|8|384|103080|56|0|14608|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|8|384|92840|16|0|21848|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|8|384|89352|16|0|23592|0|260|26|0|0|0|0|0|0|
|degree_adapt|8|8|8|384|89544|16|0|23496|0|346|28|0|0|0|0|0|0|
|degree_each|8|8|8|384|89544|16|0|23496|0|336|28|0|0|0|0|0|0|
|degree_off|8|8|8|384|89544|16|0|23496|0|346|28|0|0|0|0|0|0|
|degree_affine|8|8|8|384|89544|16|0|23496|0|346|28|0|0|0|0|0|0|
|degree_fixed|8|8|8|384|89544|16|0|23496|0|346|28|0|0|0|0|0|0|

### fixed

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154536|384|0|-28504|0|106|15|0|0|0|0|0|0|
|memo|8|8|8|384|103320|56|0|14488|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|8|384|96808|24|8|19440|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|8|384|92920|24|8|21384|0|261|27|0|0|0|0|0|0|
|degree_adapt|8|8|8|384|93112|24|8|21288|0|347|29|0|0|0|0|0|0|
|degree_each|8|8|8|384|97112|56|8|17592|0|341|33|8|0|0|0|0|0|
|degree_off|8|8|8|384|93112|24|8|21288|0|347|29|0|0|0|0|0|0|
|degree_affine|8|8|8|384|93112|24|8|21288|0|347|29|0|0|0|0|0|0|
|degree_fixed|8|8|8|384|93112|24|8|21288|0|347|29|0|0|0|0|0|0|

### affine_shift

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141080|156|100|-9692|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|2|384|133272|120|104|-3880|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|8|384|111016|96|32|8520|0|265|31|16|16|0|0|0|0|
|degree_adapt|8|8|8|384|114728|112|32|5816|0|353|35|16|16|0|16|0|0|
|degree_each|8|8|8|384|107912|96|16|10072|0|343|35|16|16|0|16|0|0|
|degree_off|8|8|0|384|169968|328|104|-33252|0|353|35|52|52|0|52|0|0|
|degree_affine|8|8|8|384|114728|112|32|5816|0|353|35|16|16|0|16|0|0|
|degree_fixed|8|8|8|384|115368|112|32|5496|0|353|35|16|16|0|16|0|0|

### quad_static

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|8|384|103080|56|0|14608|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|8|384|115256|72|56|7672|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|4|384|120072|144|56|1448|0|264|30|24|0|0|0|0|0|
|degree_adapt|8|8|8|384|102264|64|16|14592|0|353|35|8|8|0|0|8|0|
|degree_each|8|8|8|384|98440|56|8|16928|0|343|35|8|8|0|0|8|0|
|degree_off|8|8|4|384|131608|168|56|-5592|0|353|35|24|24|0|0|24|0|
|degree_affine|8|8|4|384|123832|168|56|-1704|0|351|33|24|0|0|0|0|0|
|degree_fixed|8|8|8|384|102264|64|16|14592|0|353|35|8|8|0|0|8|0|

### quad_grow

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141080|156|100|-9692|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|2|384|133272|120|104|-3880|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|0|384|148552|276|104|-19788|0|264|30|52|0|0|0|0|0|
|degree_adapt|8|8|6|384|115752|112|32|5304|0|353|35|16|16|0|0|16|0|
|degree_each|8|8|8|384|108936|96|16|9560|0|343|35|16|16|0|0|16|0|
|degree_off|8|8|0|384|173296|328|104|-34916|0|353|35|52|52|0|0|52|0|
|degree_affine|8|8|0|384|156448|328|104|-26492|0|351|33|52|0|0|0|0|0|
|degree_fixed|8|8|6|384|115752|112|32|5304|0|353|35|16|16|0|0|16|0|

### simplify

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141080|156|100|-9692|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|0|384|153792|172|156|-16896|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|0|384|138776|216|80|-11720|0|265|31|40|16|0|0|0|0|
|degree_adapt|8|8|4|384|127480|160|48|-3104|0|353|35|24|24|0|16|8|8|
|degree_each|8|8|4|384|116808|136|24|3504|0|343|35|24|24|0|16|8|8|
|degree_off|8|8|0|384|210576|476|156|-61400|0|353|35|76|76|0|52|24|0|
|degree_affine|8|8|0|384|146120|256|80|-17512|0|353|35|40|16|0|16|0|0|
|degree_fixed|8|8|4|384|128120|160|48|-3424|0|353|35|24|24|0|16|8|8|

### mixed

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141080|156|100|-9692|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|2|384|133272|120|104|-3880|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|0|384|148552|276|104|-19788|0|264|30|52|0|0|0|0|0|
|degree_adapt|8|8|8|384|115368|112|32|5496|0|353|35|16|16|0|0|16|0|
|degree_each|8|8|8|384|108552|96|16|9752|0|343|35|16|16|0|0|16|0|
|degree_off|8|8|0|384|172048|328|104|-34292|0|353|35|52|52|0|0|52|0|
|degree_affine|8|8|0|384|156448|328|104|-26492|0|351|33|52|0|0|0|0|0|
|degree_fixed|8|8|8|384|115368|112|32|5496|0|353|35|16|16|0|0|16|0|

### quad_local

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154536|384|0|-28504|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141416|156|100|-9860|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|2|384|136920|128|112|-6128|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|0|384|152184|284|112|-22028|0|264|30|52|0|0|0|0|0|
|degree_adapt|8|8|6|384|118728|120|40|3392|0|353|35|16|16|0|0|16|0|
|degree_each|8|8|4|384|123448|176|32|-1936|0|343|35|32|16|0|0|16|0|
|degree_off|8|8|0|384|175664|336|112|-36524|0|353|35|52|52|0|0|52|0|
|degree_affine|8|8|0|384|160064|336|112|-28724|0|351|33|52|0|0|0|0|0|
|degree_fixed|8|8|6|384|118728|120|40|3392|0|353|35|16|16|0|0|16|0|

### holdout_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141080|156|100|-9692|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|2|384|133272|120|104|-3880|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|0|384|148552|276|104|-19788|0|264|30|52|0|0|0|0|0|
|degree_adapt|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|
|degree_each|8|8|0|384|179672|536|104|-49128|0|341|33|104|0|0|0|0|0|
|degree_off|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|
|degree_affine|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|
|degree_fixed|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|

### train_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|154120|384|0|-28296|0|106|15|0|0|0|0|0|0|
|memo|8|8|2|384|141080|156|100|-9692|0|168|29|0|0|0|0|0|0|
|table_repair|8|8|2|384|133272|120|104|-3880|0|177|26|0|0|0|0|0|0|
|refit_cheap|8|8|0|384|148760|276|104|-19892|0|264|30|52|0|0|0|0|0|
|degree_adapt|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|
|degree_each|8|8|0|384|179672|536|104|-49128|0|341|33|104|0|0|0|0|0|
|degree_off|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|
|degree_affine|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|
|degree_fixed|8|8|0|384|156440|328|104|-26488|0|351|33|52|0|0|0|0|0|

### Price 6

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|40|0|1920|771016|1920|0|-51448|0|106|15|0|0|0|0|0|0|
|memo|40|40|26|1920|648688|630|350|17456|0|168|29|0|0|0|0|0|0|
|table_repair|40|40|24|1920|630988|506|426|27050|0|177|26|0|0|0|0|0|0|
|refit_cheap|40|40|16|1920|649368|942|352|15244|0|265|31|170|16|0|0|0|0|
|degree_adapt|40|40|32|1920|594928|688|208|43988|0|353|35|100|48|0|16|32|4|
|degree_each|40|40|32|1920|605048|900|164|37656|0|343|35|164|48|0|16|32|4|
|degree_off|40|40|12|1920|764348|1330|426|-44574|0|353|35|206|154|0|52|102|0|
|degree_affine|40|40|16|1920|676588|1112|352|614|0|353|35|170|16|0|16|0|0|
|degree_fixed|40|40|32|1920|595568|688|208|43668|0|353|35|100|48|0|16|32|4|

### Price 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad proposals|linear|quadratic|down|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|40|0|1920|771016|1920|0|-231928|0|106|15|0|0|0|0|0|0|
|memo|40|40|12|1920|648688|630|350|-41764|0|168|29|0|0|0|0|0|0|
|table_repair|40|40|12|1920|630988|506|426|-20514|0|177|26|0|0|0|0|0|0|
|refit_cheap|40|40|12|1920|649368|942|352|-73304|0|265|31|170|16|0|0|0|0|
|degree_adapt|40|40|24|1920|594928|688|208|-20684|0|353|35|100|48|0|16|32|4|
|degree_each|40|40|24|1920|605048|900|164|-46944|0|343|35|164|48|0|16|32|4|
|degree_off|40|40|8|1920|764348|1330|426|-169594|0|353|35|206|154|0|52|102|0|
|degree_affine|40|40|12|1920|676588|1112|352|-103914|0|353|35|170|16|0|16|0|0|
|degree_fixed|40|40|24|1920|595568|688|208|-21004|0|353|35|100|48|0|16|32|4|

Adaptive wins private net against other arm in number of 80 matched high-credit reward180 worlds: {"direct":72,"memo":60,"table_repair":64,"refit_cheap":40,"degree_each":32,"degree_off":48,"degree_affine":40,"degree_fixed":16}. Model-order selection demonstrated between two authored families, not unrestricted structure synthesis. Compare degree_affine and degree_off for causal contribution of admitting/retaining learned nonlinear coefficients, and degree_fixed for per-rebuild execution-path cost; fixed still starts linear, does not test fully matched always-quadratic startup. A single contaminated training or holdout anchor can prevent acceptance; no claim of robust nonlinear inference. All models materialized over finite domain; no extrapolation beyond table. Next: test economically gated robust second-difference identification from disjoint triples with held-out tests (including nonlinear aliases), avoid repeated failed purchases, retain affine-only/cheap and exact memoization controls. Do not equate authored polynomial order branching with open-ended evolution. Historical observer failures unresolved; B3/B4 NOT_MET.

Actual logs: https://github.com/iFrankStudio/cioc/actions/runs/46796779284/job/143172743241
