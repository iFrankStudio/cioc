# C38-R6 actual native compact affine results

NATIVE_CI_OBSERVED. Tested commit 2277fa23be5ed55e7b2d6c740ab08f3515fb1311; run46652927366 job142661622335, success 2026-12-01 13:07 UTC. Frozen protocol 3446b012dd12c1f4e9043f162794afd3b3c8061f. 105 logged cap256 worlds and 75 feasible cap80 reruns (30 footprint admission rejections), 180 executed worlds, 2880 batch opportunities. Native ledger, output, persistent identity, exact per-batch formula and footprint assertions pass. No new kernel op; no independent full replay. Aggregate cap256 only.

|mode|paid steps|peak units|correct /240|attempts|actual edits|
|---|---:|---:|---:|---:|---:|
|interpreter|223040|45|240|0|0|
|hoisted|86720|179|240|0|0|
|always|102640|64|240|1680|543|
|cached|100600|72|240|840|543|
|off|100600|72|27|840|0|
|affine|99680|122|240|0|0|
|compact|92108|78|240|0|0|

Per-horizon sums across five schedules:

|N|interpreter|hoisted|always|cached|affine|compact|
|---:|---:|---:|---:|---:|---:|---:|
|1|2400|2400|3920|3240|6720|4196|
|16|25200|10800|13520|12840|15120|12596|
|128|195440|73520|85200|84520|77840|75316|

Compact wins (strictly lower paid steps) in 10/15 vs always, 9/15 vs cached, 15/15 vs affine, 0/15 vs hoisted, 10/15 vs interpreter. No claim of dominance: short batches favor simple interpretation, stable short tasks may favor cached, code footprint compact78 exceeds always64/cached72, and static hoisted wins cost but cannot load at cap80. Compact peak reduction from122 to78, all cap80 results match higher cap. This removes prior claim that only in-place specialization could achieve efficient production under cap80. At cap64/72 compact does not fit by footprint, not separately executed there. Algebra exploits researcher-known expression family and exposed flags, not general task discovery. Costs no reward; finite batch life, not resource-positive autonomy. Decision: stop optimizing the same supplied recipe family; retain baselines, pivot to unknown-target paid observation, inference and held-out validation in native world, with candidate/receipt separation, exact query and reward transfers, no host target coefficients. Prior historical observer failures remain unresolved. B3/B4 NOT_MET.

## Native output excerpts

```text
2026-12-01T13:07:03.0129092Z n=1 schedule=stable mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 99520 }
2026-12-01T13:07:03.0137326Z n=1 schedule=stable mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 99520 }
2026-12-01T13:07:03.0143429Z n=1 schedule=stable mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 5, correct: 16, changed: 1, credit: 99216 }
2026-12-01T13:07:03.0152743Z n=1 schedule=stable mode=cached Row { steps: 431, peak: 72, attempts: 7, edits: 5, correct: 16, changed: 1, credit: 99569 }
2026-12-01T13:07:03.0160468Z n=1 schedule=stable mode=off Row { steps: 431, peak: 72, attempts: 7, edits: 0, correct: 0, changed: 1, credit: 99569 }
2026-12-01T13:07:03.0175069Z n=1 schedule=stable mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 98656 }
2026-12-01T13:07:03.0181689Z n=1 schedule=stable mode=compact Row { steps: 832, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 99168 }
2026-12-01T13:07:03.0191895Z n=1 schedule=blocks mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 99520 }
2026-12-01T13:07:03.0200065Z n=1 schedule=blocks mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 99520 }
2026-12-01T13:07:03.0205947Z n=1 schedule=blocks mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 14, correct: 16, changed: 4, credit: 99216 }
2026-12-01T13:07:03.0215852Z n=1 schedule=blocks mode=cached Row { steps: 524, peak: 72, attempts: 28, edits: 14, correct: 16, changed: 4, credit: 99476 }
2026-12-01T13:07:03.0228705Z n=1 schedule=blocks mode=off Row { steps: 524, peak: 72, attempts: 28, edits: 0, correct: 8, changed: 4, credit: 99476 }
2026-12-01T13:07:03.0247086Z n=1 schedule=blocks mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 98656 }
2026-12-01T13:07:03.0253700Z n=1 schedule=blocks mode=compact Row { steps: 844, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 99156 }
2026-12-01T13:07:03.0264244Z n=1 schedule=alternate mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T13:07:03.0272468Z n=1 schedule=alternate mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T13:07:03.0278274Z n=1 schedule=alternate mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 99216 }
2026-12-01T13:07:03.0290567Z n=1 schedule=alternate mode=cached Row { steps: 896, peak: 72, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 99104 }
2026-12-01T13:07:03.0330298Z n=1 schedule=alternate mode=off Row { steps: 896, peak: 72, attempts: 112, edits: 0, correct: 0, changed: 16, credit: 99104 }
2026-12-01T13:07:03.0372659Z n=1 schedule=alternate mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 98656 }
2026-12-01T13:07:03.0379388Z n=1 schedule=alternate mode=compact Row { steps: 848, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99152 }
2026-12-01T13:07:03.0391353Z n=1 schedule=all mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T13:07:03.0400902Z n=1 schedule=all mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T13:07:03.0407858Z n=1 schedule=all mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 99216 }
2026-12-01T13:07:03.0421367Z n=1 schedule=all mode=cached Row { steps: 896, peak: 72, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 99104 }
2026-12-01T13:07:03.0461875Z n=1 schedule=all mode=off Row { steps: 896, peak: 72, attempts: 112, edits: 0, correct: 1, changed: 16, credit: 99104 }
2026-12-01T13:07:03.0504657Z n=1 schedule=all mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 98656 }
2026-12-01T13:07:03.0511079Z n=1 schedule=all mode=compact Row { steps: 840, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99160 }
2026-12-01T13:07:03.0521614Z n=1 schedule=return mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 99520 }
2026-12-01T13:07:03.0530094Z n=1 schedule=return mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 99520 }
2026-12-01T13:07:03.0536264Z n=1 schedule=return mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 17, correct: 16, changed: 3, credit: 99216 }
2026-12-01T13:07:03.0546219Z n=1 schedule=return mode=cached Row { steps: 493, peak: 72, attempts: 21, edits: 17, correct: 16, changed: 3, credit: 99507 }
2026-12-01T13:07:03.0557374Z n=1 schedule=return mode=off Row { steps: 493, peak: 72, attempts: 21, edits: 0, correct: 0, changed: 3, credit: 99507 }
2026-12-01T13:07:03.0574080Z n=1 schedule=return mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 98656 }
2026-12-01T13:07:03.0580826Z n=1 schedule=return mode=compact Row { steps: 832, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 99168 }
2026-12-01T13:07:03.0622822Z n=16 schedule=stable mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 94960 }
2026-12-01T13:07:03.0670943Z n=16 schedule=stable mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 97840 }
2026-12-01T13:07:03.0688344Z n=16 schedule=stable mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 5, correct: 16, changed: 1, credit: 97296 }
2026-12-01T13:07:03.0720152Z n=16 schedule=stable mode=cached Row { steps: 2351, peak: 72, attempts: 7, edits: 5, correct: 16, changed: 1, credit: 97649 }
2026-12-01T13:07:03.0750504Z n=16 schedule=stable mode=off Row { steps: 2351, peak: 72, attempts: 7, edits: 0, correct: 0, changed: 1, credit: 97649 }
2026-12-01T13:07:03.0787133Z n=16 schedule=stable mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 96976 }
2026-12-01T13:07:03.0803766Z n=16 schedule=stable mode=compact Row { steps: 2512, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 97488 }
2026-12-01T13:07:03.0852836Z n=16 schedule=blocks mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 94960 }
2026-12-01T13:07:03.0898723Z n=16 schedule=blocks mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 97840 }
2026-12-01T13:07:03.0916431Z n=16 schedule=blocks mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 14, correct: 16, changed: 4, credit: 97296 }
2026-12-01T13:07:03.0949093Z n=16 schedule=blocks mode=cached Row { steps: 2444, peak: 72, attempts: 28, edits: 14, correct: 16, changed: 4, credit: 97556 }
2026-12-01T13:07:03.0991956Z n=16 schedule=blocks mode=off Row { steps: 2444, peak: 72, attempts: 28, edits: 0, correct: 8, changed: 4, credit: 97556 }
2026-12-01T13:07:03.1038275Z n=16 schedule=blocks mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 96976 }
2026-12-01T13:07:03.1056114Z n=16 schedule=blocks mode=compact Row { steps: 2524, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 97476 }
2026-12-01T13:07:03.1105238Z n=16 schedule=alternate mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 94960 }
2026-12-01T13:07:03.1151669Z n=16 schedule=alternate mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 97840 }
2026-12-01T13:07:03.1169020Z n=16 schedule=alternate mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 97296 }
2026-12-01T13:07:03.1205328Z n=16 schedule=alternate mode=cached Row { steps: 2816, peak: 72, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 97184 }
2026-12-01T13:07:03.1300901Z n=16 schedule=alternate mode=off Row { steps: 2816, peak: 72, attempts: 112, edits: 0, correct: 0, changed: 16, credit: 97184 }
2026-12-01T13:07:03.1397596Z n=16 schedule=alternate mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 96976 }
2026-12-01T13:07:03.1414611Z n=16 schedule=alternate mode=compact Row { steps: 2528, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 97472 }
2026-12-01T13:07:03.1464172Z n=16 schedule=all mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 94960 }
2026-12-01T13:07:03.1511576Z n=16 schedule=all mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 97840 }
2026-12-01T13:07:03.1529005Z n=16 schedule=all mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 97296 }
2026-12-01T13:07:03.1564564Z n=16 schedule=all mode=cached Row { steps: 2816, peak: 72, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 97184 }
2026-12-01T13:07:03.1660655Z n=16 schedule=all mode=off Row { steps: 2816, peak: 72, attempts: 112, edits: 0, correct: 1, changed: 16, credit: 97184 }
2026-12-01T13:07:03.1757862Z n=16 schedule=all mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 96976 }
2026-12-01T13:07:03.1775083Z n=16 schedule=all mode=compact Row { steps: 2520, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 97480 }
2026-12-01T13:07:03.1824279Z n=16 schedule=return mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 94960 }
2026-12-01T13:07:03.1871359Z n=16 schedule=return mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 97840 }
2026-12-01T13:07:03.1889207Z n=16 schedule=return mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 17, correct: 16, changed: 3, credit: 97296 }
2026-12-01T13:07:03.1921913Z n=16 schedule=return mode=cached Row { steps: 2413, peak: 72, attempts: 21, edits: 17, correct: 16, changed: 3, credit: 97587 }
2026-12-01T13:07:03.1960148Z n=16 schedule=return mode=off Row { steps: 2413, peak: 72, attempts: 21, edits: 0, correct: 0, changed: 3, credit: 97587 }
2026-12-01T13:07:03.2002624Z n=16 schedule=return mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 96976 }
2026-12-01T13:07:03.2019451Z n=16 schedule=return mode=compact Row { steps: 2512, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 97488 }
2026-12-01T13:07:03.2306742Z n=128 schedule=stable mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 60912 }
2026-12-01T13:07:03.2655829Z n=128 schedule=stable mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 85296 }
2026-12-01T13:07:03.2759082Z n=128 schedule=stable mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 5, correct: 16, changed: 1, credit: 82960 }
2026-12-01T13:07:03.2969163Z n=128 schedule=stable mode=cached Row { steps: 16687, peak: 72, attempts: 7, edits: 5, correct: 16, changed: 1, credit: 83313 }
2026-12-01T13:07:03.3175489Z n=128 schedule=stable mode=off Row { steps: 16687, peak: 72, attempts: 7, edits: 0, correct: 0, changed: 1, credit: 83313 }
2026-12-01T13:07:03.3377134Z n=128 schedule=stable mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 84432 }
2026-12-01T13:07:03.3471600Z n=128 schedule=stable mode=compact Row { steps: 15056, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 84944 }
2026-12-01T13:07:03.3815560Z n=128 schedule=blocks mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 60912 }
2026-12-01T13:07:03.4154144Z n=128 schedule=blocks mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 85296 }
2026-12-01T13:07:03.4257702Z n=128 schedule=blocks mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 14, correct: 16, changed: 4, credit: 82960 }
2026-12-01T13:07:03.4463992Z n=128 schedule=blocks mode=cached Row { steps: 16780, peak: 72, attempts: 28, edits: 14, correct: 16, changed: 4, credit: 83220 }
2026-12-01T13:07:03.4731958Z n=128 schedule=blocks mode=off Row { steps: 16780, peak: 72, attempts: 28, edits: 0, correct: 8, changed: 4, credit: 83220 }
2026-12-01T13:07:03.4995310Z n=128 schedule=blocks mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 84432 }
2026-12-01T13:07:03.5092753Z n=128 schedule=blocks mode=compact Row { steps: 15068, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 84932 }
2026-12-01T13:07:03.5436616Z n=128 schedule=alternate mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 60912 }
2026-12-01T13:07:03.5775659Z n=128 schedule=alternate mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 85296 }
2026-12-01T13:07:03.5880448Z n=128 schedule=alternate mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 82960 }
2026-12-01T13:07:03.6092680Z n=128 schedule=alternate mode=cached Row { steps: 17152, peak: 72, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 82848 }
2026-12-01T13:07:03.6608125Z n=128 schedule=alternate mode=off Row { steps: 17152, peak: 72, attempts: 112, edits: 0, correct: 0, changed: 16, credit: 82848 }
2026-12-01T13:07:03.7115354Z n=128 schedule=alternate mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 84432 }
2026-12-01T13:07:03.7210064Z n=128 schedule=alternate mode=compact Row { steps: 15072, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 84928 }
2026-12-01T13:07:03.7553282Z n=128 schedule=all mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 60912 }
2026-12-01T13:07:03.7893492Z n=128 schedule=all mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 85296 }
2026-12-01T13:07:03.7997334Z n=128 schedule=all mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 82960 }
2026-12-01T13:07:03.8207846Z n=128 schedule=all mode=cached Row { steps: 17152, peak: 72, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 82848 }
2026-12-01T13:07:03.8724767Z n=128 schedule=all mode=off Row { steps: 17152, peak: 72, attempts: 112, edits: 0, correct: 1, changed: 16, credit: 82848 }
2026-12-01T13:07:03.9288932Z n=128 schedule=all mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 84432 }
2026-12-01T13:07:03.9381799Z n=128 schedule=all mode=compact Row { steps: 15064, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 84936 }
2026-12-01T13:07:03.9715906Z n=128 schedule=return mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 60912 }
2026-12-01T13:07:04.0049644Z n=128 schedule=return mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 85296 }
2026-12-01T13:07:04.0152487Z n=128 schedule=return mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 17, correct: 16, changed: 3, credit: 82960 }
2026-12-01T13:07:04.0359928Z n=128 schedule=return mode=cached Row { steps: 16749, peak: 72, attempts: 21, edits: 17, correct: 16, changed: 3, credit: 83251 }
2026-12-01T13:07:04.0610210Z n=128 schedule=return mode=off Row { steps: 16749, peak: 72, attempts: 21, edits: 0, correct: 0, changed: 3, credit: 83251 }
2026-12-01T13:07:04.0851792Z n=128 schedule=return mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 84432 }
2026-12-01T13:07:04.0945904Z n=128 schedule=return mode=compact Row { steps: 15056, peak: 78, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 84944 }
2026-12-01T13:07:04.1041131Z test c38_r6_compact_affine ... ok
2026-12-01T13:07:04.1041517Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s
```
