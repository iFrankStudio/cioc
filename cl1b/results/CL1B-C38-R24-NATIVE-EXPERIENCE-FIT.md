# C38-R24 native experience fit results

NATIVE_CI_OBSERVED. Tested workflow commit e66fe9878dec9ec93a4a59b51ec7bc86b83744a2, protocol 65ef16852299440e6f42996bd666c4a8cd557af4, test a258961817e95d8c4e1024fb34c6e09f572e56c7. Run46829831636 job143283847582 success 2026-12-02 07:07 UTC (111.10s test). All864 native rows parsed, 72576 correct receipts. No incorrect formal outputs, native conservation, private balance equation, fixed code, query accounting and suppression-control assertions passed. Independent instruction-subset preflight108 cases audited exact sample origin and triplet trigger; subsequent separate full-grid subset execution864 cases audited stale samples and output, not full independent native replay. Subset execution found 12 stale-history attempts in experience, 12 in refresh before refresh, and 28 in off; no incorrect broad coefficients in native logs, but domain_bad counts accepted models that do not match all production keys. The paid f(0) check cannot certify out-of-family behavior. Staleness count is subset simulation evidence only, not a native trace statistic. No kernel changes, high-credit complete exposure, finite buyer; no low-credit or indefinite-survival claim.

## Aggregate

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|144|98|12096|268444|10632048|5316096|4180|1660|0|0|0|0|0|0|233|72|
|table_repair|144|102|12096|628448|10081216|5040680|2584|2296|0|0|0|0|0|0|221|48|
|cheap_cool|144|92|12096|622280|10003240|5001692|3436|1068|520|408|0|0|0|24|410|57|
|experience|144|96|12096|811520|9745600|4872872|2296|1720|288|212|576|76|0|8|417|62|
|experience_refresh|144|94|12096|621552|10064904|5032524|2868|1716|288|224|0|64|0|8|449|61|
|experience_off|144|92|12096|372496|10549872|5275008|2992|2296|408|260|816|80|0|8|417|62|

## Regimes

### affine

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|24|24|2016|215316|1460184|730104|420|0|0|0|0|0|0|0|233|72|
|table_repair|24|24|2016|341556|1247136|623580|48|0|0|0|0|0|0|0|221|48|
|cheap_cool|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|0|0|403|50|
|experience|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|0|0|405|50|
|experience_refresh|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|0|0|438|50|
|experience_off|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|0|0|405|50|

### slow

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|24|16|2016|71120|1723560|861792|656|236|0|0|0|0|0|0|233|72|
|table_repair|24|18|2016|140164|1615152|807588|376|328|0|0|0|0|0|0|221|48|
|cheap_cool|24|24|2016|282588|1349808|674916|192|48|24|24|0|0|0|0|410|57|
|experience|24|22|2016|235708|1439752|719888|228|164|16|16|32|0|0|0|416|61|
|experience_refresh|24|22|2016|225164|1457448|728736|260|164|16|16|0|0|0|0|448|60|
|experience_off|24|18|2016|94788|1699544|849784|436|328|60|60|120|0|0|0|416|61|

### fast

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|24|8|2016|-153728|2134248|1067136|1024|604|0|0|0|0|0|0|233|72|
|table_repair|24|8|2016|-166836|2176152|1088088|876|828|0|0|0|0|0|0|221|48|
|cheap_cool|24|0|2016|-289312|2365984|1183004|1396|452|224|224|0|0|0|0|410|57|
|experience|24|4|2016|-156488|2160120|1080072|832|660|124|116|248|8|0|0|416|61|
|experience_refresh|24|4|2016|-239348|2299552|1149788|1080|660|124|124|0|0|0|0|448|60|
|experience_off|24|4|2016|-267060|2361336|1180680|1020|828|144|104|288|12|0|0|417|62|

### irregular

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|24|10|2016|-131732|2094072|1047048|988|568|0|0|0|0|0|0|233|72|
|table_repair|24|10|2016|-147188|2140248|1070136|844|796|0|0|0|0|0|0|221|48|
|cheap_cool|24|8|2016|-40920|1924744|962384|872|280|136|136|0|0|0|0|410|57|
|experience|24|4|2016|-28252|1924424|962224|636|512|76|72|152|4|0|0|416|61|
|experience_refresh|24|4|2016|-76408|2005048|1002536|784|508|76|76|0|0|0|0|448|60|
|experience_off|24|4|2016|-248716|2328040|1164032|988|796|144|88|288|16|0|0|417|62|

### local

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|24|24|2016|205324|1478472|739248|436|16|0|0|0|0|0|0|233|72|
|table_repair|24|24|2016|331516|1265520|632772|64|16|0|0|0|0|0|0|221|48|
|cheap_cool|24|24|2016|340816|1246920|623472|64|16|0|0|0|0|0|0|404|51|
|experience|24|24|2016|340720|1247112|623568|64|16|0|0|0|0|0|0|408|53|
|experience_refresh|24|24|2016|340720|1247112|623568|64|16|0|0|0|0|0|0|441|53|
|experience_off|24|24|2016|340720|1247112|623568|64|16|0|0|0|0|0|0|408|53|

### alias

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|24|16|2016|62144|1741512|870768|656|236|0|0|0|0|0|0|233|72|
|table_repair|24|18|2016|129236|1637008|818516|376|328|0|0|0|0|0|0|221|48|
|cheap_cool|24|12|2016|-21940|1887632|943828|864|272|136|24|0|0|0|24|410|57|
|experience|24|18|2016|68784|1746040|873032|488|368|72|8|144|64|0|8|417|62|
|experience_refresh|24|16|2016|20376|1827592|913808|632|368|72|8|0|64|0|8|449|61|
|experience_off|24|18|2016|101716|1685688|842856|436|328|60|8|120|52|0|8|417|62|

## Schedules

### spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|48|24|4032|-195932|4065376|2032712|1860|1020|0|0|0|0|0|0|233|72|
|table_repair|48|24|4032|-35736|3808584|1904316|1260|1164|0|0|0|0|0|0|221|48|
|cheap_cool|48|30|4032|158104|3421328|1710688|1256|392|192|144|0|0|0|8|410|57|
|experience|48|28|4032|179728|3414968|1707508|908|624|188|144|376|44|0|8|417|62|
|experience_refresh|48|28|4032|55164|3624240|1812144|1284|624|188|144|0|44|0|8|449|61|
|experience_off|48|24|4032|-239960|4183960|2092004|1572|1164|312|200|624|44|0|8|417|62|

### grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|48|46|4032|356964|3055408|1527728|956|116|0|0|0|0|0|0|233|72|
|table_repair|48|46|4032|431832|2954008|1477028|500|404|0|0|0|0|0|0|221|48|
|cheap_cool|48|32|4032|271676|3221320|1610684|1000|312|148|120|0|0|0|8|410|57|
|experience|48|40|4032|394692|3021504|1510776|564|368|100|68|200|32|0|0|416|61|
|experience_refresh|48|38|4032|329288|3131536|1565792|760|364|100|80|0|20|0|0|448|60|
|experience_off|48|40|4032|375356|3056784|1528416|596|404|96|60|192|36|0|0|417|62|

### burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|48|28|4032|107412|3511264|1755656|1364|524|0|0|0|0|0|0|233|72|
|table_repair|48|32|4032|232352|3318624|1659336|824|728|0|0|0|0|0|0|221|48|
|cheap_cool|48|30|4032|192500|3360592|1680320|1180|364|180|144|0|0|0|8|410|57|
|experience|48|28|4032|237100|3309128|1654588|824|728|0|0|0|0|0|0|409|54|
|experience_refresh|48|28|4032|237100|3309128|1654588|824|728|0|0|0|0|0|0|442|54|
|experience_off|48|28|4032|237100|3309128|1654588|824|728|0|0|0|0|0|0|409|54|

## Regime x schedule

### affine / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|71772|486728|243368|140|0|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|113852|415712|207860|16|0|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|403|50|
|experience|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|405|50|
|experience_refresh|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|438|50|
|experience_off|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|405|50|

### affine / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|71772|486728|243368|140|0|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|113852|415712|207860|16|0|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|403|50|
|experience|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|405|50|
|experience_refresh|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|438|50|
|experience_off|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|405|50|

### affine / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|71772|486728|243368|140|0|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|113852|415712|207860|16|0|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|403|50|
|experience|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|405|50|
|experience_refresh|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|438|50|
|experience_off|8|8|672|117016|409384|204696|16|0|0|0|0|0|0|0|405|50|

### slow / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|4|672|-13768|642968|321488|280|140|0|0|0|0|0|0|233|72|
|table_repair|8|4|672|27892|572792|286400|156|140|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|94196|449936|224972|64|16|8|8|0|0|0|0|410|57|
|experience|8|8|672|96164|447696|223852|48|24|8|8|16|0|0|0|416|61|
|experience_refresh|8|8|672|90892|456544|228276|64|24|8|8|0|0|0|0|448|60|
|experience_off|8|4|672|-3396|631128|315568|196|140|40|40|80|0|0|0|416|61|

### slow / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|69328|491192|245600|144|4|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|69644|496496|248252|88|72|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|94196|449936|224972|64|16|8|8|0|0|0|0|410|57|
|experience|8|8|672|96080|447864|223936|48|24|8|8|16|0|0|0|416|61|
|experience_refresh|8|8|672|90808|456712|228360|64|24|8|8|0|0|0|0|448|60|
|experience_off|8|8|672|54720|524224|262116|108|72|20|20|40|0|0|0|416|61|

### slow / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|4|672|15560|589400|294704|232|92|0|0|0|0|0|0|233|72|
|table_repair|8|6|672|42628|545864|272936|132|116|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|94196|449936|224972|64|16|8|8|0|0|0|0|410|57|
|experience|8|6|672|43464|544192|272100|132|116|0|0|0|0|0|0|409|54|
|experience_refresh|8|6|672|43464|544192|272100|132|116|0|0|0|0|0|0|442|54|
|experience_off|8|6|672|43464|544192|272100|132|116|0|0|0|0|0|0|409|54|

### fast / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|0|672|-160408|910808|455408|520|380|0|0|0|0|0|0|233|72|
|table_repair|8|0|672|-158764|913880|456944|460|444|0|0|0|0|0|0|221|48|
|cheap_cool|8|0|672|-110200|812936|406472|496|160|80|80|0|0|0|0|410|57|
|experience|8|0|672|-98348|804920|402464|348|252|80|80|160|0|0|0|416|61|
|experience_refresh|8|0|672|-151068|893400|446704|508|252|80|80|0|0|0|0|448|60|
|experience_off|8|0|672|-234048|1052576|526292|572|444|112|80|224|4|0|0|417|62|

### fast / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|6|672|37556|549224|274616|196|56|0|0|0|0|0|0|233|72|
|table_repair|8|6|672|32804|563816|281912|148|132|0|0|0|0|0|0|221|48|
|cheap_cool|8|0|672|-68912|740112|370060|404|132|64|64|0|0|0|0|410|57|
|experience|8|4|672|-15372|652960|326484|216|156|44|36|88|8|0|0|416|61|
|experience_refresh|8|4|672|-45512|703912|351960|304|156|44|44|0|0|0|0|448|60|
|experience_off|8|4|672|9756|606520|303264|180|132|32|24|64|8|0|0|416|61|

### fast / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|2|672|-30876|674216|337112|308|168|0|0|0|0|0|0|233|72|
|table_repair|8|2|672|-40876|698456|349232|268|252|0|0|0|0|0|0|221|48|
|cheap_cool|8|0|672|-110200|812936|406472|496|160|80|80|0|0|0|0|410|57|
|experience|8|0|672|-42768|702240|351124|268|252|0|0|0|0|0|0|409|54|
|experience_refresh|8|0|672|-42768|702240|351124|268|252|0|0|0|0|0|0|442|54|
|experience_off|8|0|672|-42768|702240|351124|268|252|0|0|0|0|0|0|409|54|

### irregular / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|0|672|-143300|879560|439784|492|352|0|0|0|0|0|0|233|72|
|table_repair|8|0|672|-151396|900416|450212|448|432|0|0|0|0|0|0|221|48|
|cheap_cool|8|2|672|-19248|651384|325696|304|96|48|48|0|0|0|0|410|57|
|experience|8|0|672|-17732|656832|328420|224|160|48|48|96|0|0|0|416|61|
|experience_refresh|8|0|672|-49364|709920|354964|320|160|48|48|0|0|0|0|448|60|
|experience_off|8|0|672|-235092|1055088|527548|568|432|120|72|240|8|0|0|417|62|

### irregular / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|42444|540296|270152|188|48|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|37716|554840|277424|140|124|0|0|0|0|0|0|221|48|
|cheap_cool|8|4|672|-2424|621976|310992|264|88|40|40|0|0|0|0|410|57|
|experience|8|4|672|24468|579640|289824|156|112|28|24|56|4|0|0|416|61|
|experience_refresh|8|4|672|7944|607176|303592|208|108|28|28|0|0|0|0|448|60|
|experience_off|8|4|672|21364|585000|292504|164|124|24|16|48|8|0|0|417|62|

### irregular / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|2|672|-30876|674216|337112|308|168|0|0|0|0|0|0|233|72|
|table_repair|8|2|672|-33508|684992|342500|256|240|0|0|0|0|0|0|221|48|
|cheap_cool|8|2|672|-19248|651384|325696|304|96|48|48|0|0|0|0|410|57|
|experience|8|0|672|-34988|687952|343980|256|240|0|0|0|0|0|0|409|54|
|experience_refresh|8|0|672|-34988|687952|343980|256|240|0|0|0|0|0|0|442|54|
|experience_off|8|0|672|-34988|687952|343980|256|240|0|0|0|0|0|0|409|54|

### local / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|66796|495832|247920|148|8|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|108852|424864|212436|24|8|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|111920|418728|209368|24|8|0|0|0|0|0|0|404|51|
|experience|8|8|672|111872|418824|209416|24|8|0|0|0|0|0|0|408|53|
|experience_refresh|8|8|672|111872|418824|209416|24|8|0|0|0|0|0|0|441|53|
|experience_off|8|8|672|111872|418824|209416|24|8|0|0|0|0|0|0|408|53|

### local / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|69264|491320|245664|144|4|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|111332|420328|210168|20|4|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|114448|414096|207052|20|4|0|0|0|0|0|0|403|50|
|experience|8|8|672|114424|414144|207076|20|4|0|0|0|0|0|0|405|50|
|experience_refresh|8|8|672|114424|414144|207076|20|4|0|0|0|0|0|0|438|50|
|experience_off|8|8|672|114424|414144|207076|20|4|0|0|0|0|0|0|405|50|

### local / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|69264|491320|245664|144|4|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|111332|420328|210168|20|4|0|0|0|0|0|0|221|48|
|cheap_cool|8|8|672|114448|414096|207052|20|4|0|0|0|0|0|0|403|50|
|experience|8|8|672|114424|414144|207076|20|4|0|0|0|0|0|0|405|50|
|experience_refresh|8|8|672|114424|414144|207076|20|4|0|0|0|0|0|0|438|50|
|experience_off|8|8|672|114424|414144|207076|20|4|0|0|0|0|0|0|405|50|

### alias / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|4|672|-17024|649480|324744|280|140|0|0|0|0|0|0|233|72|
|table_repair|8|4|672|23828|580920|290464|156|140|0|0|0|0|0|0|221|48|
|cheap_cool|8|4|672|-35580|678960|339484|352|112|56|8|0|0|0|8|410|57|
|experience|8|4|672|-29244|677312|338660|248|180|52|8|104|44|0|8|417|62|
|experience_refresh|8|4|672|-64184|736168|368088|352|180|52|8|0|44|0|8|449|61|
|experience_off|8|4|672|3688|616960|308484|196|140|40|8|80|32|0|8|417|62|

### alias / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|672|66600|496648|248328|144|4|0|0|0|0|0|0|233|72|
|table_repair|8|8|672|66484|502816|251412|88|72|0|0|0|0|0|0|221|48|
|cheap_cool|8|4|672|17352|585816|292912|232|72|36|8|0|0|0|8|410|57|
|experience|8|8|672|58076|517512|258760|108|72|20|0|40|20|0|0|415|60|
|experience_refresh|8|6|672|44608|540208|270108|148|72|20|0|0|20|0|0|447|59|
|experience_off|8|8|672|58076|517512|258760|108|72|20|0|40|20|0|0|415|60|

### alias / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|reused|failed|bad|domain_bad|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|4|672|12568|595384|297696|232|92|0|0|0|0|0|0|233|72|
|table_repair|8|6|672|38924|553272|276640|132|116|0|0|0|0|0|0|221|48|
|cheap_cool|8|4|672|-3712|622856|311432|280|88|44|8|0|0|0|8|410|57|
|experience|8|6|672|39952|551216|275612|132|116|0|0|0|0|0|0|409|54|
|experience_refresh|8|6|672|39952|551216|275612|132|116|0|0|0|0|0|0|442|54|
|experience_off|8|6|672|39952|551216|275612|132|116|0|0|0|0|0|0|409|54|

Pairwise experience vs comparator (144 matched worlds): {"memo":{"win":98,"tie":0,"lose":46},"table_repair":{"win":90,"tie":0,"lose":54},"cheap_cool":{"win":78,"tie":32,"lose":34},"experience_refresh":{"win":64,"tie":80,"lose":0},"experience_off":{"win":40,"tie":96,"lose":8}}. Strict counts final private credit>=initial after complete horizon. Reuse vs refresh shares triplet trigger and independent check, refresh obtains two fresh historical-position values at current regime and therefore can change subsequent behavior; compare total net, not just query debit. Off suppresses broad retention but retains local repair. This is evidence that previously purchased observations can have additional productive value, not autonomous invention of an unrestricted model class. Restrictive adjacent increasing inputs can prevent fitting altogether, especially burst schedules. Finite observations can admit domain-incomplete models (alias); verified publication is still essential. Wrong broad coefficient count and full-domain disagreement are different measurements. The successful original strategy and new method have different eligibility and diagnostic behavior, so improvement vs cheap_cool alone is not causal attribution to reuse; use matched refresh and off controls. Historical 28 observer failures unresolved; B3/B4 NOT_MET.

Next: test generalization beyond adjacent input sequences with a compact native equal-spacing triplet learner (arbitrary step, exact integer divisibility, independent holdout), bounded history and low-credit bootstrapping, compare same samples refreshed vs reused. Prioritize reducing trigger bias without adding continuous monitoring; if arithmetic costs erase advantages, retain the simple experience arm. No arbitrary model-family discovery claim.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46829831636/job/143283847582
