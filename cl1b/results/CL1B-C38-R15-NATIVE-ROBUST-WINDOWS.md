# C38-R15 native robust windows results

NATIVE_CI_OBSERVED. Tested commit 00b3066b1f015405850e92e395e680de3d7c4b25; run46797560784 job143175311490 success 2026-12-02 02:47 UTC. Frozen protocol d9e314ba8acbc89be5305efa746d4ca24f1a975a. All2048 native log rows parsed, 98304 offered tasks, unequal realized exposure. All formal outputs audited, zero wrong formal outputs admitted. Strict=48 receipts and final private credit>=initial. Fully funded worlds all complete. Admitted starts are proposals before rebuild; robust_off suppresses installation. Broad coefficient audit excludes alias residual; alias disagreements separately audit full target only in alias regime. Failed and alternate markers count guest-written events, legacy degree_adapt does not emit failure marker (zero is not absence of failed diagnoses). No independent full native replay. 256 separate high-credit subset preflight worlds passed frozen checks; not counted as native. No kernel changes. Capacity560 instead of prior500; not an equal fixed-capacity comparison with R14.

## Aggregate

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|256|128|0|7176|3008544|7304|0|-844192|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|256|148|14|8128|2993856|3250|1650|-470360|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|256|148|32|9126|3161940|2614|2110|-386298|6|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|256|154|48|9146|3050752|3644|1210|-384784|24|364|36|488|224|0|32|192|16|0|0|44|
|robust|256|146|40|9070|3199988|4326|1072|-505562|32|513|37|384|248|0|32|216|16|108|188|38|
|robust_cool|256|146|40|9044|3081252|3676|1064|-415662|34|524|37|320|246|0|32|214|16|44|124|38|
|robust_off|256|136|16|8746|3954648|7258|1982|-1099700|34|524|37|744|698|0|104|594|0|44|260|110|
|cheap_cool|256|154|48|9186|3003408|3124|1220|-326060|26|377|36|356|224|0|32|192|16|104|0|44|

## By initial credit and reward

### Initial 800, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|288|131648|352|0|-51200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|0|0|416|161024|288|0|-51200|0|177|28|0|0|0|0|0|0|0|0|0|
|table_repair|64|0|0|904|267296|170|48|-51068|4|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|64|0|0|972|279344|180|82|-50352|24|358|30|0|0|0|0|0|0|0|0|0|
|robust|64|0|0|972|279344|180|82|-50352|24|506|30|0|0|0|0|0|0|0|0|0|
|robust_cool|64|0|0|966|278184|180|82|-50372|24|517|30|0|0|0|0|0|0|0|0|0|
|robust_off|64|0|0|966|278184|180|82|-50372|24|517|30|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|0|0|966|278184|180|82|-50372|24|371|30|0|0|0|0|0|0|0|0|0|

### Initial 800, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|744|324384|808|0|-51200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|20|6|1568|574304|666|250|-28304|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|20|16|2078|724164|612|486|-12990|2|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|64|26|22|2030|668736|728|280|1816|0|364|36|80|48|0|0|48|0|0|0|12|
|robust|64|18|16|1954|667220|746|302|-8394|8|513|37|48|40|0|0|40|0|4|20|6|
|robust_cool|64|18|16|1934|661788|736|294|-8466|10|524|37|48|38|0|0|38|0|4|20|6|
|robust_off|64|8|8|1636|581920|654|324|-21680|10|524|37|32|26|0|0|26|0|4|12|6|
|cheap_cool|64|26|22|2076|683544|720|290|2928|2|377|36|76|48|0|0|48|0|24|0|12|

### Initial 30000, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-493776|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|64|0|3072|1129264|1148|700|-318308|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|0|3072|1085240|916|788|-284000|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|64|64|0|3072|1051336|1368|424|-291004|0|364|36|204|88|0|16|72|8|0|0|16|
|robust|64|64|0|3072|1126712|1700|344|-346288|0|513|37|168|104|0|16|88|8|52|84|16|
|robust_cool|64|64|0|3072|1070640|1380|344|-301292|0|524|37|136|104|0|16|88|8|20|52|16|
|robust_off|64|64|0|3072|1547272|3212|788|-636704|0|524|37|356|336|0|52|284|0|20|124|52|
|cheap_cool|64|64|0|3072|1020840|1112|424|-262188|0|377|36|140|88|0|16|72|8|40|0|16|

### Initial 30000, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-248016|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|64|8|3072|1129264|1148|700|-72548|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|16|3072|1085240|916|788|-38240|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|64|64|26|3072|1051336|1368|424|-45244|0|364|36|204|88|0|16|72|8|0|0|16|
|robust|64|64|24|3072|1126712|1700|344|-100528|0|513|37|168|104|0|16|88|8|52|84|16|
|robust_cool|64|64|24|3072|1070640|1380|344|-55532|0|524|37|136|104|0|16|88|8|20|52|16|
|robust_off|64|64|8|3072|1547272|3212|788|-390944|0|524|37|356|336|0|52|284|0|20|124|52|
|cheap_cool|64|64|26|3072|1020840|1112|424|-16428|0|377|36|140|88|0|16|72|8|40|0|16|

## Fully funded reward180 cohorts

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-248016|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|64|64|8|3072|1129264|1148|700|-72548|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|16|3072|1085240|916|788|-38240|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|64|64|26|3072|1051336|1368|424|-45244|0|364|36|204|88|0|16|72|8|0|0|16|
|robust|64|64|24|3072|1126712|1700|344|-100528|0|513|37|168|104|0|16|88|8|52|84|16|
|robust_cool|64|64|24|3072|1070640|1380|344|-55532|0|524|37|136|104|0|16|88|8|20|52|16|
|robust_off|64|64|8|3072|1547272|3212|788|-390944|0|524|37|356|336|0|52|284|0|20|124|52|
|cheap_cool|64|64|26|3072|1020840|1112|424|-16428|0|377|36|140|88|0|16|72|8|40|0|16|

### Two single-anchor polluted regimes (16 worlds per arm)

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|16|16|0|768|317456|768|0|-61200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|16|16|0|768|290736|312|200|-23672|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|16|16|4|768|274128|240|208|-11552|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|16|16|0|768|322960|656|208|-58016|0|362|34|104|0|0|0|0|0|0|0|0|
|robust|16|16|8|768|269744|384|64|-16992|0|513|37|32|32|0|0|32|0|0|32|0|
|robust_cool|16|16|8|768|270032|384|64|-17136|0|524|37|32|32|0|0|32|0|0|32|0|
|robust_off|16|16|0|768|460832|1176|208|-154512|0|524|37|104|104|0|0|104|0|0|104|0|
|cheap_cool|16|16|0|768|291392|400|208|-28664|0|377|36|40|0|0|0|0|0|40|0|0|

### clean

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|8|384|105928|56|0|13184|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|8|384|95624|16|0|20456|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|8|384|91976|16|0|22280|0|357|29|0|0|0|0|0|0|0|0|0|
|robust|8|8|8|384|91976|16|0|22280|0|505|29|0|0|0|0|0|0|0|0|0|
|robust_cool|8|8|8|384|91976|16|0|22280|0|516|29|0|0|0|0|0|0|0|0|0|
|robust_off|8|8|8|384|91976|16|0|22280|0|516|29|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|8|384|91976|16|0|22280|0|370|29|0|0|0|0|0|0|0|0|0|

### quad_grow

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|4|384|119000|112|32|3680|0|364|36|16|16|0|0|16|0|0|0|0|
|robust|8|8|4|384|123080|128|32|792|0|513|37|16|16|0|0|16|0|0|0|0|
|robust_cool|8|8|4|384|123256|128|32|704|0|524|37|16|16|0|0|16|0|0|0|0|
|robust_off|8|8|0|384|192216|380|104|-47132|0|524|37|52|52|0|0|52|0|0|0|0|
|cheap_cool|8|8|4|384|119112|112|32|3624|0|377|36|16|16|0|0|16|0|0|0|0|

### simplify

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|158096|172|156|-19048|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|4|384|131016|160|48|-4872|0|364|36|24|24|0|16|8|8|0|0|0|
|robust|8|8|0|384|137160|184|48|-9216|0|513|37|24|24|0|16|8|8|0|0|0|
|robust_cool|8|8|0|384|137496|184|48|-9384|0|524|37|24|24|0|16|8|8|0|0|0|
|robust_off|8|8|0|384|237136|552|156|-78708|0|524|37|76|76|0|52|24|0|0|0|0|
|cheap_cool|8|8|4|384|131256|160|48|-4992|0|377|36|24|24|0|16|8|8|0|0|0|

### quad_local

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|159144|384|0|-30808|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145704|156|100|-12004|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|140744|128|112|-8040|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|4|384|121976|120|40|1768|0|364|36|16|16|0|0|16|0|0|0|0|
|robust|8|8|4|384|126072|136|40|-1128|0|513|37|16|16|0|0|16|0|0|0|0|
|robust_cool|8|8|4|384|126280|136|40|-1232|0|524|37|16|16|0|0|16|0|0|0|0|
|robust_off|8|8|0|384|194648|388|112|-48772|0|524|37|52|52|0|0|52|0|0|0|0|
|cheap_cool|8|8|4|384|122120|120|40|1696|0|377|36|16|16|0|0|16|0|0|0|0|

### holdout_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|0|384|161480|328|104|-29008|0|362|34|52|0|0|0|0|0|0|0|0|
|robust|8|8|4|384|134872|192|32|-8496|0|513|37|16|16|0|0|16|0|0|16|0|
|robust_cool|8|8|4|384|135016|192|32|-8568|0|524|37|16|16|0|0|16|0|0|16|0|
|robust_off|8|8|0|384|230416|588|104|-77256|0|524|37|52|52|0|0|52|0|0|52|0|
|cheap_cool|8|8|0|384|145696|200|104|-14332|0|377|36|20|0|0|0|0|0|20|0|0|

### train_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|0|384|161480|328|104|-29008|0|362|34|52|0|0|0|0|0|0|0|0|
|robust|8|8|4|384|134872|192|32|-8496|0|513|37|16|16|0|0|16|0|0|16|0|
|robust_cool|8|8|4|384|135016|192|32|-8568|0|524|37|16|16|0|0|16|0|0|16|0|
|robust_off|8|8|0|384|230416|588|104|-77256|0|524|37|52|52|0|0|52|0|0|52|0|
|cheap_cool|8|8|0|384|145696|200|104|-14332|0|377|36|20|0|0|0|0|0|20|0|0|

### shared_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|159048|384|0|-30760|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145656|156|100|-11980|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137352|120|104|-5920|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|4|384|122440|120|40|1536|0|364|36|16|16|0|0|16|0|0|0|0|
|robust|8|8|0|384|229152|640|104|-79380|0|512|36|52|0|0|0|0|0|52|52|0|
|robust_cool|8|8|0|384|171768|320|104|-33728|0|524|37|20|0|0|0|0|0|20|20|0|
|robust_off|8|8|0|384|171768|320|104|-33728|0|524|37|20|0|0|0|0|0|20|20|0|
|cheap_cool|8|8|4|384|122664|120|40|1424|0|377|36|16|16|0|0|16|0|0|0|0|

### alias

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|164424|384|0|-33448|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|150504|156|100|-14404|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|142232|120|104|-8360|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|8|8|2|384|141968|184|56|-11620|0|364|36|28|16|0|0|16|0|0|0|16|
|robust|8|8|0|384|149528|212|56|-16884|0|513|37|28|16|0|0|16|0|0|0|16|
|robust_cool|8|8|0|384|149832|212|56|-17036|0|524|37|28|16|0|0|16|0|0|0|16|
|robust_off|8|8|0|384|198696|380|104|-50372|0|524|37|52|52|0|0|52|0|0|0|52|
|cheap_cool|8|8|2|384|142320|184|56|-11796|0|377|36|28|16|0|0|16|0|0|0|16|

### Price 6

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|1536|638128|1536|0|-51816|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|32|32|4|1536|564632|574|350|-9296|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|32|32|12|1536|542620|458|394|2406|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|32|32|22|1536|525668|684|212|9526|0|364|36|102|44|0|8|36|4|0|0|8|
|robust|32|32|20|1536|563356|850|172|-10314|0|513|37|84|52|0|8|44|4|26|42|8|
|robust_cool|32|32|20|1536|535320|690|172|4664|0|524|37|68|52|0|8|44|4|10|26|8|
|robust_off|32|32|4|1536|773636|1606|394|-119990|0|524|37|178|168|0|26|142|0|10|62|26|
|cheap_cool|32|32|22|1536|510420|556|212|17918|0|377|36|70|44|0|8|36|4|20|0|8|

### Price 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted starts|wrong broad coefficients|linear|quadratic|down|failed|alternate|alias disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|1536|638128|1536|0|-196200|0|117|16|0|0|0|0|0|0|0|0|0|
|memo|32|32|4|1536|564632|574|350|-63252|0|179|30|0|0|0|0|0|0|0|0|0|
|table_repair|32|32|4|1536|542620|458|394|-40646|0|188|27|0|0|0|0|0|0|0|0|0|
|degree_adapt|32|32|4|1536|525668|684|212|-54770|0|364|36|102|44|0|8|36|4|0|0|8|
|robust|32|32|4|1536|563356|850|172|-90214|0|513|37|84|52|0|8|44|4|26|42|8|
|robust_cool|32|32|4|1536|535320|690|172|-60196|0|524|37|68|52|0|8|44|4|10|26|8|
|robust_off|32|32|4|1536|773636|1606|394|-270954|0|524|37|178|168|0|26|142|0|10|62|26|
|cheap_cool|32|32|4|1536|510420|556|212|-34346|0|377|36|70|44|0|8|36|4|20|0|8|

Robust_cool wins private net vs comparator in number of 64 matched high-credit reward180 worlds: {"direct":58,"memo":44,"table_repair":36,"degree_adapt":16,"robust":8,"robust_off":48,"cheap_cool":16}. Alternate-window recovery works on contaminated first training/holdout anchors, not on shared remote8; cooldown reduces retry exposure in common-mode failure but also delays response to future valid changes. Alias proves finite verification may admit globally wrong model while formal outputs remain safe through buyer verification. Larger graph footprint and higher budget gate are substantial costs. No universal superiority, no arbitrary model family discovery. Next: stop enlarging unrolled diagnostics; develop compact reusable metered sampling/evaluation routine and adaptive evidence selection using measured disagreement and cost, with explicit unsampled-range uncertainty and independent verified publication. Prioritize mechanism that selects an economical computation representation rather than accumulating hand-authored heuristics. Resolve historical observer regression separately before a major stage claim. B3/B4 NOT_MET.

Actual logs: https://github.com/iFrankStudio/cioc/actions/runs/46797560784/job/143175311490
