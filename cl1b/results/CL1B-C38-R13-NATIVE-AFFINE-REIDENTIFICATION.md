# C38-R13 native affine re-identification results

NATIVE_CI_OBSERVED. Tested commit b4bbb19113e1d486027f3ccf92c4cd41835fee14; run46795782707 job143169420504 success 2026-12-02 02:32 UTC. Frozen protocol 8610339d873fe86196a181d6c451ccb1aa2544c0. All3072 native log rows parsed, 73728 offered tasks, unequal realized exposure. All formal outputs checked independently; no incorrect formal output admitted. Strict=24 receipts and private net>=0. All fully funded worlds complete. Refit admitted model starts counted by marker before rebuilding, not guaranteed completed installation; off proposes but does not install. Wrong broad proposal compares proposed intercept and slope to actual broad function, excludes genuine local exceptions. Layer offset-only observer not comparable under slope changes, omitted. No independent full native trace replay. 128 separate high-credit price100/reward180 instruction subset preflight worlds verified correctness and frozen refit_each assertions, not counted as native runs. No kernel changes.

## Aggregate

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|384|192|96|5536|1735904|5712|0|-278768|16|102|14|0|0|NA|0|0|
|memo|384|196|100|5960|1853992|3548|1140|-215092|32|166|30|0|0|NA|0|0|
|table_repair|384|216|76|6248|1877160|2634|1940|-144640|74|173|25|0|0|NA|0|0|
|layer_budget|384|184|60|5778|2218776|5390|1348|-546292|64|321|39|1136|60|NA|1246|110|
|refit_trigger|384|226|118|6306|1749840|2998|928|-82964|74|365|34|306|302|0|460|154|
|refit_each|384|222|120|6416|1722860|3150|606|-70286|64|355|34|416|408|0|598|182|
|refit_off|384|192|52|5950|2170816|5290|1682|-475172|76|365|34|644|638|0|824|180|
|refit_cheap|384|220|112|6456|1819704|3162|1172|-113484|68|261|30|432|244|0|532|100|

## By liquidity/reward

### Initial 240, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|128|41920|192|0|-15360|0|102|14|0|0|NA|0|0|
|memo|64|0|0|192|55808|144|0|-14112|16|156|20|0|0|NA|0|0|
|table_repair|64|2|0|190|54892|110|14|-12146|32|173|25|0|0|NA|0|0|
|layer_budget|64|4|0|322|80024|124|28|-11596|32|308|26|0|0|NA|2|2|
|refit_trigger|64|4|4|322|79448|124|28|-11308|32|357|26|0|0|0|0|0|
|refit_each|64|4|4|322|79448|124|28|-11308|32|346|25|0|0|0|24|24|
|refit_off|64|4|4|322|79448|124|28|-11308|32|357|26|0|0|0|0|0|
|refit_cheap|64|4|4|322|79448|124|28|-11308|32|257|26|0|0|0|0|0|

### Initial 240, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|32|32|800|252240|832|0|6840|0|102|14|0|0|NA|0|0|
|memo|64|24|24|808|230848|428|60|15760|0|166|30|0|0|NA|0|0|
|table_repair|64|20|20|668|198984|290|194|15968|32|173|25|0|0|NA|0|0|
|layer_budget|64|12|12|468|142840|292|54|8028|32|316|34|50|8|NA|54|4|
|refit_trigger|64|26|26|678|194304|374|94|19604|32|365|34|42|42|0|42|0|
|refit_each|64|26|26|676|187996|390|54|22302|32|355|34|54|54|0|54|0|
|refit_off|64|8|8|478|152736|332|92|4640|32|365|34|32|32|0|40|8|
|refit_cheap|64|28|28|728|205420|366|126|23094|32|261|30|48|34|0|60|12|

### Initial 800, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|496|162496|544|0|-49984|16|102|14|0|0|NA|0|0|
|memo|64|8|0|724|209104|424|48|-48264|16|166|30|0|0|NA|0|0|
|table_repair|64|16|0|920|243368|282|164|-42312|10|173|25|0|0|NA|0|0|
|layer_budget|64|16|0|856|232728|316|118|-43596|0|316|34|28|4|NA|82|54|
|refit_trigger|64|16|4|822|219448|346|106|-40536|0|365|34|24|20|0|48|24|
|refit_each|64|16|4|986|254512|376|120|-41848|0|355|34|28|28|0|116|88|
|refit_off|64|16|4|814|217856|344|106|-40528|2|365|34|24|20|0|48|24|
|refit_cheap|64|16|4|944|244040|328|138|-40524|4|261|30|24|16|0|48|24|

### Initial 800, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|32|32|1040|326480|1072|0|-11080|0|102|14|0|0|NA|0|0|
|memo|64|36|36|1164|352888|664|168|4244|0|166|30|0|0|NA|0|0|
|table_repair|64|50|28|1398|418396|568|440|17946|0|173|25|0|0|NA|0|0|
|layer_budget|64|24|24|1060|337680|626|172|-2696|0|317|35|114|16|NA|164|50|
|refit_trigger|64|52|40|1412|394208|610|276|32308|10|365|34|48|48|0|178|130|
|refit_each|64|48|44|1360|368520|668|156|31120|0|355|34|86|78|0|156|70|
|refit_off|64|36|16|1264|393960|722|328|5120|10|365|34|60|58|0|208|148|
|refit_cheap|64|44|36|1390|391372|640|272|25262|0|261|30|80|50|0|144|64|

### Initial 30000, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|1536|476384|1536|0|-166032|0|102|14|0|0|NA|0|0|
|memo|64|64|0|1536|502672|944|432|-147800|0|166|30|0|0|NA|0|0|
|table_repair|64|64|0|1536|480760|692|564|-123488|0|173|25|0|0|NA|0|0|
|layer_budget|64|64|0|1536|712752|2016|488|-309656|0|321|39|472|16|NA|472|0|
|refit_trigger|64|64|4|1536|431216|772|212|-102956|0|365|34|96|96|0|96|0|
|refit_each|64|64|4|1536|416192|796|124|-96716|0|355|34|124|124|0|124|0|
|refit_off|64|64|4|1536|663408|1884|564|-277988|0|365|34|264|264|0|264|0|
|refit_cheap|64|64|4|1536|449712|852|304|-116444|0|261|30|140|72|0|140|0|

### Initial 30000, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|32|1536|476384|1536|0|-43152|0|102|14|0|0|NA|0|0|
|memo|64|64|40|1536|502672|944|432|-24920|0|166|30|0|0|NA|0|0|
|table_repair|64|64|28|1536|480760|692|564|-608|0|173|25|0|0|NA|0|0|
|layer_budget|64|64|24|1536|712752|2016|488|-186776|0|321|39|472|16|NA|472|0|
|refit_trigger|64|64|40|1536|431216|772|212|19924|0|365|34|96|96|0|96|0|
|refit_each|64|64|38|1536|416192|796|124|26164|0|355|34|124|124|0|124|0|
|refit_off|64|64|16|1536|663408|1884|564|-155108|0|365|34|264|264|0|264|0|
|refit_cheap|64|64|36|1536|449712|852|304|6436|0|261|30|140|72|0|140|0|

## Fully funded reward180 cohorts

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|32|1536|476384|1536|0|-43152|0|102|14|0|0|NA|0|0|
|memo|64|64|40|1536|502672|944|432|-24920|0|166|30|0|0|NA|0|0|
|table_repair|64|64|28|1536|480760|692|564|-608|0|173|25|0|0|NA|0|0|
|layer_budget|64|64|24|1536|712752|2016|488|-186776|0|321|39|472|16|NA|472|0|
|refit_trigger|64|64|40|1536|431216|772|212|19924|0|365|34|96|96|0|96|0|
|refit_each|64|64|38|1536|416192|796|124|26164|0|355|34|124|124|0|124|0|
|refit_off|64|64|16|1536|663408|1884|564|-155108|0|365|34|264|264|0|264|0|
|refit_cheap|64|64|36|1536|449712|852|304|6436|0|261|30|140|72|0|140|0|

### All five slope-changing regimes (40 matched worlds per arm)

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|40|20|960|297704|960|0|-26952|0|102|14|0|0|NA|0|0|
|memo|40|40|20|960|340152|680|360|-33336|0|166|30|0|0|NA|0|0|
|table_repair|40|40|10|960|333816|544|464|-22960|0|173|25|0|0|NA|0|0|
|layer_budget|40|40|0|960|577592|1888|464|-216080|0|321|39|448|0|NA|448|0|
|refit_trigger|40|40|20|960|297048|620|172|-8604|0|365|34|80|80|0|80|0|
|refit_each|40|40|18|960|282920|628|100|-1964|0|355|34|100|100|0|100|0|
|refit_off|40|40|0|960|492432|1560|464|-156116|0|365|34|220|220|0|220|0|
|refit_cheap|40|40|16|960|317720|716|264|-24028|0|261|30|124|56|0|124|0|

### clean

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59496|192|0|-5368|0|102|14|0|0|NA|0|0|
|memo|8|8|8|192|47208|64|0|7560|0|166|30|0|0|NA|0|0|
|table_repair|8|8|8|192|39112|16|0|14152|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|8|192|38376|16|0|14520|0|307|25|0|0|NA|0|0|
|refit_trigger|8|8|8|192|37224|16|0|15096|0|356|25|0|0|0|0|0|
|refit_each|8|8|8|192|37224|16|0|15096|0|346|25|0|0|0|0|0|
|refit_off|8|8|8|192|37224|16|0|15096|0|356|25|0|0|0|0|0|
|refit_cheap|8|8|8|192|37224|16|0|15096|0|256|25|0|0|0|0|0|

### fixed

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59688|192|0|-5464|0|102|14|0|0|NA|0|0|
|memo|8|8|8|192|47336|64|0|7496|0|166|30|0|0|NA|0|0|
|table_repair|8|8|8|192|41336|24|8|12616|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|8|192|46296|48|8|8864|0|314|32|8|0|NA|8|0|
|refit_trigger|8|8|8|192|39592|24|8|13488|0|357|26|0|0|0|0|0|
|refit_each|8|8|8|192|44552|56|8|9312|0|353|32|8|8|0|8|0|
|refit_off|8|8|8|192|39592|24|8|13488|0|357|26|0|0|0|0|0|
|refit_cheap|8|8|8|192|39592|24|8|13488|0|257|26|0|0|0|0|0|

### offset

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59496|192|0|-5368|0|102|14|0|0|NA|0|0|
|memo|8|8|4|192|67976|136|72|-6640|0|166|30|0|0|NA|0|0|
|table_repair|8|8|2|192|66496|108|92|-4416|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|8|192|50488|64|16|5920|0|316|34|16|16|NA|16|0|
|refit_trigger|8|8|4|192|57352|112|32|-56|0|363|32|16|16|0|16|0|
|refit_each|8|8|4|192|51496|96|16|3720|0|353|32|16|16|0|16|0|
|refit_off|8|8|0|192|94160|284|92|-27576|0|363|32|44|44|0|44|0|
|refit_cheap|8|8|4|192|55176|96|32|1880|0|261|30|16|16|0|16|0|

### slope

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59496|192|0|-5368|0|102|14|0|0|NA|0|0|
|memo|8|8|4|192|67976|136|72|-6640|0|166|30|0|0|NA|0|0|
|table_repair|8|8|2|192|66496|108|92|-4416|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|0|192|116200|384|92|-43896|0|321|39|92|0|NA|92|0|
|refit_trigger|8|8|4|192|57352|112|32|-56|0|363|32|16|16|0|16|0|
|refit_each|8|8|4|192|51496|96|16|3720|0|353|32|16|16|0|16|0|
|refit_off|8|8|0|192|94160|284|92|-27576|0|363|32|44|44|0|44|0|
|refit_cheap|8|8|4|192|55176|96|32|1880|0|261|30|16|16|0|16|0|

### mixed

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59496|192|0|-5368|0|102|14|0|0|NA|0|0|
|memo|8|8|4|192|67976|136|72|-6640|0|166|30|0|0|NA|0|0|
|table_repair|8|8|2|192|66496|108|92|-4416|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|0|192|114288|372|92|-42304|0|321|39|88|0|NA|88|0|
|refit_trigger|8|8|4|192|57352|112|32|-56|0|363|32|16|16|0|16|0|
|refit_each|8|8|4|192|51496|96|16|3720|0|353|32|16|16|0|16|0|
|refit_off|8|8|0|192|94160|284|92|-27576|0|363|32|44|44|0|44|0|
|refit_cheap|8|8|4|192|55176|96|32|1880|0|261|30|16|16|0|16|0|

### slope_local

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59688|192|0|-5464|0|102|14|0|0|NA|0|0|
|memo|8|8|4|192|68200|136|72|-6752|0|166|30|0|0|NA|0|0|
|table_repair|8|8|2|192|67784|112|96|-5272|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|0|192|117864|388|96|-44940|0|321|39|92|0|NA|92|0|
|refit_trigger|8|8|4|192|59272|120|40|-1440|0|363|32|16|16|0|16|0|
|refit_each|8|8|2|192|66088|176|32|-7816|0|353|32|32|32|0|32|0|
|refit_off|8|8|0|192|95520|288|96|-28468|0|363|32|44|44|0|44|0|
|refit_cheap|8|8|4|192|57096|104|40|496|0|261|30|16|16|0|16|0|

### slope_anchor

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59496|192|0|-5368|0|102|14|0|0|NA|0|0|
|memo|8|8|4|192|67976|136|72|-6640|0|166|30|0|0|NA|0|0|
|table_repair|8|8|2|192|66496|108|92|-4416|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|0|192|114712|372|92|-42516|0|321|39|88|0|NA|88|0|
|refit_trigger|8|8|4|192|62280|144|32|-4216|0|365|34|16|16|0|16|0|
|refit_each|8|8|4|192|56424|128|16|-440|0|355|34|16|16|0|16|0|
|refit_off|8|8|0|192|107712|372|92|-39016|0|365|34|44|44|0|44|0|
|refit_cheap|8|8|2|192|80168|240|92|-18248|0|260|29|44|0|0|44|0|

### slope_moving

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|59528|192|0|-5384|0|102|14|0|0|NA|0|0|
|memo|8|8|4|192|68024|136|72|-6664|0|166|30|0|0|NA|0|0|
|table_repair|8|8|2|192|66544|108|92|-4440|0|173|25|0|0|NA|0|0|
|layer_budget|8|8|0|192|114528|372|92|-42424|0|321|39|88|0|NA|88|0|
|refit_trigger|8|8|4|192|60792|132|36|-2836|0|365|34|16|16|0|16|0|
|refit_each|8|8|4|192|57416|132|20|-1148|0|355|34|20|20|0|20|0|
|refit_off|8|8|0|192|100880|332|92|-33480|0|365|34|44|44|0|44|0|
|refit_cheap|8|8|2|192|70104|180|68|-10036|0|261|30|32|8|0|32|0|

### Price 6

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|32|768|238192|768|0|14520|0|102|14|0|0|NA|0|0|
|memo|32|32|20|768|251336|472|216|9724|0|166|30|0|0|NA|0|0|
|table_repair|32|32|20|768|240380|346|282|15958|0|173|25|0|0|NA|0|0|
|layer_budget|32|32|12|768|356376|1008|244|-46012|0|321|39|236|8|NA|236|0|
|refit_trigger|32|32|32|768|215608|386|106|28104|0|365|34|48|48|0|48|0|
|refit_each|32|32|30|768|208096|398|62|31788|0|355|34|62|62|0|62|0|
|refit_off|32|32|8|768|331704|942|282|-33280|0|365|34|132|132|0|132|0|
|refit_cheap|32|32|28|768|224856|426|152|23240|0|261|30|70|36|0|70|0|

### Price 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|admitted model starts|wrong broad proposals (refit only)|senses|low checks|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|768|238192|768|0|-57672|0|102|14|0|0|NA|0|0|
|memo|32|32|20|768|251336|472|216|-34644|0|166|30|0|0|NA|0|0|
|table_repair|32|32|8|768|240380|346|282|-16566|0|173|25|0|0|NA|0|0|
|layer_budget|32|32|12|768|356376|1008|244|-140764|0|321|39|236|8|NA|236|0|
|refit_trigger|32|32|8|768|215608|386|106|-8180|0|365|34|48|48|0|48|0|
|refit_each|32|32|8|768|208096|398|62|-5624|0|355|34|62|62|0|62|0|
|refit_off|32|32|8|768|331704|942|282|-121828|0|365|34|132|132|0|132|0|
|refit_cheap|32|32|8|768|224856|426|152|-16804|0|261|30|70|36|0|70|0|

Refit_each wins private net over other arm in number of 64 matched high-credit reward180 worlds: {"direct":58,"memo":40,"table_repair":38,"layer_budget":54,"refit_trigger":40,"refit_off":48,"refit_cheap":40}. Compare equal-work cohorts. Pair consensus tolerates one corrupted anchor in this authored family, not two contaminated pairs or nonlinear aliases. Initial anchor0/1 clean; no robustness to initially corrupted training. Both diagnostic gates and family fixed by researcher. Refit rebuilds materialized table and discards previous exceptions, even if proposed broad model unchanged; that cost matters under local-only errors. Repeated diagnostic purchases can exceed savings, especially expensive queries and clustered workload. No unlimited sustainability from finite buyer transfers. Next: avoid repeated unchanged re-identification, implement economically adaptive selection using observed paid query/production cost and error coverage, compare against robust and cheap fixed policies under same liquidity. More importantly evaluate whether native individual can synthesize/select a new hypothesis family from paid evidence rather than continue optimizing one affine prior; freeze polynomial-vs-affine identification with held-out and alias controls after cost gate. Historical observer failures unresolved. B3/B4 NOT_MET.

Actual logs: https://github.com/iFrankStudio/cioc/actions/runs/46795782707/job/143169420504
