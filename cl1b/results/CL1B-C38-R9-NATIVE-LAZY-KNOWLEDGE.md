# C38-R9 native lazy knowledge results

NATIVE_CI_OBSERVED. Tested commit b604c6ce8421abf1cd5630aa3ea190530d341846, run46681132534 job142762477004, passed 2026-12-01 15:37 UTC. Frozen protocol 685e298cc09f9a28b164ec51e985b5e46b9c7e86. All1920 logged worlds parsed. 46080 offered, unequal realized exposure. No wrong formal output admitted by assertions; receipt count excludes possible final valid formal output before exhaustion. Strict = all24 receipts, final private credits >= initial. No independent full replay. Repair count inherited from R8 does not measure new bank/memo/lazy repair semantics and is omitted. No new VM operations. See protocol for authored target changes, shared state access limitation, finite domain and honest payment.

## Aggregate

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|240|120|60|3490|1078664|3600|0|-168412|10|100|13|
|unchecked|240|138|76|3954|1117476|1822|108|-57938|42|153|13|
|table_repair|240|172|86|4426|1033364|908|472|73346|42|171|24|
|lazy|240|156|86|4102|1074928|864|426|19608|42|192|29|
|lazy_off|240|148|80|4046|1092340|960|526|-3166|44|192|29|
|memo|240|146|88|4042|1079968|1790|246|-27060|20|164|29|
|bank2|240|140|78|3870|1184784|814|384|-58824|42|202|18|
|bank4|240|132|72|3702|1179840|794|362|-82360|48|214|22|

## By initial credit and reward

### Initial 240, reward 100

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|0|0|80|26200|120|0|-9600|0|100|13|
|unchecked|40|0|0|80|27120|60|0|-7820|20|153|13|
|table_repair|40|8|0|284|64080|72|12|-5972|20|171|24|
|lazy|40|0|0|98|30696|62|2|-7820|20|184|21|
|lazy_off|40|0|0|98|30696|62|2|-7820|20|184|21|
|memo|40|0|0|120|34840|90|0|-8800|10|154|19|
|bank2|40|0|0|40|19120|60|0|-7820|20|202|18|
|bank4|40|0|0|40|19120|60|0|-7820|20|210|18|

### Initial 240, reward 180

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|20|20|500|155744|520|0|5228|0|100|13|
|unchecked|40|20|20|480|137392|256|12|14268|20|153|13|
|table_repair|40|18|18|466|110304|110|50|26168|20|171|24|
|lazy|40|18|18|456|118280|100|40|20440|20|192|29|
|lazy_off|40|16|16|434|113896|100|40|18672|20|192|29|
|memo|40|26|26|688|176860|278|20|24134|0|164|29|
|bank2|40|18|18|452|135596|94|34|11098|20|202|18|
|bank4|40|12|12|336|104136|86|26|5996|20|214|22|

### Initial 800, reward 100

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|0|0|330|105120|360|0|-31140|10|100|13|
|unchecked|40|8|0|610|169156|176|24|-30294|2|153|13|
|table_repair|40|28|0|816|181720|134|56|-15724|0|171|24|
|lazy|40|22|0|700|177488|118|40|-24360|2|192|29|
|lazy_off|40|20|0|698|178412|122|48|-25046|4|192|29|
|memo|40|12|0|546|145628|258|12|-28242|10|164|29|
|bank2|40|8|0|550|159904|104|32|-30108|2|202|18|
|bank4|40|6|0|508|154068|96|24|-30778|8|214|22|

### Initial 800, reward 180

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|20|20|660|203744|680|0|-5972|0|100|13|
|unchecked|40|30|28|864|242320|386|24|17924|0|153|13|
|table_repair|40|38|34|940|219532|184|106|50602|2|171|24|
|lazy|40|36|34|928|239936|176|96|38476|0|192|29|
|lazy_off|40|32|32|896|237192|188|108|34204|0|192|29|
|memo|40|28|28|768|206944|348|38|18184|0|164|29|
|bank2|40|34|30|908|272228|156|78|19414|0|202|18|
|bank4|40|34|30|898|279556|152|72|14162|0|214|22|

### Initial 30000, reward 100

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|40|0|960|293928|960|0|-101864|0|100|13|
|unchecked|40|40|0|960|270744|472|24|-64408|0|153|13|
|table_repair|40|40|0|960|228864|204|124|-29264|0|171|24|
|lazy|40|40|0|960|254264|204|124|-41964|0|192|29|
|lazy_off|40|40|0|960|266072|244|164|-49988|0|192|29|
|memo|40|40|0|960|257848|408|88|-54568|0|164|29|
|bank2|40|40|0|960|298968|200|120|-64104|0|202|18|
|bank4|40|40|0|960|311480|200|120|-70360|0|214|22|

### Initial 30000, reward 180

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|40|40|20|960|293928|960|0|-25064|0|100|13|
|unchecked|40|40|28|960|270744|472|24|12392|0|153|13|
|table_repair|40|40|34|960|228864|204|124|47536|0|171|24|
|lazy|40|40|34|960|254264|204|124|34836|0|192|29|
|lazy_off|40|40|32|960|266072|244|164|26812|0|192|29|
|memo|40|40|34|960|257848|408|88|22232|0|164|29|
|bank2|40|40|30|960|298968|200|120|12696|0|202|18|
|bank4|40|40|30|960|311480|200|120|6440|0|214|22|

## Matched fully funded reward180 cohorts

### clean

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58728|192|0|-4984|0|100|13|
|unchecked|8|8|8|192|47912|16|0|9752|0|153|13|
|table_repair|8|8|8|192|38344|16|0|14536|0|171|24|
|lazy|8|8|8|192|43704|16|0|11856|0|192|29|
|lazy_off|8|8|8|192|43704|16|0|11856|0|192|29|
|memo|8|8|8|192|46568|64|0|7880|0|164|29|
|bank2|8|8|8|192|52968|16|0|7224|0|202|18|
|bank4|8|8|8|192|55464|16|0|5976|0|214|22|

### fixed

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58920|192|0|-5080|0|100|13|
|unchecked|8|8|4|192|57144|128|8|-800|0|153|13|
|table_repair|8|8|8|192|40952|24|8|12808|0|171|24|
|lazy|8|8|8|192|45880|24|8|10344|0|192|29|
|lazy_off|8|8|8|192|50040|40|24|7416|0|192|29|
|memo|8|8|8|192|46696|64|0|7816|0|164|29|
|bank2|8|8|6|192|57224|32|16|4248|0|202|18|
|bank4|8|8|6|192|59720|32|16|3000|0|214|22|

### transient

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58760|192|0|-5000|0|100|13|
|unchecked|8|8|6|192|53824|92|4|2768|0|153|13|
|table_repair|8|8|8|192|40552|24|8|13008|0|171|24|
|lazy|8|8|8|192|45768|24|8|10400|0|192|29|
|lazy_off|8|8|8|192|44760|20|4|11116|0|192|29|
|memo|8|8|8|192|47576|68|4|7164|0|164|29|
|bank2|8|8|8|192|54024|20|4|6484|0|202|18|
|bank4|8|8|8|192|56520|20|4|5236|0|214|22|

### moving

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58792|192|0|-5016|0|100|13|
|unchecked|8|8|6|192|53856|92|4|2752|0|153|13|
|table_repair|8|8|8|192|43400|32|16|11160|0|171|24|
|lazy|8|8|8|192|48472|32|16|8624|0|192|29|
|lazy_off|8|8|8|192|46136|24|8|10216|0|192|29|
|memo|8|8|6|192|50216|76|12|5420|0|164|29|
|bank2|8|8|6|192|55368|24|8|5600|0|202|18|
|bank4|8|8|6|192|57864|24|8|4352|0|214|22|

### global

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|8|8|4|192|58728|192|0|-4984|0|100|13|
|unchecked|8|8|4|192|58008|144|8|-2080|0|153|13|
|table_repair|8|8|2|192|65616|108|92|-3976|0|171|24|
|lazy|8|8|2|192|70440|108|92|-6388|0|192|29|
|lazy_off|8|8|0|192|81432|144|128|-13792|0|192|29|
|memo|8|8|4|192|66792|136|72|-6048|0|164|29|
|bank2|8|8|2|192|79384|108|92|-10860|0|202|18|
|bank4|8|8|2|192|81912|108|92|-12124|0|214|22|

### cycle

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|20|20|10|480|147012|480|0|-12556|0|100|13|
|unchecked|20|20|12|480|142596|332|16|-2504|0|153|13|
|table_repair|20|20|16|480|123452|132|92|17668|0|171|24|
|lazy|20|20|16|480|136188|132|92|11300|0|192|29|
|lazy_off|20|20|16|480|134924|128|88|12144|0|192|29|
|memo|20|20|14|480|138996|240|80|4172|0|164|29|
|bank2|20|20|12|480|172356|128|88|-6572|0|202|18|
|bank4|20|20|12|480|179796|128|88|-10292|0|214|22|

### cluster

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|20|20|10|480|146916|480|0|-12508|0|100|13|
|unchecked|20|20|16|480|128148|140|8|14896|0|153|13|
|table_repair|20|20|18|480|105412|72|32|29868|0|171|24|
|lazy|20|20|18|480|118076|72|32|23536|0|192|29|
|lazy_off|20|20|16|480|131148|116|76|14668|0|192|29|
|memo|20|20|20|480|118852|168|8|18060|0|164|29|
|bank2|20|20|18|480|126612|72|32|19268|0|202|18|
|bank4|20|20|18|480|131684|72|32|16732|0|214|22|

### Price 6

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|20|20|20|480|146964|480|0|10028|0|100|13|
|unchecked|20|20|20|480|135372|236|12|17288|0|153|13|
|table_repair|20|20|18|480|114432|102|62|28562|0|171|24|
|lazy|20|20|18|480|127132|102|62|22212|0|192|29|
|lazy_off|20|20|16|480|133036|122|82|19140|0|192|29|
|memo|20|20|18|480|128924|204|44|20704|0|164|29|
|bank2|20|20|18|480|149484|100|60|11048|0|202|18|
|bank4|20|20|18|480|155740|100|60|7920|0|214|22|

### Price 100

|arm|worlds|complete|strict|correct receipts|world steps|queries|rejections|private net|transfer traps|peak units|data peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|20|20|0|480|146964|480|0|-35092|0|100|13|
|unchecked|20|20|8|480|135372|236|12|-4896|0|153|13|
|table_repair|20|20|16|480|114432|102|62|18974|0|171|24|
|lazy|20|20|16|480|127132|102|62|12624|0|192|29|
|lazy_off|20|20|16|480|133036|122|82|7672|0|192|29|
|memo|20|20|16|480|128924|204|44|1528|0|164|29|
|bank2|20|20|12|480|149484|100|60|1648|0|202|18|
|bank4|20|20|12|480|155740|100|60|-1480|0|214|22|

Lazy wins private net over each comparator in number of 40 matched high-credit reward180 worlds: {"direct":36,"unchecked":34,"table_repair":0,"lazy_off":12,"memo":36,"bank2":40,"bank4":40}. All high-credit worlds complete, permitting equal-exposure comparisons. Initial low-credit costs and incomplete worlds must be interpreted separately. Bounded banks pay scan, bookkeeping and replacement; data peaks smaller than eager/full lazy but code footprint larger in these implementations. No evidence of autonomous choice of cache representation or capacity. Memo's direct purchase on misses makes an important no-induction control under nonstationarity, especially clustered workloads. Local update suppression only matched at first repair; later exposure diverges. Permanent global shifts require broader model updating rather than indiscriminate individual cache overwrites. Next: investigate repeated-error evidence to select between local repair and paid global model re-identification, include direct memoization and full eager baseline, charge evidence storage and verification, and retain low-liquidity controls. Do not infer unlimited self-maintenance from finite buyer transfers. Historical observer failures unresolved. B3/B4 NOT_MET.

Actual source log: https://github.com/iFrankStudio/cioc/actions/runs/46681132534/job/142762477004
