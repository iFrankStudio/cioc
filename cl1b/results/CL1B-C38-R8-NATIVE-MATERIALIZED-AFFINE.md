# C38-R8 native materialization and local repair results

NATIVE_CI_OBSERVED. Tested commit bedb6c121963067600692050b6cbd68ebf37a90d, run46674267163, job142737622811, passed at 2026-12-01 15:02 UTC. Frozen protocol 029072ece26fb1fffd37967390e34dc76c1967b9. Parsed all972 native logged worlds; 23328 offered, unequal realized exposure. No wrong formal output admitted by assertions; receipt count excludes possible last valid formal output before exhaustion. Strict = 24 receipts and private balance not below initial, not indefinite survival. Trap = insufficient transfer, charged attempt; early stop at first zero private credit as predeclared. Repair writes count attempted local table writes (including same-value suppressed control), not distinct semantic improvements. Peak includes code and data. No independent full trace replay.

## Aggregate

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|162|81|2463|726072|2544|0|-97947|27|0|0|94|
|unchecked|162|114|2895|753846|951|42|8178|57|18|0|147|
|validated|162|84|2295|669396|1671|39|-67995|36|18|0|175|
|table_drop|162|111|2814|624702|909|42|49134|87|18|0|159|
|table_repair|162|123|2967|588570|348|42|107538|93|18|39|165|
|table_off|162|120|2958|604782|426|120|94992|93|18|114|165|

## By liquidity and reward

### Initial 240, reward 100

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|27|0|54|17541|81|0|-6480|0|0|0|94|
|unchecked|27|0|36|15003|45|0|-5643|0|9|0|147|
|validated|27|0|6|8139|66|0|-5643|0|9|0|175|
|table_drop|27|6|159|35547|48|3|-3633|6|9|0|159|
|table_repair|27|6|159|35547|48|3|-3633|6|9|0|165|
|table_off|27|6|159|35547|48|3|-3633|6|9|0|165|

### Initial 240, reward 180

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|27|9|357|107187|375|0|1917|9|0|0|94|
|unchecked|27|18|432|112899|159|6|16947|15|9|0|147|
|validated|27|6|144|44073|123|3|1368|6|9|0|175|
|table_drop|27|9|216|52047|102|3|10773|9|9|0|159|
|table_repair|27|9|216|45963|48|3|14139|9|9|3|165|
|table_off|27|9|216|47343|54|9|13413|9|9|9|165|

### Initial 800, reward 100

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|27|0|234|72873|261|0|-21600|0|0|0|94|
|unchecked|27|18|516|130773|102|9|-17790|0|0|0|147|
|validated|27|3|303|89955|174|9|-21057|0|0|0|175|
|table_drop|27|18|525|110169|111|9|-7026|12|0|0|159|
|table_repair|27|27|648|126765|63|9|-1662|12|0|9|165|
|table_off|27|24|639|129177|81|27|-4644|12|0|24|165|

### Initial 800, reward 180

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|27|18|522|152361|531|0|-2070|9|0|0|94|
|unchecked|27|24|615|158985|195|9|23244|21|0|0|147|
|validated|27|21|546|156195|372|9|6993|15|0|0|175|
|table_drop|27|24|618|136905|198|9|34524|24|0|0|159|
|table_repair|27|27|648|126765|63|9|50178|27|0|9|165|
|table_off|27|27|648|130905|81|27|47232|27|0|27|165|

### Initial 30000, reward 100

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|27|27|648|188055|648|0|-60777|0|0|0|94|
|unchecked|27|27|648|168093|225|9|-30210|0|0|0|147|
|validated|27|27|648|185517|468|9|-50748|0|0|0|175|
|table_drop|27|27|648|145017|225|9|-18672|12|0|0|159|
|table_repair|27|27|648|126765|63|9|-1662|12|0|9|165|
|table_off|27|27|648|130905|81|27|-4608|12|0|27|165|

### Initial 30000, reward 180

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|27|27|648|188055|648|0|-8937|9|0|0|94|
|unchecked|27|27|648|168093|225|9|21630|21|0|0|147|
|validated|27|27|648|185517|468|9|1092|15|0|0|175|
|table_drop|27|27|648|145017|225|9|33168|24|0|0|159|
|table_repair|27|27|648|126765|63|9|50178|27|0|9|165|
|table_off|27|27|648|130905|81|27|47232|27|0|27|165|

## Fully funded exception cohort (initial30000, reward180, exception at4)

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|9|9|216|62829|216|0|-3051|3|0|0|94|
|unchecked|9|9|216|64035|189|9|-2340|3|0|0|147|
|validated|9|9|216|65367|198|9|-3444|3|0|0|175|
|table_drop|9|9|216|62487|189|9|-1566|6|0|0|159|
|table_repair|9|9|216|44235|27|9|15444|9|0|9|165|
|table_off|9|9|216|48375|45|27|12498|9|0|27|165|

## Fully funded reward180 by price

### Price 6

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|9|9|216|62685|216|0|6237|9|0|0|94|
|unchecked|9|9|216|56031|75|3|10410|9|0|0|147|
|validated|9|9|216|61839|156|3|7020|9|0|0|175|
|table_drop|9|9|216|48339|75|3|14256|9|0|0|159|
|table_repair|9|9|216|42255|21|3|17622|9|0|3|165|
|table_off|9|9|216|43635|27|9|16896|9|0|9|165|

### Price 40

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|9|9|216|62685|216|0|-1107|0|0|0|94|
|unchecked|9|9|216|56031|75|3|7860|6|0|0|147|
|validated|9|9|216|61839|156|3|1716|3|0|0|175|
|table_drop|9|9|216|48339|75|3|11706|9|0|0|159|
|table_repair|9|9|216|42255|21|3|16908|9|0|3|165|
|table_off|9|9|216|43635|27|9|15978|9|0|9|165|

### Price 100

|arm|worlds|complete|correct receipts|world steps|queries|rejections|private net|strict|transfer traps|repair writes|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|9|9|216|62685|216|0|-14067|0|0|0|94|
|unchecked|9|9|216|56031|75|3|3360|6|0|0|147|
|validated|9|9|216|61839|156|3|-7644|3|0|0|175|
|table_drop|9|9|216|48339|75|3|7206|6|0|0|159|
|table_repair|9|9|216|42255|21|3|15648|9|0|3|165|
|table_off|9|9|216|43635|27|9|14358|9|0|9|165|

The local repair control provides evidence of the value of retaining the learned exact exception in repeated tasks, rather than of self-modifying executable code. Table materialization relies on an authored finite range and exact affine prior, and trade-funded private balance gains are transfers from a finite buyer, not world energy production. Aggregate raw errors and costs confounded by incomplete low-liquidity exposure; prefer complete high-credit cohorts for efficiency comparison. No generalization outside range, transient exceptions, or unknown family selection tested. Next: lazy memoization vs upfront table, bounded cache and provisional exception confirmation under changing targets, charge all reads/writes, include direct and current repair, balance cohorts at equal work. Low-resource initial budget matters; no hidden replenishment. Historical observer failures unresolved; B3/B4 NOT_MET.

Source log: https://github.com/iFrankStudio/cioc/actions/runs/46674267163/job/142737622811
