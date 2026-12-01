# C38-R5 actual native results

NATIVE_CI_OBSERVED. Tested commit a1e13b56a45abcbca10d5d5eddaeed3feeee002c; run46646795368 job142640079434, success 2026-12-01 12:30 UTC. Frozen protocol 420bf8ca65742ca03a414a95b67717d92e63ccfe. All 90 logged cap256 worlds,60 feasible cap80 reruns and30 footprint rejections,150 executed worlds total,2400 batch opportunities. Same PID persists through16 tasks; final actor still live. Native conservation/correctness/footprint and mutation assertions passed. No reward or external refill, only initial budget. Not sustained resource-positive autonomy. Aggregate below cap256 only; tight replicas separately pass equal results. No independent per-step replay.

|mode|paid steps|peak units|correct /240|attempts|actual edits|
|---|---:|---:|---:|---:|---:|
|interpreter|223040|45|240|0|0|
|hoisted|86720|179|240|0|0|
|always|102640|64|240|1680|543|
|cached|100600|72|240|840|543|
|off|100600|72|27|840|0|
|affine|99680|122|240|0|0|

At N128, stable always17040/cached16687 (353 saved), 112 vs7 attempts, both5 actual edits; alternate always17040/cached17152 (112 extra), same112 attempts and108 edits. Blocks/return follow frozen threshold. Cached storage72 vs always64 and interpreter45, static hoisted179 and affine122. At tight cap80, hoisted and affine cannot load; all other arms reproduce. Affine paid15568 per N128 scenario vs hoisted14704, beats both specialization variants but uses more storage; generic algebraic method is a strong alternative without executable edits. Cached task identity is supplied redundant exact bitmask, not endogenous recognition; no alias/partial update recovery. All non-off modes correct. Off tests unsafe computation, not verified publication. Overall C38-R5 establishes persistent reuse, not evolving policy or unique advantage of source edits. Next: improve compact algebraic alternative (shared evaluator instead of triplicated code), compare under equal cap, then test native runtime acquisition/induction from observations, rather than additional authored route switching. Separate historical regression 28 observer failures unresolved. B3/B4 NOT_MET.

## Native output

```text
2026-12-01T12:30:47.2161224Z n=1 schedule=stable mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 99520 }
2026-12-01T12:30:47.2177502Z n=1 schedule=stable mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 99520 }
2026-12-01T12:30:47.2188925Z n=1 schedule=stable mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 5, correct: 16, changed: 1, credit: 99216 }
2026-12-01T12:30:47.2212287Z n=1 schedule=stable mode=cached Row { steps: 431, peak: 72, attempts: 7, edits: 5, correct: 16, changed: 1, credit: 99569 }
2026-12-01T12:30:47.2226875Z n=1 schedule=stable mode=off Row { steps: 431, peak: 72, attempts: 7, edits: 0, correct: 0, changed: 1, credit: 99569 }
2026-12-01T12:30:47.2252806Z n=1 schedule=stable mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 98656 }
2026-12-01T12:30:47.2260177Z n=1 schedule=blocks mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 99520 }
2026-12-01T12:30:47.2274954Z n=1 schedule=blocks mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 99520 }
2026-12-01T12:30:47.2285710Z n=1 schedule=blocks mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 14, correct: 16, changed: 4, credit: 99216 }
2026-12-01T12:30:47.2303489Z n=1 schedule=blocks mode=cached Row { steps: 524, peak: 72, attempts: 28, edits: 14, correct: 16, changed: 4, credit: 99476 }
2026-12-01T12:30:47.2326786Z n=1 schedule=blocks mode=off Row { steps: 524, peak: 72, attempts: 28, edits: 0, correct: 8, changed: 4, credit: 99476 }
2026-12-01T12:30:47.2360107Z n=1 schedule=blocks mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 98656 }
2026-12-01T12:30:47.2367437Z n=1 schedule=alternate mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T12:30:47.2382087Z n=1 schedule=alternate mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T12:30:47.2392591Z n=1 schedule=alternate mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 99216 }
2026-12-01T12:30:47.2414852Z n=1 schedule=alternate mode=cached Row { steps: 896, peak: 72, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 99104 }
2026-12-01T12:30:47.2488639Z n=1 schedule=alternate mode=off Row { steps: 896, peak: 72, attempts: 112, edits: 0, correct: 0, changed: 16, credit: 99104 }
2026-12-01T12:30:47.2568349Z n=1 schedule=alternate mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 98656 }
2026-12-01T12:30:47.2575398Z n=1 schedule=all mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T12:30:47.2590030Z n=1 schedule=all mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 99520 }
2026-12-01T12:30:47.2600587Z n=1 schedule=all mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 99216 }
2026-12-01T12:30:47.2622715Z n=1 schedule=all mode=cached Row { steps: 896, peak: 72, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 99104 }
2026-12-01T12:30:47.2695793Z n=1 schedule=all mode=off Row { steps: 896, peak: 72, attempts: 112, edits: 0, correct: 1, changed: 16, credit: 99104 }
2026-12-01T12:30:47.2774741Z n=1 schedule=all mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 98656 }
2026-12-01T12:30:47.2781883Z n=1 schedule=return mode=interpreter Row { steps: 480, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 99520 }
2026-12-01T12:30:47.2796490Z n=1 schedule=return mode=hoisted Row { steps: 480, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 99520 }
2026-12-01T12:30:47.2807687Z n=1 schedule=return mode=always Row { steps: 784, peak: 64, attempts: 112, edits: 17, correct: 16, changed: 3, credit: 99216 }
2026-12-01T12:30:47.2824459Z n=1 schedule=return mode=cached Row { steps: 493, peak: 72, attempts: 21, edits: 17, correct: 16, changed: 3, credit: 99507 }
2026-12-01T12:30:47.2843777Z n=1 schedule=return mode=off Row { steps: 493, peak: 72, attempts: 21, edits: 0, correct: 0, changed: 3, credit: 99507 }
2026-12-01T12:30:47.2873599Z n=1 schedule=return mode=affine Row { steps: 1344, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 98656 }
2026-12-01T12:30:47.2938473Z n=16 schedule=stable mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 94960 }
2026-12-01T12:30:47.3025108Z n=16 schedule=stable mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 97840 }
2026-12-01T12:30:47.3056716Z n=16 schedule=stable mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 5, correct: 16, changed: 1, credit: 97296 }
2026-12-01T12:30:47.3116629Z n=16 schedule=stable mode=cached Row { steps: 2351, peak: 72, attempts: 7, edits: 5, correct: 16, changed: 1, credit: 97649 }
2026-12-01T12:30:47.3173979Z n=16 schedule=stable mode=off Row { steps: 2351, peak: 72, attempts: 7, edits: 0, correct: 0, changed: 1, credit: 97649 }
2026-12-01T12:30:47.3238725Z n=16 schedule=stable mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 96976 }
2026-12-01T12:30:47.3297928Z n=16 schedule=blocks mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 94960 }
2026-12-01T12:30:47.3383168Z n=16 schedule=blocks mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 97840 }
2026-12-01T12:30:47.3415329Z n=16 schedule=blocks mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 14, correct: 16, changed: 4, credit: 97296 }
2026-12-01T12:30:47.3476184Z n=16 schedule=blocks mode=cached Row { steps: 2444, peak: 72, attempts: 28, edits: 14, correct: 16, changed: 4, credit: 97556 }
2026-12-01T12:30:47.3555476Z n=16 schedule=blocks mode=off Row { steps: 2444, peak: 72, attempts: 28, edits: 0, correct: 8, changed: 4, credit: 97556 }
2026-12-01T12:30:47.3643478Z n=16 schedule=blocks mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 96976 }
2026-12-01T12:30:47.3702720Z n=16 schedule=alternate mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 94960 }
2026-12-01T12:30:47.3788006Z n=16 schedule=alternate mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 97840 }
2026-12-01T12:30:47.3819960Z n=16 schedule=alternate mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 97296 }
2026-12-01T12:30:47.3885189Z n=16 schedule=alternate mode=cached Row { steps: 2816, peak: 72, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 97184 }
2026-12-01T12:30:47.4074309Z n=16 schedule=alternate mode=off Row { steps: 2816, peak: 72, attempts: 112, edits: 0, correct: 0, changed: 16, credit: 97184 }
2026-12-01T12:30:47.4264190Z n=16 schedule=alternate mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 96976 }
2026-12-01T12:30:47.4324341Z n=16 schedule=all mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 94960 }
2026-12-01T12:30:47.4410096Z n=16 schedule=all mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 97840 }
2026-12-01T12:30:47.4442414Z n=16 schedule=all mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 97296 }
2026-12-01T12:30:47.4507775Z n=16 schedule=all mode=cached Row { steps: 2816, peak: 72, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 97184 }
2026-12-01T12:30:47.4695570Z n=16 schedule=all mode=off Row { steps: 2816, peak: 72, attempts: 112, edits: 0, correct: 1, changed: 16, credit: 97184 }
2026-12-01T12:30:47.4884399Z n=16 schedule=all mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 96976 }
2026-12-01T12:30:47.4943841Z n=16 schedule=return mode=interpreter Row { steps: 5040, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 94960 }
2026-12-01T12:30:47.5029546Z n=16 schedule=return mode=hoisted Row { steps: 2160, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 97840 }
2026-12-01T12:30:47.5062197Z n=16 schedule=return mode=always Row { steps: 2704, peak: 64, attempts: 112, edits: 17, correct: 16, changed: 3, credit: 97296 }
2026-12-01T12:30:47.5123067Z n=16 schedule=return mode=cached Row { steps: 2413, peak: 72, attempts: 21, edits: 17, correct: 16, changed: 3, credit: 97587 }
2026-12-01T12:30:47.5195484Z n=16 schedule=return mode=off Row { steps: 2413, peak: 72, attempts: 21, edits: 0, correct: 0, changed: 3, credit: 97587 }
2026-12-01T12:30:47.5275823Z n=16 schedule=return mode=affine Row { steps: 3024, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 96976 }
2026-12-01T12:30:47.5773792Z n=128 schedule=stable mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 60912 }
2026-12-01T12:30:47.6412423Z n=128 schedule=stable mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 85296 }
2026-12-01T12:30:47.6604055Z n=128 schedule=stable mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 5, correct: 16, changed: 1, credit: 82960 }
2026-12-01T12:30:47.6982347Z n=128 schedule=stable mode=cached Row { steps: 16687, peak: 72, attempts: 7, edits: 5, correct: 16, changed: 1, credit: 83313 }
2026-12-01T12:30:47.7359855Z n=128 schedule=stable mode=off Row { steps: 16687, peak: 72, attempts: 7, edits: 0, correct: 0, changed: 1, credit: 83313 }
2026-12-01T12:30:47.7727810Z n=128 schedule=stable mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 1, credit: 84432 }
2026-12-01T12:30:47.8176700Z n=128 schedule=blocks mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 60912 }
2026-12-01T12:30:47.8789515Z n=128 schedule=blocks mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 85296 }
2026-12-01T12:30:47.8981183Z n=128 schedule=blocks mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 14, correct: 16, changed: 4, credit: 82960 }
2026-12-01T12:30:47.9359468Z n=128 schedule=blocks mode=cached Row { steps: 16780, peak: 72, attempts: 28, edits: 14, correct: 16, changed: 4, credit: 83220 }
2026-12-01T12:30:47.9861663Z n=128 schedule=blocks mode=off Row { steps: 16780, peak: 72, attempts: 28, edits: 0, correct: 8, changed: 4, credit: 83220 }
2026-12-01T12:30:48.0354613Z n=128 schedule=blocks mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 4, credit: 84432 }
2026-12-01T12:30:48.0802100Z n=128 schedule=alternate mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 60912 }
2026-12-01T12:30:48.1412168Z n=128 schedule=alternate mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 85296 }
2026-12-01T12:30:48.1603754Z n=128 schedule=alternate mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 82960 }
2026-12-01T12:30:48.1986059Z n=128 schedule=alternate mode=cached Row { steps: 17152, peak: 72, attempts: 112, edits: 108, correct: 16, changed: 16, credit: 82848 }
2026-12-01T12:30:48.3007670Z n=128 schedule=alternate mode=off Row { steps: 17152, peak: 72, attempts: 112, edits: 0, correct: 0, changed: 16, credit: 82848 }
2026-12-01T12:30:48.4038829Z n=128 schedule=alternate mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 84432 }
2026-12-01T12:30:48.4485459Z n=128 schedule=all mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 60912 }
2026-12-01T12:30:48.5094663Z n=128 schedule=all mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 85296 }
2026-12-01T12:30:48.5285964Z n=128 schedule=all mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 82960 }
2026-12-01T12:30:48.5681692Z n=128 schedule=all mode=cached Row { steps: 17152, peak: 72, attempts: 112, edits: 37, correct: 16, changed: 16, credit: 82848 }
2026-12-01T12:30:48.6703328Z n=128 schedule=all mode=off Row { steps: 17152, peak: 72, attempts: 112, edits: 0, correct: 1, changed: 16, credit: 82848 }
2026-12-01T12:30:48.7709483Z n=128 schedule=all mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 16, credit: 84432 }
2026-12-01T12:30:48.8157506Z n=128 schedule=return mode=interpreter Row { steps: 39088, peak: 45, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 60912 }
2026-12-01T12:30:48.8769635Z n=128 schedule=return mode=hoisted Row { steps: 14704, peak: 179, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 85296 }
2026-12-01T12:30:48.8960260Z n=128 schedule=return mode=always Row { steps: 17040, peak: 64, attempts: 112, edits: 17, correct: 16, changed: 3, credit: 82960 }
2026-12-01T12:30:48.9338368Z n=128 schedule=return mode=cached Row { steps: 16749, peak: 72, attempts: 21, edits: 17, correct: 16, changed: 3, credit: 83251 }
2026-12-01T12:30:48.9797148Z n=128 schedule=return mode=off Row { steps: 16749, peak: 72, attempts: 21, edits: 0, correct: 0, changed: 3, credit: 83251 }
2026-12-01T12:30:49.0247201Z n=128 schedule=return mode=affine Row { steps: 15568, peak: 122, attempts: 0, edits: 0, correct: 16, changed: 3, credit: 84432 }
2026-12-01T12:30:49.0248193Z test c38_r5_persistent_specialization ... ok
2026-12-01T12:30:49.0248755Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s
```
