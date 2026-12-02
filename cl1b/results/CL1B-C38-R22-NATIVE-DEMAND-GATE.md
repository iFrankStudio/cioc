# C38-R22 native demand gate results

NATIVE_CI_OBSERVED. Tested commit ffb0dfbd997c18db1509bfcb8c9cac39d8b470d4, protocol dcfc2fbe47c3002eb931ab446b462133f96c01de, test 1681dfa47d780826458a2ae30afa615c42a37947. Run46823008785 job143261109518 success 2026-12-02 06:15 UTC (97.48s test). All768 native rows parsed, 86016 correct receipts, no incorrect formal outputs or admitted broad coefficients; native conservation, private balance equation, frozen code and forced-control assertions passed. All high-liquidity, no low-credit survival inference. Separate 96 independent instruction-subset preflight cases at slope -2, price100 across regimes/widths/schedules and three monitored arms passed gate comparison against separate distinct-key sets, peak512; not a full native replay. No kernel changes. Equal service only in regimes without exception. Fixed finite buyer; initial funding100000.

## Aggregate

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|128|100|14336|963168|11459584|5729856|3552|1376|0|0|0|0|233|72|
|table_repair|128|106|14336|1350216|10842792|5421460|2068|1812|0|0|0|0|221|48|
|cheap_cool|128|108|14336|1489608|10526272|5263200|2424|776|348|348|0|0|410|57|
|demand|128|108|14336|1267900|11001912|5501020|2120|808|264|264|188|264|512|90|
|demand_on|128|106|14336|1153116|11199256|5599692|2424|776|348|348|0|348|512|90|
|demand_off|128|100|14336|1040248|11462728|5731428|2068|1812|0|0|1612|0|506|84|

## Regime

### affine

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|32|3584|451072|2480800|1240416|544|0|0|0|0|0|233|72|
|table_repair|32|32|3584|615792|2202240|1101136|64|0|0|0|0|0|221|48|
|cheap_cool|32|32|3584|632928|2167968|1084000|64|0|0|0|0|0|403|50|
|demand|32|32|3584|550128|2333568|1166800|64|0|0|0|0|0|504|82|
|demand_on|32|32|3584|550128|2333568|1166800|64|0|0|0|0|0|504|82|
|demand_off|32|32|3584|550128|2333568|1166800|64|0|0|0|0|0|504|82|

### slow

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|24|3584|255552|2837920|1418976|864|320|0|0|0|0|233|72|
|table_repair|32|32|3584|350544|2686944|1343488|496|432|0|0|0|0|221|48|
|cheap_cool|32|32|3584|541648|2330176|1165104|256|64|32|32|0|0|410|57|
|demand|32|32|3584|435244|2540440|1270236|280|120|24|24|64|24|512|90|
|demand_on|32|32|3584|458360|2496752|1248392|256|64|32|32|0|32|512|90|
|demand_off|32|28|3584|273232|2841568|1420800|496|432|0|0|400|0|506|84|

### fast

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|12|3584|-177036|3628048|1814040|1572|1028|0|0|0|0|233|72|
|table_repair|32|10|3584|-214336|3719184|1859608|1416|1352|0|0|0|0|221|48|
|cheap_cool|32|12|3584|-299984|3827304|1913668|2012|684|316|316|0|0|410|57|
|demand|32|12|3584|-249688|3761480|1880756|1684|660|240|240|124|240|512|90|
|demand_on|32|10|3584|-387588|4002512|2001272|2012|684|316|316|0|316|512|90|
|demand_off|32|8|3584|-315328|3921168|1960600|1416|1352|0|0|1212|0|506|84|

### local

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|32|3584|433580|2512816|1256424|572|28|0|0|0|0|233|72|
|table_repair|32|32|3584|598216|2234424|1117228|92|28|0|0|0|0|221|48|
|cheap_cool|32|32|3584|615016|2200824|1100428|92|28|0|0|0|0|404|51|
|demand|32|32|3584|532216|2366424|1183228|92|28|0|0|0|0|505|83|
|demand_on|32|32|3584|532216|2366424|1183228|92|28|0|0|0|0|505|83|
|demand_off|32|32|3584|532216|2366424|1183228|92|28|0|0|0|0|505|83|

## Schedule

### spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|20|3584|34976|3240064|1620048|1232|672|0|0|0|0|233|72|
|table_repair|32|24|3584|163776|3028256|1514144|800|736|0|0|0|0|221|48|
|cheap_cool|32|24|3584|309640|2742464|1371248|744|232|112|112|0|0|410|57|
|demand|32|24|3584|210248|2941248|1470640|744|232|112|112|0|112|512|90|
|demand_on|32|24|3584|210248|2941248|1470640|744|232|112|112|0|112|512|90|
|demand_off|32|22|3584|63672|3228464|1614248|800|736|0|0|660|0|506|84|

### grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|32|3584|423604|2530224|1265128|596|36|0|0|0|0|233|72|
|table_repair|32|32|3584|497824|2417824|1208928|256|192|0|0|0|0|221|48|
|cheap_cool|32|28|3584|386148|2607256|1303644|576|176|84|84|0|0|410|57|
|demand|32|32|3584|439360|2534752|1267392|256|192|0|0|172|0|506|84|
|demand_on|32|26|3584|314336|2750880|1375456|576|176|84|84|0|84|512|90|
|demand_off|32|32|3584|439360|2534752|1267392|256|192|0|0|172|0|506|84|

### burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|22|3584|213388|2914192|1457112|940|380|0|0|0|0|233|72|
|table_repair|32|26|3584|323416|2736536|1368284|540|476|0|0|0|0|221|48|
|cheap_cool|32|24|3584|309640|2742464|1371248|744|232|112|112|0|0|410|57|
|demand|32|24|3584|225928|2909888|1454960|744|232|112|112|0|112|512|90|
|demand_on|32|24|3584|225928|2909888|1454960|744|232|112|112|0|112|512|90|
|demand_off|32|22|3584|246256|2890856|1445444|540|476|0|0|420|0|506|84|

### mixed

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|32|26|3584|291200|2775104|1387568|784|288|0|0|0|0|225|64|
|table_repair|32|24|3584|365200|2660176|1330104|472|408|0|0|0|0|221|48|
|cheap_cool|32|32|3584|484180|2434088|1217060|360|136|40|40|0|0|410|57|
|demand|32|28|3584|392364|2616024|1308028|376|152|40|40|16|40|509|87|
|demand_on|32|32|3584|402604|2597240|1298636|360|136|40|40|0|40|508|86|
|demand_off|32|24|3584|290960|2808656|1404344|472|408|0|0|360|0|502|80|

## Regime x schedule

### affine / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|111420|622472|311240|140|0|0|0|0|0|233|72|
|table_repair|8|8|896|153948|550560|275284|16|0|0|0|0|0|221|48|
|cheap_cool|8|8|896|158232|541992|271000|16|0|0|0|0|0|403|50|
|demand|8|8|896|133832|590792|295400|16|0|0|0|0|0|504|82|
|demand_on|8|8|896|133832|590792|295400|16|0|0|0|0|0|504|82|
|demand_off|8|8|896|133832|590792|295400|16|0|0|0|0|0|504|82|

### affine / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|111420|622472|311240|140|0|0|0|0|0|233|72|
|table_repair|8|8|896|153948|550560|275284|16|0|0|0|0|0|221|48|
|cheap_cool|8|8|896|158232|541992|271000|16|0|0|0|0|0|403|50|
|demand|8|8|896|140552|577352|288680|16|0|0|0|0|0|504|82|
|demand_on|8|8|896|140552|577352|288680|16|0|0|0|0|0|504|82|
|demand_off|8|8|896|140552|577352|288680|16|0|0|0|0|0|504|82|

### affine / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|111420|622472|311240|140|0|0|0|0|0|233|72|
|table_repair|8|8|896|153948|550560|275284|16|0|0|0|0|0|221|48|
|cheap_cool|8|8|896|158232|541992|271000|16|0|0|0|0|0|403|50|
|demand|8|8|896|137752|582952|291480|16|0|0|0|0|0|504|82|
|demand_on|8|8|896|137752|582952|291480|16|0|0|0|0|0|504|82|
|demand_off|8|8|896|137752|582952|291480|16|0|0|0|0|0|504|82|

### affine / mixed

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|116812|613384|306696|124|0|0|0|0|0|225|64|
|table_repair|8|8|896|153948|550560|275284|16|0|0|0|0|0|221|48|
|cheap_cool|8|8|896|158232|541992|271000|16|0|0|0|0|0|403|50|
|demand|8|8|896|137992|582472|291240|16|0|0|0|0|0|500|78|
|demand_on|8|8|896|137992|582472|291240|16|0|0|0|0|0|500|78|
|demand_off|8|8|896|137992|582472|291240|16|0|0|0|0|0|500|78|

### slow / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|4|896|25880|778712|389360|280|140|0|0|0|0|233|72|
|table_repair|8|8|896|67988|707640|353824|156|140|0|0|0|0|221|48|
|cheap_cool|8|8|896|135412|582544|291276|64|16|8|8|0|0|410|57|
|demand|8|8|896|110884|631600|315804|64|16|8|8|0|8|512|90|
|demand_on|8|8|896|110884|631600|315804|64|16|8|8|0|8|512|90|
|demand_off|8|6|896|43996|755624|377816|156|140|0|0|132|0|506|84|

### slow / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|108976|626936|313472|144|4|0|0|0|0|233|72|
|table_repair|8|8|896|109740|631344|315676|88|72|0|0|0|0|221|48|
|cheap_cool|8|8|896|135412|582544|291276|64|16|8|8|0|0|410|57|
|demand|8|8|896|94512|661800|330904|88|72|0|0|64|0|506|84|
|demand_on|8|8|896|117628|618112|309060|64|16|8|8|0|8|512|90|
|demand_off|8|8|896|94512|661800|330904|88|72|0|0|64|0|506|84|

### slow / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|4|896|40544|751928|375968|256|116|0|0|0|0|233|72|
|table_repair|8|8|896|75356|694176|347092|144|128|0|0|0|0|221|48|
|cheap_cool|8|8|896|135412|582544|291276|64|16|8|8|0|0|410|57|
|demand|8|8|896|114804|623760|311884|64|16|8|8|0|8|512|90|
|demand_on|8|8|896|114804|623760|311884|64|16|8|8|0|8|512|90|
|demand_off|8|6|896|55668|733552|366780|144|128|0|0|120|0|506|84|

### slow / mixed

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|80152|680344|340176|184|60|0|0|0|0|225|64|
|table_repair|8|8|896|97460|653784|326896|108|92|0|0|0|0|221|48|
|cheap_cool|8|8|896|135412|582544|291276|64|16|8|8|0|0|410|57|
|demand|8|8|896|115044|623280|311644|64|16|8|8|0|8|508|86|
|demand_on|8|8|896|115044|623280|311644|64|16|8|8|0|8|508|86|
|demand_off|8|8|896|79056|690592|345300|108|92|0|0|84|0|502|80|

### fast / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|0|896|-208744|1207256|603632|664|524|0|0|0|0|233|72|
|table_repair|8|0|896|-207084|1210296|605152|604|588|0|0|0|0|221|48|
|cheap_cool|8|0|896|-137116|1066544|533276|640|208|104|104|0|0|410|57|
|demand|8|0|896|-163180|1118672|559340|640|208|104|104|0|104|512|90|
|demand_on|8|0|896|-163180|1118672|559340|640|208|104|104|0|104|512|90|
|demand_off|8|0|896|-242868|1281864|640936|604|588|0|0|528|0|506|84|

### fast / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|94312|653720|326864|168|28|0|0|0|0|233|72|
|table_repair|8|8|896|82724|680712|340360|132|116|0|0|0|0|221|48|
|cheap_cool|8|4|896|-63144|935984|467996|476|156|76|76|0|0|410|57|
|demand|8|8|896|66328|713504|356756|132|116|0|0|108|0|506|84|
|demand_on|8|2|896|-81812|973320|486664|476|156|76|76|0|76|512|90|
|demand_off|8|8|896|66328|713504|356756|132|116|0|0|108|0|506|84|

### fast / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|2|896|-44996|908168|454088|396|256|0|0|0|0|233|72|
|table_repair|8|2|896|-54812|932040|466024|356|340|0|0|0|0|221|48|
|cheap_cool|8|0|896|-137116|1066544|533276|640|208|104|104|0|0|410|57|
|demand|8|0|896|-159260|1110832|555420|640|208|104|104|0|104|512|90|
|demand_on|8|0|896|-159260|1110832|555420|640|208|104|104|0|104|512|90|
|demand_off|8|0|896|-79796|982008|491008|356|340|0|0|300|0|506|84|

### fast / mixed

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|2|896|-17608|858904|429456|344|220|0|0|0|0|225|64|
|table_repair|8|0|896|-35164|896136|448072|324|308|0|0|0|0|221|48|
|cheap_cool|8|8|896|37392|758232|379120|256|112|32|32|0|0|410|57|
|demand|8|4|896|6424|818472|409240|272|128|32|32|16|32|509|87|
|demand_on|8|8|896|16664|799688|399848|256|112|32|32|0|32|508|86|
|demand_off|8|0|896|-58992|943792|471900|324|308|0|0|276|0|502|80|

### local / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|106420|631624|315816|148|8|0|0|0|0|233|72|
|table_repair|8|8|896|148924|559760|279884|24|8|0|0|0|0|221|48|
|cheap_cool|8|8|896|153112|551384|275696|24|8|0|0|0|0|404|51|
|demand|8|8|896|128712|600184|300096|24|8|0|0|0|0|505|83|
|demand_on|8|8|896|128712|600184|300096|24|8|0|0|0|0|505|83|
|demand_off|8|8|896|128712|600184|300096|24|8|0|0|0|0|505|83|

### local / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|108896|627096|313552|144|4|0|0|0|0|233|72|
|table_repair|8|8|896|151412|555208|277608|20|4|0|0|0|0|221|48|
|cheap_cool|8|8|896|155648|546736|273372|20|4|0|0|0|0|403|50|
|demand|8|8|896|137968|582096|291052|20|4|0|0|0|0|504|82|
|demand_on|8|8|896|137968|582096|291052|20|4|0|0|0|0|504|82|
|demand_off|8|8|896|137968|582096|291052|20|4|0|0|0|0|504|82|

### local / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|106420|631624|315816|148|8|0|0|0|0|233|72|
|table_repair|8|8|896|148924|559760|279884|24|8|0|0|0|0|221|48|
|cheap_cool|8|8|896|153112|551384|275696|24|8|0|0|0|0|404|51|
|demand|8|8|896|132632|592344|296176|24|8|0|0|0|0|505|83|
|demand_on|8|8|896|132632|592344|296176|24|8|0|0|0|0|505|83|
|demand_off|8|8|896|132632|592344|296176|24|8|0|0|0|0|505|83|

### local / mixed

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|memo|8|8|896|111844|622472|311240|132|8|0|0|0|0|225|64|
|table_repair|8|8|896|148956|559696|279852|24|8|0|0|0|0|221|48|
|cheap_cool|8|8|896|153144|551320|275664|24|8|0|0|0|0|404|51|
|demand|8|8|896|132904|591800|295904|24|8|0|0|0|0|501|79|
|demand_on|8|8|896|132904|591800|295904|24|8|0|0|0|0|501|79|
|demand_off|8|8|896|132904|591800|295904|24|8|0|0|0|0|501|79|

Pairwise demand vs comparator (128 matched worlds): {"memo":{"win":84,"tie":0,"lose":44},"table_repair":{"win":24,"tie":0,"lose":104},"cheap_cool":{"win":8,"tie":0,"lose":120},"demand_on":{"win":12,"tie":104,"lose":12},"demand_off":{"win":36,"tie":80,"lose":12}}. Demand strictly beats both matched forced arms in 0/128. Monitoring overhead relative to uninstrumented cheap_cool: 336492 credits aggregate (includes gate checks and instrumentation, no policy change at high liquidity). Interpret conditional improvement vs demand_on separately from total improvement vs cheap_cool; compare demand_off to test whether any learning remains valuable. No fitted threshold: every tested combination yields3. Recent distinct count estimates future demand, not number of future wrong predictions; fixed 8-receipt blocks can straddle regime changes and hot/cold transitions, bursty diversity alone can trigger waste. Noisy/out-of-family alias not included; local exception only. Historical focused regression run46820413000 native-cl1b failed, evidence upload succeeded; failure cause not independently established here. B3/B4 NOT_MET.

Next: do not keep adding continuous metrology. Test event-driven count of distinct rejected inputs (rather than all demands) with cheap bounded evidence reset, and economic amortization from actual native repair vs diagnostic costs. Use held-out irregular regime changes, matched branch suppression and direct baseline, and separate observational cost from decision value. Consider pivot to compact model selection vs local correction if additional gating does not beat simple strategies.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46823008785/job/143261109518
