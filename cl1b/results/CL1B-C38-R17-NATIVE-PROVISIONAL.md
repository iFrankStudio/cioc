# C38-R17 native provisional models

NATIVE_CI_OBSERVED. Tested commit 6bd81ce2f015e563881faabd0ef9edc52b33c47d; run46799191067 job143180951559 success 2026-12-02 03:00 UTC. Frozen protocol d5486b4d934513f74db73313ade227f38e204fb3. All2304 native rows parsed; 110592 offered opportunities (unequal realized exposure). No wrong formal output admitted; correct output, ledger and sale constraints verified natively. Strict=48 receipts and final private credits>=initial. All high-credit worlds complete. Independent subset preflight96 worlds separate, not full trace replay. No kernel changes, same capacity560/shared48. Proposed/admitted counters are pre-installation markers, off writes old values. Provisional prediction can produce verified correct output even when broad promotion suppressed, so this is specifically a retention intervention, not all-model-use suppression. Failure counters across older strategies not directly comparable.

## Aggregate

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|256|128|0|7176|3008544|7304|0|-844192|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|256|148|14|8128|2993856|3250|1650|-470360|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|256|148|32|9126|3161940|2614|2110|-386298|6|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|256|154|48|9186|3003408|3124|1220|-326060|26|377|36|356|224|0|104|0|44|0|0|0|
|compact_fixed|256|144|32|9056|3163864|3660|1064|-456660|34|409|44|318|238|0|44|124|38|0|0|0|
|compact_evidence|256|148|40|9150|3066360|3126|958|-363720|34|432|47|308|270|0|24|106|30|0|0|0|
|prov_one|256|142|28|8894|3235660|3104|1094|-481498|16|470|47|306|238|0|64|76|10|302|508|238|
|prov_two|256|138|20|8788|3328596|3244|1270|-555798|16|470|47|298|164|0|96|72|0|298|976|386|
|prov_off|256|136|16|8624|3693152|4470|1804|-834720|16|471|48|440|166|0|190|104|0|440|1360|444|

## By initial credit and reward

### Initial 800, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|288|131648|352|0|-51200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|0|0|416|161024|288|0|-51200|0|177|28|0|0|0|0|0|0|0|0|0|
|table_repair|64|0|0|904|267296|170|48|-51068|4|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|0|0|966|278184|180|82|-50372|24|371|30|0|0|0|0|0|0|0|0|0|
|compact_fixed|64|0|0|988|282088|180|82|-50124|26|395|30|0|0|0|0|0|0|0|0|0|
|compact_evidence|64|0|0|988|282088|180|82|-50124|26|415|30|0|0|0|0|0|0|0|0|0|
|prov_one|64|0|0|816|249956|168|46|-51186|4|454|31|0|0|0|0|0|0|0|0|0|
|prov_two|64|0|0|816|249956|168|46|-51186|4|454|31|0|0|0|0|0|0|0|0|0|
|prov_off|64|0|0|816|249956|168|46|-51186|4|454|31|0|0|0|0|0|0|0|0|0|

### Initial 800, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|744|324384|808|0|-51200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|20|6|1568|574304|666|250|-28304|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|20|16|2078|724164|612|486|-12990|2|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|26|22|2076|683544|720|290|2928|2|377|36|76|48|0|24|0|12|0|0|0|
|compact_fixed|64|16|16|1924|663296|720|294|-11112|8|409|44|46|30|0|4|20|6|0|0|0|
|compact_evidence|64|20|20|2018|683056|698|292|-3940|8|430|45|52|38|0|0|18|6|0|0|0|
|prov_one|64|14|14|1934|689128|608|288|-18736|12|470|47|42|30|0|8|12|2|38|60|30|
|prov_two|64|10|10|1828|660704|572|288|-23028|12|470|47|34|20|0|8|8|0|34|112|50|
|prov_off|64|8|8|1664|605180|534|294|-24918|12|469|46|24|14|0|6|8|0|24|80|36|

### Initial 30000, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-493776|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|64|0|3072|1129264|1148|700|-318308|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|0|3072|1085240|916|788|-284000|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|64|0|3072|1020840|1112|424|-262188|0|377|36|140|88|0|40|0|16|0|0|0|
|compact_fixed|64|64|0|3072|1109240|1380|344|-320592|0|409|44|136|104|0|20|52|16|0|0|0|
|compact_evidence|64|64|0|3072|1050608|1124|292|-277708|0|432|47|128|116|0|12|44|12|0|0|0|
|prov_one|64|64|0|3072|1148288|1164|380|-328668|0|470|47|132|104|0|28|32|4|132|224|104|
|prov_two|64|64|0|3072|1208968|1252|468|-363672|0|470|47|132|72|0|44|32|0|132|432|168|
|prov_off|64|64|0|3072|1419008|1884|732|-502188|0|471|48|208|76|0|92|48|0|208|640|204|

### Initial 30000, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-248016|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|64|8|3072|1129264|1148|700|-72548|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|16|3072|1085240|916|788|-38240|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|64|26|3072|1020840|1112|424|-16428|0|377|36|140|88|0|40|0|16|0|0|0|
|compact_fixed|64|64|16|3072|1109240|1380|344|-74832|0|409|44|136|104|0|20|52|16|0|0|0|
|compact_evidence|64|64|20|3072|1050608|1124|292|-31948|0|432|47|128|116|0|12|44|12|0|0|0|
|prov_one|64|64|14|3072|1148288|1164|380|-82908|0|470|47|132|104|0|28|32|4|132|224|104|
|prov_two|64|64|10|3072|1208968|1252|468|-117912|0|470|47|132|72|0|44|32|0|132|432|168|
|prov_off|64|64|8|3072|1419008|1884|732|-256428|0|471|48|208|76|0|92|48|0|208|640|204|

## Fully funded reward180 cohorts

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-248016|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|64|8|3072|1129264|1148|700|-72548|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|16|3072|1085240|916|788|-38240|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|64|26|3072|1020840|1112|424|-16428|0|377|36|140|88|0|40|0|16|0|0|0|
|compact_fixed|64|64|16|3072|1109240|1380|344|-74832|0|409|44|136|104|0|20|52|16|0|0|0|
|compact_evidence|64|64|20|3072|1050608|1124|292|-31948|0|432|47|128|116|0|12|44|12|0|0|0|
|prov_one|64|64|14|3072|1148288|1164|380|-82908|0|470|47|132|104|0|28|32|4|132|224|104|
|prov_two|64|64|10|3072|1208968|1252|468|-117912|0|470|47|132|72|0|44|32|0|132|432|168|
|prov_off|64|64|8|3072|1419008|1884|732|-256428|0|471|48|208|76|0|92|48|0|208|640|204|

### clean

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|8|384|105928|56|0|13184|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|8|384|95624|16|0|20456|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|8|384|91976|16|0|22280|0|370|29|0|0|0|0|0|0|0|0|0|
|compact_fixed|8|8|8|384|91816|16|0|22360|0|394|29|0|0|0|0|0|0|0|0|0|
|compact_evidence|8|8|8|384|91816|16|0|22360|0|414|29|0|0|0|0|0|0|0|0|0|
|prov_one|8|8|8|384|98728|16|0|18904|0|453|30|0|0|0|0|0|0|0|0|0|
|prov_two|8|8|8|384|98728|16|0|18904|0|453|30|0|0|0|0|0|0|0|0|0|
|prov_off|8|8|8|384|98728|16|0|18904|0|453|30|0|0|0|0|0|0|0|0|0|

### quad_grow

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|119112|112|32|3624|0|377|36|16|16|0|0|0|0|0|0|0|
|compact_fixed|8|8|4|384|126712|128|32|-1024|0|408|43|16|16|0|0|0|0|0|0|0|
|compact_evidence|8|8|4|384|123696|112|32|1332|0|429|44|16|16|0|0|0|0|0|0|0|
|prov_one|8|8|4|384|133832|112|32|-3736|0|468|45|16|16|0|0|0|0|16|32|16|
|prov_two|8|8|2|384|138560|112|32|-6100|0|468|45|16|16|0|0|0|0|16|64|32|
|prov_off|8|8|0|384|180360|232|88|-33360|0|470|47|32|16|0|8|0|0|32|116|40|

### simplify

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|158096|172|156|-19048|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|131256|160|48|-4992|0|377|36|24|24|0|0|0|0|0|0|0|
|compact_fixed|8|8|0|384|143448|184|48|-12360|0|408|43|24|24|0|0|0|0|0|0|0|
|compact_evidence|8|8|0|384|139136|160|48|-8932|0|429|44|24|24|0|0|0|0|0|0|0|
|prov_one|8|8|0|384|150952|160|48|-14840|0|468|45|24|24|0|0|0|0|24|48|24|
|prov_two|8|8|0|384|157680|160|48|-18204|0|468|45|24|24|0|0|0|0|24|96|48|
|prov_off|8|8|0|384|215680|328|136|-56108|0|470|47|44|20|0|16|0|0|44|152|52|

### quad_local

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|159144|384|0|-30808|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145704|156|100|-12004|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|140744|128|112|-8040|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|122120|120|40|1696|0|377|36|16|16|0|0|0|0|0|0|0|
|compact_fixed|8|8|4|384|129768|136|40|-2976|0|408|43|16|16|0|0|0|0|0|0|0|
|compact_evidence|8|8|4|384|126696|120|40|-592|0|429|44|16|16|0|0|0|0|0|0|0|
|prov_one|8|8|2|384|135496|120|40|-4992|0|468|45|16|16|0|0|0|0|16|20|16|
|prov_two|8|8|0|384|140616|120|40|-7552|0|468|45|16|16|0|0|0|0|16|52|32|
|prov_off|8|8|0|384|186040|252|108|-37260|0|470|47|32|16|0|12|0|0|32|92|36|

### holdout_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|0|384|145696|200|104|-14332|0|377|36|20|0|0|20|0|0|0|0|0|
|compact_fixed|8|8|0|384|140344|192|32|-11232|0|409|44|16|16|0|0|16|0|0|0|0|
|compact_evidence|8|8|0|384|139240|184|32|-10256|0|430|45|16|16|0|0|16|0|0|0|0|
|prov_one|8|8|0|384|152024|188|44|-16860|0|469|46|16|16|0|0|16|0|16|24|16|
|prov_two|8|8|0|384|167600|220|76|-26344|0|469|46|16|4|0|4|16|0|16|56|16|
|prov_off|8|8|0|384|191848|304|96|-42920|0|471|48|24|8|0|8|24|0|24|64|20|

### train_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|0|384|145696|200|104|-14332|0|377|36|20|0|0|20|0|0|0|0|0|
|compact_fixed|8|8|0|384|140344|192|32|-11232|0|409|44|16|16|0|0|16|0|0|0|0|
|compact_evidence|8|8|0|384|139240|184|32|-10256|0|430|45|16|16|0|0|16|0|0|0|0|
|prov_one|8|8|0|384|152024|188|44|-16860|0|469|46|16|16|0|0|16|0|16|24|16|
|prov_two|8|8|0|384|167600|220|76|-26344|0|469|46|16|4|0|4|16|0|16|56|16|
|prov_off|8|8|0|384|191848|304|96|-42920|0|471|48|24|8|0|8|24|0|24|64|20|

### shared_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|159048|384|0|-30760|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145656|156|100|-11980|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137352|120|104|-5920|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|122664|120|40|1424|0|377|36|16|16|0|0|0|0|0|0|0|
|compact_fixed|8|8|0|384|180680|320|104|-38184|0|409|44|20|0|0|20|20|0|0|0|0|
|compact_evidence|8|8|4|384|127376|120|40|-932|0|429|44|16|16|0|0|0|0|0|0|0|
|prov_one|8|8|0|384|153072|168|72|-16324|0|470|47|20|12|0|8|0|0|20|36|12|
|prov_two|8|8|0|384|160160|180|84|-20504|0|470|47|20|8|0|12|0|0|20|56|20|
|prov_off|8|8|0|384|176480|224|96|-30996|0|470|47|28|8|0|16|0|0|28|100|32|

### alias

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|164424|384|0|-33448|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|150504|156|100|-14404|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|142232|120|104|-8360|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|2|384|142320|184|56|-11796|0|377|36|28|16|0|0|0|16|0|0|0|
|compact_fixed|8|8|0|384|156128|212|56|-20184|0|408|43|28|16|0|0|0|16|0|0|0|
|compact_evidence|8|8|0|384|163408|228|68|-24672|0|432|47|24|12|0|12|12|12|0|0|0|
|prov_one|8|8|0|384|172160|212|100|-28200|0|470|47|24|4|0|20|0|4|24|40|4|
|prov_two|8|8|0|384|178024|224|112|-31768|0|468|45|24|0|0|24|0|0|24|52|4|
|prov_off|8|8|0|384|178024|224|112|-31768|0|468|45|24|0|0|24|0|0|24|52|4|

### Price 6

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|1536|638128|1536|0|-51816|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|32|32|4|1536|564632|574|350|-9296|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|32|32|12|1536|542620|458|394|2406|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|32|32|22|1536|510420|556|212|17918|0|377|36|70|44|0|20|0|8|0|0|0|
|compact_fixed|32|32|12|1536|554620|690|172|-4986|0|409|44|68|52|0|10|26|8|0|0|0|
|compact_evidence|32|32|16|1536|525304|562|146|10440|0|432|47|64|58|0|6|22|6|0|0|0|
|prov_one|32|32|10|1536|574144|582|190|-14100|0|470|47|66|52|0|14|16|2|66|112|52|
|prov_two|32|32|6|1536|604484|626|234|-29534|0|470|47|66|36|0|22|16|0|66|216|84|
|prov_off|32|32|4|1536|709504|942|366|-83940|0|471|48|104|38|0|46|24|0|104|320|102|

### Price 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|failed|alternate|alias disagreements|provisional starts|trials|confirmations|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|1536|638128|1536|0|-196200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|32|32|4|1536|564632|574|350|-63252|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|32|32|4|1536|542620|458|394|-40646|0|188|27|0|0|0|0|0|0|0|0|0|
|cheap_cool|32|32|4|1536|510420|556|212|-34346|0|377|36|70|44|0|20|0|8|0|0|0|
|compact_fixed|32|32|4|1536|554620|690|172|-69846|0|409|44|68|52|0|10|26|8|0|0|0|
|compact_evidence|32|32|4|1536|525304|562|146|-42388|0|432|47|64|58|0|6|22|6|0|0|0|
|prov_one|32|32|4|1536|574144|582|190|-68808|0|470|47|66|52|0|14|16|2|66|112|52|
|prov_two|32|32|4|1536|604484|626|234|-88378|0|470|47|66|36|0|22|16|0|66|216|84|
|prov_off|32|32|4|1536|709504|942|366|-172488|0|471|48|104|38|0|46|24|0|104|320|102|

Pairwise private-net wins in 64 matched high-credit reward180 worlds: {"prov_one":{"direct":62,"memo":28,"table_repair":16,"cheap_cool":4,"compact_fixed":10,"compact_evidence":2,"prov_two":52,"prov_off":52},"prov_two":{"direct":48,"memo":24,"table_repair":12,"cheap_cool":0,"compact_fixed":8,"compact_evidence":2,"prov_one":0,"prov_off":40}}. Confirmation compares against actual production feedback and incumbent (not merely repeated agreement), requires distinct input for two-confirmation variant. This is authored finite-state evidence management, not acquired economic decision policy. No expiry or dynamic threshold, one failed eligible prediction discards candidate, fixed gate and cooldown. Provisional trials add evaluation and dispatch cost, may delay correct-model adoption. Alias validation is not a proof of universal correctness. Continue with explicit paid policy selection: compare marginal diagnostic return from sensed credits and bounded trial exposure against simple local repair; avoid adding fixed elaborate rules unless matched results justify. B3/B4 NOT_MET. Historical observer regression unresolved.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46799191067/job/143180951559
