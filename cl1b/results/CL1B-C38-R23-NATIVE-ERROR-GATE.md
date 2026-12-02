# C38-R23 native error gate results

NATIVE_CI_OBSERVED. Tested workflow commit b1dd4facb9c801a4c213b210b1d0a51851274332, protocol ed909ba1aff5927c94026fc21b6ad22bb8dcd776, test 7948f4a52153a040ac163f5df638ee123fea0cc5. Run46826493724 job143272739303 success 2026-12-02 06:42 UTC. All840 native rows parsed,70560 correct receipts; zero wrong formal outputs and zero incorrect admitted broad coefficients. Native conservation, private balance equation, unchanged code and forced-control assertions passed. Separate 90 instruction-subset preflight worlds (slope -2, tariff100, all regimes/widths/schedules and monitored arms) passed independent last-two-key and gate cost comparisons, peak492; not full independent native replay. No kernel changes. Equal service only without local exception. High-credit complete exposure, fixed finite buyer. Measured repair debit includes exact query and snapshot interval; diagnostic debit includes fit and optional rebuild. Neither includes all surrounding costs. Field blocks is measured repairs, not production blocks.

## Aggregate

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|120|0|10080|-1411384|11430968|5715544|10080|0|0|0|0|0|129|16|0|0|
|memo|120|82|10080|206300|8890536|4445328|3524|1424|0|0|0|0|233|72|0|0|
|table_repair|120|84|10080|499212|8444208|4222164|2208|1968|0|0|0|0|221|48|0|0|
|cheap_cool|120|80|10080|644220|8115608|4057864|2572|796|384|384|0|0|410|57|0|0|
|event|120|80|10080|453400|8479016|4239568|2744|1112|348|348|376|348|492|65|370328|558580|
|event_on|120|76|10080|613160|8177728|4088924|2572|796|384|384|0|384|491|64|265100|613676|
|event_off|120|78|10080|425036|8592560|4296340|2208|1968|0|0|1768|0|484|57|655376|0|

## Regimes

### affine

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|0|2016|-282216|2286072|1143048|2016|0|0|0|0|0|129|16|0|0|
|memo|24|24|2016|215316|1460184|730104|420|0|0|0|0|0|233|72|0|0|
|table_repair|24|24|2016|341556|1247136|623580|48|0|0|0|0|0|221|48|0|0|
|cheap_cool|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|403|50|0|0|
|event|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|477|50|0|0|
|event_on|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|477|50|0|0|
|event_off|24|24|2016|351048|1228152|614088|48|0|0|0|0|0|477|50|0|0|

### slow

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|0|2016|-282216|2286072|1143048|2016|0|0|0|0|0|129|16|0|0|
|memo|24|16|2016|71120|1723560|861792|656|236|0|0|0|0|233|72|0|0|
|table_repair|24|18|2016|140164|1615152|807588|376|328|0|0|0|0|221|48|0|0|
|cheap_cool|24|24|2016|282588|1349808|674916|192|48|24|24|0|0|410|57|0|0|
|event|24|24|2016|264372|1383696|691860|216|72|24|24|24|24|492|65|23976|38484|
|event_on|24|24|2016|280692|1353600|676812|192|48|24|24|0|24|491|64|15984|38484|
|event_off|24|18|2016|129040|1637400|818712|376|328|0|0|304|0|484|57|109224|0|

### fast

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|0|2016|-282216|2286072|1143048|2016|0|0|0|0|0|129|16|0|0|
|memo|24|8|2016|-153728|2134248|1067136|1024|604|0|0|0|0|233|72|0|0|
|table_repair|24|8|2016|-166836|2176152|1088088|876|828|0|0|0|0|221|48|0|0|
|cheap_cool|24|0|2016|-289312|2365984|1183004|1396|452|224|224|0|0|410|57|0|0|
|event|24|4|2016|-383384|2547344|1273684|1460|628|196|196|216|196|492|65|209124|314808|
|event_on|24|0|2016|-307116|2401592|1200808|1396|452|224|224|0|224|491|64|150516|358080|
|event_off|24|6|2016|-208824|2260128|1130076|876|828|0|0|744|0|484|57|275724|0|

### irregular

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|0|2016|-282216|2286072|1143048|2016|0|0|0|0|0|129|16|0|0|
|memo|24|10|2016|-131732|2094072|1047048|988|568|0|0|0|0|233|72|0|0|
|table_repair|24|10|2016|-147188|2140248|1070136|844|796|0|0|0|0|221|48|0|0|
|cheap_cool|24|8|2016|-40920|1924744|962384|872|280|136|136|0|0|410|57|0|0|
|event|24|4|2016|-119020|2072040|1036032|956|396|128|128|136|128|492|65|131868|205288|
|event_on|24|4|2016|-51848|1946600|973312|872|280|136|136|0|136|491|64|93240|217112|
|event_off|24|6|2016|-186612|2219096|1109560|844|796|0|0|720|0|484|57|265068|0|

### local

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|24|0|2016|-282520|2286680|1143352|2016|0|0|0|0|0|129|16|0|0|
|memo|24|24|2016|205324|1478472|739248|436|16|0|0|0|0|233|72|0|0|
|table_repair|24|24|2016|331516|1265520|632772|64|16|0|0|0|0|221|48|0|0|
|cheap_cool|24|24|2016|340816|1246920|623472|64|16|0|0|0|0|404|51|0|0|
|event|24|24|2016|340384|1247784|623904|64|16|0|0|0|0|483|56|5360|0|
|event_on|24|24|2016|340384|1247784|623904|64|16|0|0|0|0|483|56|5360|0|
|event_off|24|24|2016|340384|1247784|623904|64|16|0|0|0|0|483|56|5360|0|

## Schedules

### spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|0|3360|-470472|3810344|1905192|3360|0|0|0|0|0|129|16|0|0|
|memo|40|20|3360|-178908|3415896|1707968|1580|880|0|0|0|0|233|72|0|0|
|table_repair|40|20|3360|-59564|3227664|1613852|1104|1024|0|0|0|0|221|48|0|0|
|cheap_cool|40|26|3360|193684|2742368|1371204|904|280|136|136|0|0|410|57|0|0|
|event|40|24|3360|90356|2934608|1467324|1040|416|136|136|136|136|492|65|138544|216436|
|event_on|40|24|3360|182724|2764288|1382164|904|280|136|136|0|136|491|64|93256|216436|
|event_off|40|20|3360|-108304|3325144|1662592|1104|1024|0|0|928|0|484|57|341008|0|

### grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|0|3360|-470456|3810312|1905176|3360|0|0|0|0|0|129|16|0|0|
|memo|40|38|3360|290364|2558760|1279400|812|112|0|0|0|0|233|72|0|0|
|table_repair|40|38|3360|365348|2451192|1225616|412|332|0|0|0|0|221|48|0|0|
|cheap_cool|40|28|3360|254324|2635504|1317772|768|240|112|112|0|0|410|57|0|0|
|event|40|32|3360|251704|2647104|1323572|708|292|84|84|104|84|492|65|97244|138536|
|event_on|40|28|3360|245076|2654000|1327020|768|240|112|112|0|112|491|64|79928|180804|
|event_off|40|36|3360|361740|2458408|1229224|412|332|0|0|304|0|484|57|110564|0|

### burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|0|3360|-470456|3810312|1905176|3360|0|0|0|0|0|129|16|0|0|
|memo|40|24|3360|94844|2915880|1457960|1132|432|0|0|0|0|233|72|0|0|
|table_repair|40|26|3360|193428|2765352|1382696|692|612|0|0|0|0|221|48|0|0|
|cheap_cool|40|26|3360|196212|2737736|1368888|900|276|136|136|0|0|410|57|0|0|
|event|40|24|3360|111340|2897304|1448672|996|404|128|128|136|128|492|65|134540|203608|
|event_on|40|24|3360|185360|2759440|1379740|900|276|136|136|0|136|491|64|91916|216436|
|event_off|40|22|3360|171600|2809008|1404524|692|612|0|0|536|0|484|57|203804|0|

## Regime x schedule

### affine / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|71772|486728|243368|140|0|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|113852|415712|207860|16|0|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|117016|409384|204696|16|0|0|0|0|0|403|50|0|0|
|event|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|
|event_on|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|
|event_off|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|

### affine / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|71772|486728|243368|140|0|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|113852|415712|207860|16|0|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|117016|409384|204696|16|0|0|0|0|0|403|50|0|0|
|event|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|
|event_on|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|
|event_off|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|

### affine / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|71772|486728|243368|140|0|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|113852|415712|207860|16|0|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|117016|409384|204696|16|0|0|0|0|0|403|50|0|0|
|event|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|
|event_on|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|
|event_off|8|8|672|117016|409384|204696|16|0|0|0|0|0|477|50|0|0|

### slow / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|4|672|-13768|642968|321488|280|140|0|0|0|0|233|72|0|0|
|table_repair|8|4|672|27892|572792|286400|156|140|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|94196|449936|224972|64|16|8|8|0|0|410|57|0|0|
|event|8|8|672|88124|461232|230620|72|24|8|8|8|8|492|65|7992|12828|
|event_on|8|8|672|93564|451200|225604|64|16|8|8|0|8|491|64|5328|12828|
|event_off|8|4|672|22160|584256|292132|156|140|0|0|132|0|484|57|46620|0|

### slow / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|69328|491192|245600|144|4|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|69644|496496|248252|88|72|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|94196|449936|224972|64|16|8|8|0|0|410|57|0|0|
|event|8|8|672|88124|461232|230620|72|24|8|8|8|8|492|65|7992|12828|
|event_on|8|8|672|93564|451200|225604|64|16|8|8|0|8|491|64|5328|12828|
|event_off|8|8|672|68400|498984|249496|88|72|0|0|64|0|484|57|23976|0|

### slow / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|4|672|15560|589400|294704|232|92|0|0|0|0|233|72|0|0|
|table_repair|8|6|672|42628|545864|272936|132|116|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|94196|449936|224972|64|16|8|8|0|0|410|57|0|0|
|event|8|8|672|88124|461232|230620|72|24|8|8|8|8|492|65|7992|12828|
|event_on|8|8|672|93564|451200|225604|64|16|8|8|0|8|491|64|5328|12828|
|event_off|8|6|672|38480|554160|277084|132|116|0|0|108|0|484|57|38628|0|

### fast / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|0|672|-160408|910808|455408|520|380|0|0|0|0|233|72|0|0|
|table_repair|8|0|672|-158764|913880|456944|460|444|0|0|0|0|221|48|0|0|
|cheap_cool|8|0|672|-110200|812936|406472|496|160|80|80|0|0|410|57|0|0|
|event|8|0|672|-170848|925752|462880|576|240|80|80|80|80|492|65|79920|127296|
|event_on|8|0|672|-116520|825576|412792|496|160|80|80|0|80|491|64|53280|127296|
|event_off|8|0|672|-183624|963600|481804|460|444|0|0|400|0|484|57|147852|0|

### fast / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|6|672|37556|549224|274616|196|56|0|0|0|0|233|72|0|0|
|table_repair|8|6|672|32804|563816|281912|148|132|0|0|0|0|221|48|0|0|
|cheap_cool|8|0|672|-68912|740112|370060|404|132|64|64|0|0|410|57|0|0|
|event|8|4|672|-60036|728296|364152|348|156|44|44|56|44|492|65|51948|73044|
|event_on|8|0|672|-74076|750440|375224|404|132|64|64|0|64|491|64|43956|103488|
|event_off|8|6|672|28176|573072|286540|148|132|0|0|124|0|484|57|43956|0|

### fast / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|2|672|-30876|674216|337112|308|168|0|0|0|0|233|72|0|0|
|table_repair|8|2|672|-40876|698456|349232|268|252|0|0|0|0|221|48|0|0|
|cheap_cool|8|0|672|-110200|812936|406472|496|160|80|80|0|0|410|57|0|0|
|event|8|0|672|-152500|893296|446652|536|232|72|72|80|72|492|65|77256|114468|
|event_on|8|0|672|-116520|825576|412792|496|160|80|80|0|80|491|64|53280|127296|
|event_off|8|0|672|-53376|723456|361732|268|252|0|0|220|0|484|57|83916|0|

### irregular / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|0|672|-143300|879560|439784|492|352|0|0|0|0|233|72|0|0|
|table_repair|8|0|672|-151396|900416|450212|448|432|0|0|0|0|221|48|0|0|
|cheap_cool|8|2|672|-19248|651384|325696|304|96|48|48|0|0|410|57|0|0|
|event|8|0|672|-55640|719080|359544|352|144|48|48|48|48|492|65|47952|76312|
|event_on|8|0|672|-23040|658968|329488|304|96|48|48|0|48|491|64|31968|76312|
|event_off|8|0|672|-175560|948744|474376|448|432|0|0|396|0|484|57|143856|0|

### irregular / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|42444|540296|270152|188|48|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|37716|554840|277424|140|124|0|0|0|0|221|48|0|0|
|cheap_cool|8|4|672|-2424|621976|310992|264|88|40|40|0|0|410|57|0|0|
|event|8|4|672|-7740|633880|316944|252|108|32|32|40|32|492|65|35964|52664|
|event_on|8|4|672|-5768|628664|314336|264|88|40|40|0|40|491|64|29304|64488|
|event_off|8|6|672|33808|562656|281332|140|124|0|0|116|0|484|57|41292|0|

### irregular / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94072|762024|381016|672|0|0|0|0|0|129|16|0|0|
|memo|8|2|672|-30876|674216|337112|308|168|0|0|0|0|233|72|0|0|
|table_repair|8|2|672|-33508|684992|342500|256|240|0|0|0|0|221|48|0|0|
|cheap_cool|8|2|672|-19248|651384|325696|304|96|48|48|0|0|410|57|0|0|
|event|8|0|672|-55640|719080|359544|352|144|48|48|48|48|492|65|47952|76312|
|event_on|8|0|672|-23040|658968|329488|304|96|48|48|0|48|491|64|31968|76312|
|event_off|8|0|672|-44860|707696|353852|256|240|0|0|208|0|484|57|79920|0|

### local / spread

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94184|762248|381128|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|66796|495832|247920|148|8|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|108852|424864|212436|24|8|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|111920|418728|209368|24|8|0|0|0|0|404|51|0|0|
|event|8|8|672|111704|419160|209584|24|8|0|0|0|0|483|56|2680|0|
|event_on|8|8|672|111704|419160|209584|24|8|0|0|0|0|483|56|2680|0|
|event_off|8|8|672|111704|419160|209584|24|8|0|0|0|0|483|56|2680|0|

### local / grouped

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94168|762216|381112|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|69264|491320|245664|144|4|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|111332|420328|210168|20|4|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|114448|414096|207052|20|4|0|0|0|0|403|50|0|0|
|event|8|8|672|114340|414312|207160|20|4|0|0|0|0|477|50|1340|0|
|event_on|8|8|672|114340|414312|207160|20|4|0|0|0|0|477|50|1340|0|
|event_off|8|8|672|114340|414312|207160|20|4|0|0|0|0|477|50|1340|0|

### local / burst

|arm|worlds|strict|receipts|net|steps|own_steps|probes|rejected|diag|rebuilds|skips|permits|peak|data|repair_debit|diag_debit|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|0|672|-94168|762216|381112|672|0|0|0|0|0|129|16|0|0|
|memo|8|8|672|69264|491320|245664|144|4|0|0|0|0|233|72|0|0|
|table_repair|8|8|672|111332|420328|210168|20|4|0|0|0|0|221|48|0|0|
|cheap_cool|8|8|672|114448|414096|207052|20|4|0|0|0|0|403|50|0|0|
|event|8|8|672|114340|414312|207160|20|4|0|0|0|0|477|50|1340|0|
|event_on|8|8|672|114340|414312|207160|20|4|0|0|0|0|477|50|1340|0|
|event_off|8|8|672|114340|414312|207160|20|4|0|0|0|0|477|50|1340|0|

Pairwise event vs comparator (120 matched worlds): {"direct":{"win":100,"tie":0,"lose":20},"memo":{"win":82,"tie":0,"lose":38},"table_repair":{"win":84,"tie":0,"lose":36},"cheap_cool":{"win":8,"tie":32,"lose":80},"event_on":{"win":8,"tie":48,"lose":64},"event_off":{"win":36,"tie":48,"lose":36}}. Event strictly beats both matched forced arms in 0/120. Metered overhead relative to uninstrumented cheap_cool (forced-on path): 31060 credits aggregate. Actual decision value relative to equal-instrumentation forced arms is distinct from comparison to cheaper original method. No ongoing monitoring on correct prediction path, no future demand oracle. Threshold3, approximate verification debit260, initial cost estimate and bounded last-two-key evidence authored; current error cost extrapolated to three prospective errors; no rigorous causal payback claim. Evidence may survive across regime changes, and delay can harm valid learning. No independent low-liquidity or open-ended learning result. Historical run46820413000 28 observer failures confirmed from job143252433693 log, cause still unverified. B3/B4 NOT_MET.

Next: stop optimizing generic decision thresholds without net advantage. Test native reuse of failed-production observations as actual training samples (rather than separately purchasing fixed anchors), followed by independently verified prediction, matched local-only/paid-fit controls and explicit accounting. Distinguish discovery from the cost of additional observations; use irregular/non-affine alias regimes before any broader claim.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46826493724/job/143272739303
