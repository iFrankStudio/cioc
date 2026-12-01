# C38-R10 native diagnostic-scale results

NATIVE_CI_OBSERVED. Tested commit e708cb452c926c28fd6a418341e008296438cbeb, run46684029355 job142772889056, success 2026-12-01 15:51 UTC. Frozen protocol 21d8cd374fdf9ed9003f9d8539325121c08903b3. All2352 native log rows parsed; 56448 offered tasks, unequal realized exposure. Every formal publication checked; zero wrong formal outputs admitted. Strict = all24 correct receipts and private net>=0. Diagnostic count is attempt entry, rebuild count first write (may be partial in low liquidity), off counts proposed not actual broad update. Broad disagreement is entire-domain observer check of proposed affine component, includes genuine local exceptions and is not an error rate for formal output. No independent full replay; inherited repairs metric excluded. No kernel changes.

## Aggregate

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|336|168|84|4886|1510360|5040|0|-235892|14|100|13|0|0|0|
|unchecked|336|186|100|5438|1573124|2952|180|-114114|58|153|13|0|0|0|
|memo|336|190|108|5510|1563456|2786|634|-98236|28|164|29|0|0|0|
|table_repair|336|218|98|5926|1532136|1730|1122|7636|60|171|24|0|0|0|
|diagnose|336|222|134|5974|1482708|1754|774|37046|62|260|28|262|118|58|
|diagnose_off|336|210|122|5794|1555268|2134|1008|-47466|62|260|28|366|158|72|
|diagnose_each|336|224|146|5970|1448240|1988|638|44072|66|239|28|616|122|58|

## Liquidity/reward cohorts

### Initial 240, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|56|0|0|112|36680|168|0|-13440|0|100|13|0|0|0|
|unchecked|56|0|0|112|37968|84|0|-10948|28|153|13|0|0|0|
|memo|56|0|0|168|48776|126|0|-12320|14|154|19|0|0|0|
|table_repair|56|8|0|342|80032|104|20|-9100|28|171|24|0|0|0|
|diagnose|56|8|8|342|78560|104|20|-8364|28|259|27|0|0|0|
|diagnose_off|56|8|8|342|78560|104|20|-8364|28|259|27|0|0|0|
|diagnose_each|56|8|8|342|78464|112|20|-8364|28|239|28|12|0|0|

### Initial 240, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|56|28|28|700|218080|728|0|7300|0|100|13|0|0|0|
|unchecked|56|28|28|672|196752|414|20|17440|28|153|13|0|0|0|
|memo|56|30|30|896|239092|402|44|25570|0|164|29|0|0|0|
|table_repair|56|22|22|624|162376|198|114|27284|28|171|24|0|0|0|
|diagnose|56|26|26|650|163160|210|82|31500|28|260|28|28|16|8|
|diagnose_off|56|22|22|598|155936|216|88|25716|28|260|28|28|16|6|
|diagnose_each|56|26|26|648|157912|228|64|33656|28|239|28|64|16|8|

### Initial 800, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|56|0|0|462|147168|504|0|-43596|14|100|13|0|0|0|
|unchecked|56|8|0|778|221124|276|40|-43094|2|153|13|0|0|0|
|memo|56|12|0|702|193604|366|28|-40670|14|164|29|0|0|0|
|table_repair|56|28|0|996|236256|220|112|-28524|0|171|24|0|0|0|
|diagnose|56|30|8|1020|235516|226|96|-25790|4|260|28|24|8|4|
|diagnose_off|56|30|8|992|229940|224|94|-25790|4|260|28|24|8|4|
|diagnose_each|56|30|8|1020|233076|274|80|-26174|6|239|28|68|12|4|

### Initial 800, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|56|28|28|924|285280|952|0|-8380|0|100|13|0|0|0|
|unchecked|56|38|36|1188|341584|634|40|15904|0|153|13|0|0|0|
|memo|56|36|36|1056|298672|532|98|16656|0|164|29|0|0|0|
|table_repair|56|48|38|1276|330672|360|252|48056|4|171|24|0|0|0|
|diagnose|56|46|42|1274|316672|366|168|52780|2|260|28|58|30|14|
|diagnose_off|56|38|38|1174|304448|382|182|41924|2|260|28|58|30|14|
|diagnose_each|56|48|48|1272|305060|398|130|57282|4|239|28|128|30|14|

### Initial 30000, reward 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|56|56|0|1344|411576|1344|0|-142648|0|100|13|0|0|0|
|unchecked|56|56|0|1344|387848|772|40|-100468|0|153|13|0|0|0|
|memo|56|56|0|1344|391656|680|232|-97496|0|164|29|0|0|0|
|table_repair|56|56|0|1344|361400|424|312|-68800|0|171|24|0|0|0|
|diagnose|56|56|8|1344|344400|424|204|-60300|0|260|28|76|32|16|
|diagnose_off|56|56|8|1344|393192|604|312|-94236|0|260|28|128|52|24|
|diagnose_each|56|56|8|1344|336864|488|172|-59924|0|239|28|172|32|16|

### Initial 30000, reward 180

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|56|56|28|1344|411576|1344|0|-35128|0|100|13|0|0|0|
|unchecked|56|56|36|1344|387848|772|40|7052|0|153|13|0|0|0|
|memo|56|56|42|1344|391656|680|232|10024|0|164|29|0|0|0|
|table_repair|56|56|38|1344|361400|424|312|38720|0|171|24|0|0|0|
|diagnose|56|56|42|1344|344400|424|204|47220|0|260|28|76|32|16|
|diagnose_off|56|56|38|1344|393192|604|312|13284|0|260|28|128|52|24|
|diagnose_each|56|56|48|1344|336864|488|172|47596|0|239|28|172|32|16|

## Fully funded reward180 matched regimes

### clean

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58728|192|0|-4984|0|100|13|0|0|0|
|unchecked|8|8|8|192|47912|16|0|9752|0|153|13|0|0|0|
|memo|8|8|8|192|46568|64|0|7880|0|164|29|0|0|0|
|table_repair|8|8|8|192|38344|16|0|14536|0|171|24|0|0|0|
|diagnose|8|8|8|192|36872|16|0|15272|0|256|24|0|0|0|
|diagnose_off|8|8|8|192|36872|16|0|15272|0|256|24|0|0|0|
|diagnose_each|8|8|8|192|36872|16|0|15272|0|235|24|0|0|0|

### fixed

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58920|192|0|-5080|0|100|13|0|0|0|
|unchecked|8|8|4|192|57144|128|8|-800|0|153|13|0|0|0|
|memo|8|8|8|192|46696|64|0|7816|0|164|29|0|0|0|
|table_repair|8|8|8|192|40952|24|8|12808|0|171|24|0|0|0|
|diagnose|8|8|8|192|39512|24|8|13528|0|259|27|0|0|0|
|diagnose_off|8|8|8|192|39512|24|8|13528|0|259|27|0|0|0|
|diagnose_each|8|8|8|192|40024|32|8|12848|0|239|28|8|0|0|

### transient

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58760|192|0|-5000|0|100|13|0|0|0|
|unchecked|8|8|6|192|53824|92|4|2768|0|153|13|0|0|0|
|memo|8|8|8|192|47576|68|4|7164|0|164|29|0|0|0|
|table_repair|8|8|8|192|40552|24|8|13008|0|171|24|0|0|0|
|diagnose|8|8|8|192|39352|24|8|13608|0|259|27|0|0|0|
|diagnose_off|8|8|8|192|39352|24|8|13608|0|259|27|0|0|0|
|diagnose_each|8|8|8|192|39912|32|8|12904|0|239|28|8|0|0|

### moving

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58792|192|0|-5016|0|100|13|0|0|0|
|unchecked|8|8|6|192|53856|92|4|2752|0|153|13|0|0|0|
|memo|8|8|6|192|50216|76|12|5420|0|164|29|0|0|0|
|table_repair|8|8|8|192|43400|32|16|11160|0|171|24|0|0|0|
|diagnose|8|8|8|192|42472|32|16|11624|0|259|27|0|0|0|
|diagnose_off|8|8|8|192|42472|32|16|11624|0|259|27|0|0|0|
|diagnose_each|8|8|8|192|43624|48|16|10200|0|239|28|16|0|0|

### global

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58728|192|0|-4984|0|100|13|0|0|0|
|unchecked|8|8|4|192|58008|144|8|-2080|0|153|13|0|0|0|
|memo|8|8|4|192|66792|136|72|-6048|0|164|29|0|0|0|
|table_repair|8|8|2|192|65616|108|92|-3976|0|171|24|0|0|0|
|diagnose|8|8|4|192|53944|80|32|3344|0|260|28|16|16|0|
|diagnose_off|8|8|2|192|80992|180|92|-15480|0|260|28|44|28|0|
|diagnose_each|8|8|8|192|47336|64|16|7496|0|239|28|16|16|0|

### global_local

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58920|192|0|-5080|0|100|13|0|0|0|
|unchecked|8|8|4|192|59096|156|8|-3260|0|153|13|0|0|0|
|memo|8|8|4|192|67016|136|72|-6160|0|164|29|0|0|0|
|table_repair|8|8|2|192|66920|112|96|-4840|0|171|24|0|0|0|
|diagnose|8|8|4|192|59080|96|48|-72|0|260|28|16|16|16|
|diagnose_off|8|8|2|192|80824|176|96|-15184|0|260|28|40|24|24|
|diagnose_each|8|8|6|192|53608|96|32|2664|0|239|28|32|16|16|

### anchor_trap

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58728|192|0|-4984|0|100|13|0|0|0|
|unchecked|8|8|4|192|58008|144|8|-2080|0|153|13|0|0|0|
|memo|8|8|4|192|66792|136|72|-6048|0|164|29|0|0|0|
|table_repair|8|8|2|192|65616|108|92|-3976|0|171|24|0|0|0|
|diagnose|8|8|2|192|73168|152|92|-10084|0|260|28|44|0|0|
|diagnose_off|8|8|2|192|73168|152|92|-10084|0|260|28|44|0|0|
|diagnose_each|8|8|2|192|75488|200|92|-13788|0|239|28|92|0|0|

### Price 6

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|28|28|28|672|205788|672|0|14020|0|100|13|0|0|0|
|unchecked|28|28|28|672|193924|386|20|21668|0|153|13|0|0|0|
|memo|28|28|22|672|195828|340|116|20992|0|164|29|0|0|0|
|table_repair|28|28|22|672|180700|212|156|29324|0|171|24|0|0|0|
|diagnose|28|28|26|672|172200|212|102|33574|0|260|28|38|16|8|
|diagnose_off|28|28|22|672|196596|302|156|20836|0|260|28|64|26|12|
|diagnose_each|28|28|26|672|168432|244|86|35266|0|239|28|86|16|8|

### Price 100

|arm|worlds|complete|strict|receipts|steps|queries|rejects|private net|traps|peak|data|diagnostics|rebuild starts|broad disagreements|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|28|28|0|672|205788|672|0|-49148|0|100|13|0|0|0|
|unchecked|28|28|8|672|193924|386|20|-14616|0|153|13|0|0|0|
|memo|28|28|20|672|195828|340|116|-10968|0|164|29|0|0|0|
|table_repair|28|28|16|672|180700|212|156|9396|0|171|24|0|0|0|
|diagnose|28|28|16|672|172200|212|102|13646|0|260|28|38|16|8|
|diagnose_off|28|28|16|672|196596|302|156|-7552|0|260|28|64|26|12|
|diagnose_each|28|28|22|672|168432|244|86|12330|0|239|28|86|16|8|

Evidence-triggered diagnosis wins private net vs each comparator in number of 56 matched high-credit reward180 worlds: {"direct":50,"unchecked":50,"memo":40,"table_repair":42,"diagnose_off":16,"diagnose_each":24}. All high-credit worlds complete. Compare equal-exposure cohorts; aggregate raw costs confounded by early exhaustion. Rebuild mechanism causes recovery in global shift when two anchors and residual agree, but fixed anchors contaminated by local changes can reject useful global repair. Rebuilding all 11 entries and storing evidence adds paid instructions and static footprint. Same-value rebuild suppression is a causal control at first attempt, not identical future trajectories. Two-key equal-residual rule and probes are authored; evidence has no expiry; no autonomous strategy selection, no slope change or arbitrary hypothesis discovery, and no universal security guarantee. Next: separate immutable learned affine base, compact global correction and bounded local residuals rather than repeatedly rewriting whole table; use metered diagnosis and explicit cost-aware choice, preserve direct memo control and local-only baseline. No unlimited resource growth: all rewards transfers from finite buyer. Historical observer failures unresolved; B3/B4 NOT_MET.

Actual logs: https://github.com/iFrankStudio/cioc/actions/runs/46684029355/job/142772889056
