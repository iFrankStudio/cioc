# C38-R19 native shadow return results

NATIVE_CI_OBSERVED. Tested commit 9d42f50884e6bab747ca441584a9a5c9af53dd3c; run46801943280 job143190304405 success 2026-12-02 03:22 UTC. Frozen protocol 5718e336612c104ccd03a2731315fae2b8daf080. All1792 native rows parsed,86016 offered opportunities, unequal realized exposure. Native formal output, ledger, sale count, unchanged graph constraints passed. All high-credit worlds complete. Strict=48 receipts and final private credits>=initial. No kernel changes; capacity640/shared64, not previous tight cap. Separately replayed96 high-credit price100/reward180 subset cases with independent shadow table and signed debt audit, all assertions passed, peak490; not full independent native trace replay.

## Aggregate

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|256|128|0|7176|3008544|7304|0|-844192|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|256|148|14|8128|2993856|3250|1650|-470360|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|256|148|32|9126|3161940|2614|2110|-386298|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|256|154|48|9186|3003408|3124|1220|-326060|377|36|356|224|0|44|0|0|0|0|0|0|0|
|shadow_adapt|256|138|16|8696|3269308|3094|1430|-537966|490|51|290|206|0|36|173528|544|26|426|4124|24540|0|
|shadow_force|256|144|28|8712|3162052|2976|1112|-475486|489|50|340|216|0|38|203160|842|10|0|4140|39584|0|
|shadow_credit_off|256|138|16|8696|3269308|3094|1430|-537966|490|51|290|206|0|36|173528|544|26|426|4124|24540|0|

## By initial credit and reward

### Initial 800, reward 100

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|288|131648|352|0|-51200|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|64|0|0|416|161024|288|0|-51200|177|28|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|64|0|0|904|267296|170|48|-51068|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|0|0|966|278184|180|82|-50372|371|30|0|0|0|0|0|0|0|0|0|0|0|
|shadow_adapt|64|0|0|848|256328|170|46|-51184|470|31|0|0|0|0|0|0|0|0|0|0|0|
|shadow_force|64|0|0|848|256328|170|46|-51184|470|31|0|0|0|0|0|0|0|0|0|0|0|
|shadow_credit_off|64|0|0|848|256328|170|46|-51184|470|31|0|0|0|0|0|0|0|0|0|0|0|

### Initial 800, reward 180

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|0|0|744|324384|808|0|-51200|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|64|20|6|1568|574304|666|250|-28304|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|64|20|16|2078|724164|612|486|-12990|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|26|22|2076|683544|720|290|2928|377|36|76|48|0|12|0|0|0|0|0|0|0|
|shadow_adapt|64|10|8|1704|615444|588|264|-24302|490|51|50|30|0|4|16856|64|2|34|444|372|0|
|shadow_force|64|16|14|1720|608764|582|218|-18046|489|50|60|40|0|6|23928|98|2|0|460|576|0|
|shadow_credit_off|64|10|8|1704|615444|588|264|-24302|490|51|50|30|0|4|16856|64|2|34|444|372|0|

### Initial 30000, reward 100

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-493776|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|64|64|0|3072|1129264|1148|700|-318308|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|0|3072|1085240|916|788|-284000|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|64|0|3072|1020840|1112|424|-262188|377|36|140|88|0|16|0|0|0|0|0|0|0|
|shadow_adapt|64|64|0|3072|1198768|1168|560|-354120|490|51|120|88|0|16|78336|240|12|196|1840|12084|0|
|shadow_force|64|64|0|3072|1148480|1112|424|-326008|489|50|140|88|0|16|89616|372|4|0|1840|19504|0|
|shadow_credit_off|64|64|0|3072|1198768|1168|560|-354120|490|51|120|88|0|16|78336|240|12|196|1840|12084|0|

### Initial 30000, reward 180

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-248016|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|64|64|8|3072|1129264|1148|700|-72548|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|16|3072|1085240|916|788|-38240|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|64|26|3072|1020840|1112|424|-16428|377|36|140|88|0|16|0|0|0|0|0|0|0|
|shadow_adapt|64|64|8|3072|1198768|1168|560|-108360|490|51|120|88|0|16|78336|240|12|196|1840|12084|0|
|shadow_force|64|64|14|3072|1148480|1112|424|-80248|489|50|140|88|0|16|89616|372|4|0|1840|19504|0|
|shadow_credit_off|64|64|8|3072|1198768|1168|560|-108360|490|51|120|88|0|16|78336|240|12|196|1840|12084|0|

## Equal-exposure high-credit reward180

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|64|64|0|3072|1276256|3072|0|-248016|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|64|64|8|3072|1129264|1148|700|-72548|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|64|64|16|3072|1085240|916|788|-38240|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|64|64|26|3072|1020840|1112|424|-16428|377|36|140|88|0|16|0|0|0|0|0|0|0|
|shadow_adapt|64|64|8|3072|1198768|1168|560|-108360|490|51|120|88|0|16|78336|240|12|196|1840|12084|0|
|shadow_force|64|64|14|3072|1148480|1112|424|-80248|489|50|140|88|0|16|89616|372|4|0|1840|19504|0|
|shadow_credit_off|64|64|8|3072|1198768|1168|560|-108360|490|51|120|88|0|16|78336|240|12|196|1840|12084|0|

### clean

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|8|384|105928|56|0|13184|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|8|384|95624|16|0|20456|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|8|384|91976|16|0|22280|370|29|0|0|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|8|384|97352|16|0|19592|469|30|0|0|0|0|0|0|0|0|0|0|0|
|shadow_force|8|8|8|384|97352|16|0|19592|469|30|0|0|0|0|0|0|0|0|0|0|0|
|shadow_credit_off|8|8|8|384|97352|16|0|19592|469|30|0|0|0|0|0|0|0|0|0|0|0|

### quad_grow

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|119112|112|32|3624|377|36|16|16|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|146160|136|56|-11172|490|51|16|16|0|0|11216|48|0|24|244|2544|0|
|shadow_force|8|8|4|384|135472|112|32|-4556|489|50|16|16|0|0|11184|72|0|0|244|3816|0|
|shadow_credit_off|8|8|0|384|146160|136|56|-11172|490|51|16|16|0|0|11216|48|0|24|244|2544|0|

### simplify

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|158096|172|156|-19048|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|131256|160|48|-4992|377|36|24|24|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|175240|208|96|-29528|490|51|24|24|0|0|16320|60|0|48|368|3180|0|
|shadow_force|8|8|0|384|153288|160|48|-16008|489|50|24|24|0|0|16320|108|0|0|368|5724|0|
|shadow_credit_off|8|8|0|384|175240|208|96|-29528|490|51|24|24|0|0|16320|60|0|48|368|3180|0|

### quad_local

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|159144|384|0|-30808|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145704|156|100|-12004|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|140744|128|112|-8040|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|122120|120|40|1696|377|36|16|16|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|150016|144|64|-13524|490|51|16|16|0|0|10992|52|4|24|252|2544|0|
|shadow_force|8|8|2|384|138848|120|40|-6668|489|50|16|16|0|0|10976|76|4|0|252|3816|0|
|shadow_credit_off|8|8|0|384|150016|144|64|-13524|490|51|16|16|0|0|10992|52|4|24|252|2544|0|

### holdout_trap

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|0|384|145696|200|104|-14332|377|36|20|0|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|160448|184|104|-20860|489|50|16|0|0|0|8736|0|0|24|244|0|0|
|shadow_force|8|8|0|384|161968|200|104|-22468|488|49|20|0|0|0|10944|0|0|0|244|0|0|
|shadow_credit_off|8|8|0|384|160448|184|104|-20860|489|50|16|0|0|0|8736|0|0|24|244|0|0|

### train_trap

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|158728|384|0|-30600|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145368|156|100|-11836|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137064|120|104|-5776|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|0|384|145696|200|104|-14332|377|36|20|0|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|160448|184|104|-20860|489|50|16|0|0|0|8736|0|0|24|244|0|0|
|shadow_force|8|8|0|384|161968|200|104|-22468|488|49|20|0|0|0|10944|0|0|0|244|0|0|
|shadow_credit_off|8|8|0|384|160448|184|104|-20860|489|50|16|0|0|0|8736|0|0|24|244|0|0|

### shared_trap

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|159048|384|0|-30760|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|145656|156|100|-11980|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|2|384|137352|120|104|-5920|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|4|384|122664|120|40|1424|377|36|16|16|0|0|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|149664|144|64|-13348|490|51|16|16|0|0|11008|44|4|24|244|2120|0|
|shadow_force|8|8|0|384|138912|120|40|-6700|489|50|16|16|0|0|11008|64|0|0|244|3392|0|
|shadow_credit_off|8|8|0|384|149664|144|64|-13348|490|51|16|16|0|0|11008|44|4|24|244|2120|0|

### alias

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|0|384|164424|384|0|-33448|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|8|8|0|384|150504|156|100|-14404|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|8|8|0|384|142232|120|104|-8360|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|8|8|2|384|142320|184|56|-11796|377|36|28|16|0|16|0|0|0|0|0|0|0|
|shadow_adapt|8|8|0|384|159440|152|72|-18660|490|51|16|16|0|16|11328|36|4|28|244|1696|0|
|shadow_force|8|8|0|384|160672|184|56|-20972|489|50|28|16|0|16|18240|52|0|0|244|2756|0|
|shadow_credit_off|8|8|0|384|159440|152|72|-18660|490|51|16|16|0|16|11328|36|4|28|244|1696|0|

### Price 6

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|1536|638128|1536|0|-51816|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|32|32|4|1536|564632|574|350|-9296|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|32|32|12|1536|542620|458|394|2406|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|32|32|22|1536|510420|556|212|17918|377|36|70|44|0|8|0|0|0|0|0|0|0|
|shadow_adapt|32|32|4|1536|599384|584|280|-26732|490|51|60|44|0|8|27888|120|6|98|920|684|0|
|shadow_force|32|32|10|1536|574240|556|212|-13992|489|50|70|44|0|8|31648|186|2|0|920|1104|0|
|shadow_credit_off|32|32|4|1536|599384|584|280|-26732|490|51|60|44|0|8|27888|120|6|98|920|684|0|

### Price 100

|arm|worlds|complete|strict|correct|steps|probes|reject|net|peak|data|diag|rebuild|bad|alias|cost|saved|extra|skips|checks|tariff|debt_nonpositive|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|32|32|0|1536|638128|1536|0|-196200|117|16|0|0|0|0|0|0|0|0|0|0|0|
|memo|32|32|4|1536|564632|574|350|-63252|179|30|0|0|0|0|0|0|0|0|0|0|0|
|table_repair|32|32|4|1536|542620|458|394|-40646|188|27|0|0|0|0|0|0|0|0|0|0|0|
|cheap_cool|32|32|4|1536|510420|556|212|-34346|377|36|70|44|0|8|0|0|0|0|0|0|0|
|shadow_adapt|32|32|4|1536|599384|584|280|-81628|490|51|60|44|0|8|50448|120|6|98|920|11400|0|
|shadow_force|32|32|4|1536|574240|556|212|-66256|489|50|70|44|0|8|57968|186|2|0|920|18400|0|
|shadow_credit_off|32|32|4|1536|599384|584|280|-81628|490|51|60|44|0|8|50448|120|6|98|920|11400|0|

Pairwise private net win/tie/loss in64 matched high-credit reward180 worlds: {"direct":{"win":56,"tie":0,"lose":8},"memo":{"win":16,"tie":0,"lose":48},"table_repair":{"win":0,"tie":0,"lose":64},"cheap_cool":{"win":0,"tie":0,"lose":64},"shadow_force":{"win":14,"tie":8,"lose":42},"shadow_credit_off":{"win":0,"tie":64,"lose":0}}. Tariff column is signed saved minus extra query fees, not actual refunds or complete causal savings. Cost is measured diagnosis debit subtotal including copying and rebuild, excluding subsequent monitoring. Legacy cheap_cool does not instrument cost, so zero is not zero learning cost. Final debt_nonpositive counts measured worlds with most recent episode debt nonpositive, not lifetime payback. Credit_off retains event counts but suppresses saved-fee credit effect; extra fees still increase debt. Final debt and total episode costs have different scopes.

The intervention distinguishes a changed score from a changed action: if debt stays positive with or without credit, the gate behaves identically and no causal benefit of the credit signal is established. Shadow comparison is closer to same-task evidence than R18 block scores, but incomplete economic accounting, ongoing overhead and fixed retry limit constrain utility. Next: do not add further metrology indiscriminately; derive conservative admission rule from maximum distinct-key savings and measured diagnostic debit, test long recurring workloads and changed input support with compact no-shadow controls. Revisit persistent self-maintenance and endogenous strategy acquisition only after robust economic benefit. Historical observer failures unresolved; B3/B4 NOT_MET.

Logs: https://github.com/iFrankStudio/cioc/actions/runs/46801943280/job/143190304405
