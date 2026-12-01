# C38-R7 actual native paid unknown affine inference

NATIVE_CI_OBSERVED. Tested commit 38d3df8464547904b740990880d1d5ccada90c72, run46667509207 job142713398933, success 2026-12-01 14:27 UTC. Frozen protocol ae536fd8fd75ebde0d4849d4f9e9fc623de44183. All360 logged worlds and8640 offers completed, all formal outputs correct; all assertions pass. No independent per-step replay. All actor credits debited; no compute created. Producer net includes fee transfers/rewards, world steps include both actors; distinction essential. All tasks funded sufficiently to finish; no low-liquidity claims.

## All worlds

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|90|2160|626850|2160|0|-310590|0|94|
|unchecked|90|2160|560310|750|30|-208700|0|147|
|validated|90|2160|618390|1560|30|-277160|0|175|
|relearn|90|2160|1203390|7290|90|-848520|0|173|

## Reward100 worlds

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|45|1080|313425|1080|0|-101295|0|94|
|unchecked|45|1080|280155|375|15|-50350|0|147|
|validated|45|1080|309195|780|15|-84580|0|175|
|relearn|45|1080|601695|3645|45|-370260|0|173|

## Reward0 worlds

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|45|1080|313425|1080|0|-209295|0|94|
|unchecked|45|1080|280155|375|15|-158350|0|147|
|validated|45|1080|309195|780|15|-192580|0|175|
|relearn|45|1080|601695|3645|45|-478260|0|173|

## Reward100 breakdown: five matched slopes per cell

### exception=2, query price=6

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34785|120|0|-6115|0|94|
|unchecked|5|120|28905|10|0|-2515|0|147|
|validated|5|120|36745|135|0|-7185|0|175|
|relearn|5|120|70785|480|0|-26275|0|173|

### exception=2, query price=40

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34785|120|0|-10195|0|94|
|unchecked|5|120|28905|10|0|-2855|0|147|
|validated|5|120|36745|135|0|-11775|0|175|
|relearn|5|120|70785|480|0|-42595|0|173|

### exception=2, query price=100

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34785|120|0|-17395|0|94|
|unchecked|5|120|28905|10|0|-3455|0|147|
|validated|5|120|36745|135|0|-19875|0|175|
|relearn|5|120|70785|480|0|-71395|0|173|

### exception=4, query price=6

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34905|120|0|-6175|0|94|
|unchecked|5|120|35575|105|5|-6420|0|147|
|validated|5|120|36315|110|5|-6820|0|175|
|relearn|5|120|66675|375|15|-23590|0|173|

### exception=4, query price=40

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34905|120|0|-10255|0|94|
|unchecked|5|120|35575|105|5|-9990|0|147|
|validated|5|120|36315|110|5|-10560|0|175|
|relearn|5|120|66675|375|15|-36340|0|173|

### exception=4, query price=100

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34905|120|0|-17455|0|94|
|unchecked|5|120|35575|105|5|-16290|0|147|
|validated|5|120|36315|110|5|-17160|0|175|
|relearn|5|120|66675|375|15|-58840|0|173|

### exception=-1, query price=6

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34785|120|0|-6115|0|94|
|unchecked|5|120|28905|10|0|-2515|0|147|
|validated|5|120|30005|15|0|-3095|0|175|
|relearn|5|120|63105|360|0|-21715|0|173|

### exception=-1, query price=40

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34785|120|0|-10195|0|94|
|unchecked|5|120|28905|10|0|-2855|0|147|
|validated|5|120|30005|15|0|-3605|0|175|
|relearn|5|120|63105|360|0|-33955|0|173|

### exception=-1, query price=100

|mode|worlds|correct|paid world steps|queries|rejected candidates|producer net|nonnegative worlds|peak|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|direct|5|120|34785|120|0|-17395|0|94|
|unchecked|5|120|28905|10|0|-3455|0|147|
|validated|5|120|30005|15|0|-4505|0|175|
|relearn|5|120|63105|360|0|-55555|0|173|

Finite native inference of unprovided coefficients is verified within preauthored affine family, not arbitrary algorithm invention. One holdout cannot detect exception at4, production verifier rejects bad candidate and producer abandons model permanently. Holdout at2 catches exception outside actual production, so unnecessary fallback on this cohort. Direct control buys and verifies; repeated learner pays repeated setup. Repeated add evaluation and buyer polling both priced. Positive producer balance (if any) depends on finite buyer-funded transfers, not net world energy or open-ended sustainability. No general confidentiality guarantee; buyer coefficients reside in own authored code and protocol is honest. Next gate: improve native model evaluation cost with paid incremental recurrence/cached differences, diagnose mismatch locally instead of irreversible fallback, compare equally informed direct and learned alternatives at low liquidity; no speculative claim of generalized induction. Historical regression observer failures unresolved. B3/B4 NOT_MET.

## Native output excerpts

```text
2026-12-01T14:27:31.9186760Z a=-2 b=5 e=-1 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:31.9286179Z a=-2 b=5 e=-1 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:31.9383935Z a=-2 b=5 e=-1 price=6 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26981, buyer: 297018 }
2026-12-01T14:27:31.9595227Z a=-2 b=5 e=-1 price=6 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23257, buyer: 294122 }
2026-12-01T14:27:31.9707524Z a=-2 b=5 e=-1 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:31.9801482Z a=-2 b=5 e=-1 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:31.9899139Z a=-2 b=5 e=-1 price=6 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29381, buyer: 294618 }
2026-12-01T14:27:32.0107359Z a=-2 b=5 e=-1 price=6 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 25657, buyer: 291722 }
2026-12-01T14:27:32.0221505Z a=-2 b=5 e=-1 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:32.0314287Z a=-2 b=5 e=-1 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:32.0410879Z a=-2 b=5 e=-1 price=40 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26879, buyer: 297120 }
2026-12-01T14:27:32.0613656Z a=-2 b=5 e=-1 price=40 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 20809, buyer: 296570 }
2026-12-01T14:27:32.0726244Z a=-2 b=5 e=-1 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:32.0819846Z a=-2 b=5 e=-1 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:32.0916374Z a=-2 b=5 e=-1 price=40 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29279, buyer: 294720 }
2026-12-01T14:27:32.1119309Z a=-2 b=5 e=-1 price=40 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23209, buyer: 294170 }
2026-12-01T14:27:32.1231119Z a=-2 b=5 e=-1 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:32.1324638Z a=-2 b=5 e=-1 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:32.1434402Z a=-2 b=5 e=-1 price=100 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26699, buyer: 297300 }
2026-12-01T14:27:32.1636552Z a=-2 b=5 e=-1 price=100 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 16489, buyer: 300890 }
2026-12-01T14:27:32.1748626Z a=-2 b=5 e=-1 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:32.1842684Z a=-2 b=5 e=-1 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:32.1939071Z a=-2 b=5 e=-1 price=100 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29099, buyer: 294900 }
2026-12-01T14:27:32.2143319Z a=-2 b=5 e=-1 price=100 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 18889, buyer: 298490 }
2026-12-01T14:27:32.2254188Z a=-2 b=5 e=2 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:32.2347154Z a=-2 b=5 e=2 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:32.2467167Z a=-2 b=5 e=2 price=6 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26163, buyer: 296488 }
2026-12-01T14:27:32.2747075Z a=-2 b=5 e=2 price=6 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 22345, buyer: 293498 }
2026-12-01T14:27:32.2857914Z a=-2 b=5 e=2 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:32.2952264Z a=-2 b=5 e=2 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:32.3070889Z a=-2 b=5 e=2 price=6 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 28563, buyer: 294088 }
2026-12-01T14:27:32.3299559Z a=-2 b=5 e=2 price=6 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 24745, buyer: 291098 }
2026-12-01T14:27:32.3410082Z a=-2 b=5 e=2 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:32.3504638Z a=-2 b=5 e=2 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:32.3622572Z a=-2 b=5 e=2 price=40 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 25245, buyer: 297406 }
2026-12-01T14:27:32.3849866Z a=-2 b=5 e=2 price=40 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 19081, buyer: 296762 }
2026-12-01T14:27:32.3961842Z a=-2 b=5 e=2 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:32.4055619Z a=-2 b=5 e=2 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:32.4174315Z a=-2 b=5 e=2 price=40 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 27645, buyer: 295006 }
2026-12-01T14:27:32.4404822Z a=-2 b=5 e=2 price=40 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 21481, buyer: 294362 }
2026-12-01T14:27:32.4521461Z a=-2 b=5 e=2 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:32.4614454Z a=-2 b=5 e=2 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:32.4732937Z a=-2 b=5 e=2 price=100 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 23625, buyer: 299026 }
2026-12-01T14:27:32.4959154Z a=-2 b=5 e=2 price=100 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 13321, buyer: 302522 }
2026-12-01T14:27:32.5073962Z a=-2 b=5 e=2 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:32.5166578Z a=-2 b=5 e=2 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:32.5284798Z a=-2 b=5 e=2 price=100 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26025, buyer: 296626 }
2026-12-01T14:27:32.5513529Z a=-2 b=5 e=2 price=100 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 15721, buyer: 300122 }
2026-12-01T14:27:32.5627935Z a=-2 b=5 e=4 price=6 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26365, buyer: 296654 }
2026-12-01T14:27:32.5744480Z a=-2 b=5 e=4 price=6 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26316, buyer: 296569 }
2026-12-01T14:27:32.5862632Z a=-2 b=5 e=4 price=6 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26236, buyer: 296501 }
2026-12-01T14:27:32.6077305Z a=-2 b=5 e=4 price=6 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22882, buyer: 293783 }
2026-12-01T14:27:32.6190758Z a=-2 b=5 e=4 price=6 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28765, buyer: 294254 }
2026-12-01T14:27:32.6305305Z a=-2 b=5 e=4 price=6 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28716, buyer: 294169 }
2026-12-01T14:27:32.6423253Z a=-2 b=5 e=4 price=6 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 28636, buyer: 294101 }
2026-12-01T14:27:32.6637540Z a=-2 b=5 e=4 price=6 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 25282, buyer: 291383 }
2026-12-01T14:27:32.6751581Z a=-2 b=5 e=4 price=40 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25549, buyer: 297470 }
2026-12-01T14:27:32.6866536Z a=-2 b=5 e=4 price=40 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 25602, buyer: 297283 }
2026-12-01T14:27:32.6984561Z a=-2 b=5 e=4 price=40 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 25488, buyer: 297249 }
2026-12-01T14:27:32.7198036Z a=-2 b=5 e=4 price=40 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 20332, buyer: 296333 }
2026-12-01T14:27:32.7311298Z a=-2 b=5 e=4 price=40 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27949, buyer: 295070 }
2026-12-01T14:27:32.7427731Z a=-2 b=5 e=4 price=40 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28002, buyer: 294883 }
2026-12-01T14:27:32.7546848Z a=-2 b=5 e=4 price=40 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 27888, buyer: 294849 }
2026-12-01T14:27:32.7761183Z a=-2 b=5 e=4 price=40 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22732, buyer: 293933 }
2026-12-01T14:27:32.7874061Z a=-2 b=5 e=4 price=100 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24109, buyer: 298910 }
2026-12-01T14:27:32.7989782Z a=-2 b=5 e=4 price=100 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 24342, buyer: 298543 }
2026-12-01T14:27:32.8106544Z a=-2 b=5 e=4 price=100 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 24168, buyer: 298569 }
2026-12-01T14:27:32.8320711Z a=-2 b=5 e=4 price=100 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 15832, buyer: 300833 }
2026-12-01T14:27:32.8433466Z a=-2 b=5 e=4 price=100 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26509, buyer: 296510 }
2026-12-01T14:27:32.8547292Z a=-2 b=5 e=4 price=100 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26742, buyer: 296143 }
2026-12-01T14:27:32.8662982Z a=-2 b=5 e=4 price=100 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26568, buyer: 296169 }
2026-12-01T14:27:32.8876500Z a=-2 b=5 e=4 price=100 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 18232, buyer: 298433 }
2026-12-01T14:27:32.8988950Z a=-1 b=4 e=-1 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:32.9082552Z a=-1 b=4 e=-1 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:32.9180208Z a=-1 b=4 e=-1 price=6 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26981, buyer: 297018 }
2026-12-01T14:27:32.9383179Z a=-1 b=4 e=-1 price=6 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23257, buyer: 294122 }
2026-12-01T14:27:32.9495834Z a=-1 b=4 e=-1 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:32.9589809Z a=-1 b=4 e=-1 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:32.9685628Z a=-1 b=4 e=-1 price=6 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29381, buyer: 294618 }
2026-12-01T14:27:32.9887713Z a=-1 b=4 e=-1 price=6 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 25657, buyer: 291722 }
2026-12-01T14:27:33.0000719Z a=-1 b=4 e=-1 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:33.0096338Z a=-1 b=4 e=-1 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:33.0204817Z a=-1 b=4 e=-1 price=40 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26879, buyer: 297120 }
2026-12-01T14:27:33.0420032Z a=-1 b=4 e=-1 price=40 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 20809, buyer: 296570 }
2026-12-01T14:27:33.0535285Z a=-1 b=4 e=-1 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:33.0629519Z a=-1 b=4 e=-1 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:33.0727202Z a=-1 b=4 e=-1 price=40 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29279, buyer: 294720 }
2026-12-01T14:27:33.0932776Z a=-1 b=4 e=-1 price=40 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23209, buyer: 294170 }
2026-12-01T14:27:33.1045318Z a=-1 b=4 e=-1 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:33.1139410Z a=-1 b=4 e=-1 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:33.1237272Z a=-1 b=4 e=-1 price=100 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26699, buyer: 297300 }
2026-12-01T14:27:33.1456150Z a=-1 b=4 e=-1 price=100 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 16489, buyer: 300890 }
2026-12-01T14:27:33.1569941Z a=-1 b=4 e=-1 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:33.1663549Z a=-1 b=4 e=-1 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:33.1762790Z a=-1 b=4 e=-1 price=100 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29099, buyer: 294900 }
2026-12-01T14:27:33.1965708Z a=-1 b=4 e=-1 price=100 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 18889, buyer: 298490 }
2026-12-01T14:27:33.2078389Z a=-1 b=4 e=2 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:33.2172781Z a=-1 b=4 e=2 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:33.2291559Z a=-1 b=4 e=2 price=6 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26163, buyer: 296488 }
2026-12-01T14:27:33.2517892Z a=-1 b=4 e=2 price=6 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 22345, buyer: 293498 }
2026-12-01T14:27:33.2630838Z a=-1 b=4 e=2 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:33.2725053Z a=-1 b=4 e=2 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:33.2842884Z a=-1 b=4 e=2 price=6 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 28563, buyer: 294088 }
2026-12-01T14:27:33.3070796Z a=-1 b=4 e=2 price=6 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 24745, buyer: 291098 }
2026-12-01T14:27:33.3183118Z a=-1 b=4 e=2 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:33.3276506Z a=-1 b=4 e=2 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:33.3395474Z a=-1 b=4 e=2 price=40 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 25245, buyer: 297406 }
2026-12-01T14:27:33.3623948Z a=-1 b=4 e=2 price=40 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 19081, buyer: 296762 }
2026-12-01T14:27:33.3734744Z a=-1 b=4 e=2 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:33.3829372Z a=-1 b=4 e=2 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:33.3945729Z a=-1 b=4 e=2 price=40 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 27645, buyer: 295006 }
2026-12-01T14:27:33.4174161Z a=-1 b=4 e=2 price=40 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 21481, buyer: 294362 }
2026-12-01T14:27:33.4286624Z a=-1 b=4 e=2 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:33.4379973Z a=-1 b=4 e=2 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:33.4498186Z a=-1 b=4 e=2 price=100 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 23625, buyer: 299026 }
2026-12-01T14:27:33.4725477Z a=-1 b=4 e=2 price=100 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 13321, buyer: 302522 }
2026-12-01T14:27:33.4836714Z a=-1 b=4 e=2 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:33.4929672Z a=-1 b=4 e=2 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:33.5046175Z a=-1 b=4 e=2 price=100 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26025, buyer: 296626 }
2026-12-01T14:27:33.5273373Z a=-1 b=4 e=2 price=100 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 15721, buyer: 300122 }
2026-12-01T14:27:33.5385815Z a=-1 b=4 e=4 price=6 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26365, buyer: 296654 }
2026-12-01T14:27:33.5500834Z a=-1 b=4 e=4 price=6 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26316, buyer: 296569 }
2026-12-01T14:27:33.5617611Z a=-1 b=4 e=4 price=6 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26236, buyer: 296501 }
2026-12-01T14:27:33.5832221Z a=-1 b=4 e=4 price=6 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22882, buyer: 293783 }
2026-12-01T14:27:33.5985532Z a=-1 b=4 e=4 price=6 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28765, buyer: 294254 }
2026-12-01T14:27:33.6100394Z a=-1 b=4 e=4 price=6 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28716, buyer: 294169 }
2026-12-01T14:27:33.6217062Z a=-1 b=4 e=4 price=6 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 28636, buyer: 294101 }
2026-12-01T14:27:33.6431646Z a=-1 b=4 e=4 price=6 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 25282, buyer: 291383 }
2026-12-01T14:27:33.6544182Z a=-1 b=4 e=4 price=40 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25549, buyer: 297470 }
2026-12-01T14:27:33.6657734Z a=-1 b=4 e=4 price=40 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 25602, buyer: 297283 }
2026-12-01T14:27:33.6775197Z a=-1 b=4 e=4 price=40 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 25488, buyer: 297249 }
2026-12-01T14:27:33.6987483Z a=-1 b=4 e=4 price=40 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 20332, buyer: 296333 }
2026-12-01T14:27:33.7099935Z a=-1 b=4 e=4 price=40 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27949, buyer: 295070 }
2026-12-01T14:27:33.7214989Z a=-1 b=4 e=4 price=40 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28002, buyer: 294883 }
2026-12-01T14:27:33.7331633Z a=-1 b=4 e=4 price=40 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 27888, buyer: 294849 }
2026-12-01T14:27:33.7544692Z a=-1 b=4 e=4 price=40 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22732, buyer: 293933 }
2026-12-01T14:27:33.7699509Z a=-1 b=4 e=4 price=100 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24109, buyer: 298910 }
2026-12-01T14:27:33.7814601Z a=-1 b=4 e=4 price=100 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 24342, buyer: 298543 }
2026-12-01T14:27:33.7931404Z a=-1 b=4 e=4 price=100 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 24168, buyer: 298569 }
2026-12-01T14:27:33.8146145Z a=-1 b=4 e=4 price=100 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 15832, buyer: 300833 }
2026-12-01T14:27:33.8259812Z a=-1 b=4 e=4 price=100 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26509, buyer: 296510 }
2026-12-01T14:27:33.8376206Z a=-1 b=4 e=4 price=100 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26742, buyer: 296143 }
2026-12-01T14:27:33.8494412Z a=-1 b=4 e=4 price=100 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26568, buyer: 296169 }
2026-12-01T14:27:33.8708164Z a=-1 b=4 e=4 price=100 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 18232, buyer: 298433 }
2026-12-01T14:27:33.8820584Z a=0 b=3 e=-1 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:33.8914299Z a=0 b=3 e=-1 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:33.9011828Z a=0 b=3 e=-1 price=6 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26981, buyer: 297018 }
2026-12-01T14:27:33.9214932Z a=0 b=3 e=-1 price=6 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23257, buyer: 294122 }
2026-12-01T14:27:33.9325727Z a=0 b=3 e=-1 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:33.9420169Z a=0 b=3 e=-1 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:33.9516130Z a=0 b=3 e=-1 price=6 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29381, buyer: 294618 }
2026-12-01T14:27:33.9719353Z a=0 b=3 e=-1 price=6 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 25657, buyer: 291722 }
2026-12-01T14:27:33.9831525Z a=0 b=3 e=-1 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:33.9925508Z a=0 b=3 e=-1 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:34.0021662Z a=0 b=3 e=-1 price=40 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26879, buyer: 297120 }
2026-12-01T14:27:34.0222907Z a=0 b=3 e=-1 price=40 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 20809, buyer: 296570 }
2026-12-01T14:27:34.0334616Z a=0 b=3 e=-1 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:34.0428463Z a=0 b=3 e=-1 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:34.0524995Z a=0 b=3 e=-1 price=40 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29279, buyer: 294720 }
2026-12-01T14:27:34.0729409Z a=0 b=3 e=-1 price=40 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23209, buyer: 294170 }
2026-12-01T14:27:34.0841314Z a=0 b=3 e=-1 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:34.0935103Z a=0 b=3 e=-1 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:34.1031901Z a=0 b=3 e=-1 price=100 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26699, buyer: 297300 }
2026-12-01T14:27:34.1234116Z a=0 b=3 e=-1 price=100 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 16489, buyer: 300890 }
2026-12-01T14:27:34.1345652Z a=0 b=3 e=-1 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:34.1440327Z a=0 b=3 e=-1 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:34.1540749Z a=0 b=3 e=-1 price=100 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29099, buyer: 294900 }
2026-12-01T14:27:34.1744146Z a=0 b=3 e=-1 price=100 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 18889, buyer: 298490 }
2026-12-01T14:27:34.1856051Z a=0 b=3 e=2 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:34.1949559Z a=0 b=3 e=2 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:34.2068913Z a=0 b=3 e=2 price=6 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26163, buyer: 296488 }
2026-12-01T14:27:34.2296971Z a=0 b=3 e=2 price=6 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 22345, buyer: 293498 }
2026-12-01T14:27:34.2408440Z a=0 b=3 e=2 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:34.2502522Z a=0 b=3 e=2 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:34.2624542Z a=0 b=3 e=2 price=6 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 28563, buyer: 294088 }
2026-12-01T14:27:34.2852595Z a=0 b=3 e=2 price=6 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 24745, buyer: 291098 }
2026-12-01T14:27:34.2965700Z a=0 b=3 e=2 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:34.3058272Z a=0 b=3 e=2 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:34.3175893Z a=0 b=3 e=2 price=40 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 25245, buyer: 297406 }
2026-12-01T14:27:34.3405544Z a=0 b=3 e=2 price=40 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 19081, buyer: 296762 }
2026-12-01T14:27:34.3517848Z a=0 b=3 e=2 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:34.3610987Z a=0 b=3 e=2 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:34.3729366Z a=0 b=3 e=2 price=40 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 27645, buyer: 295006 }
2026-12-01T14:27:34.3955832Z a=0 b=3 e=2 price=40 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 21481, buyer: 294362 }
2026-12-01T14:27:34.4068031Z a=0 b=3 e=2 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:34.4161223Z a=0 b=3 e=2 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:34.4279184Z a=0 b=3 e=2 price=100 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 23625, buyer: 299026 }
2026-12-01T14:27:34.4506755Z a=0 b=3 e=2 price=100 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 13321, buyer: 302522 }
2026-12-01T14:27:34.4618527Z a=0 b=3 e=2 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:34.4711860Z a=0 b=3 e=2 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:34.4830951Z a=0 b=3 e=2 price=100 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26025, buyer: 296626 }
2026-12-01T14:27:34.5057886Z a=0 b=3 e=2 price=100 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 15721, buyer: 300122 }
2026-12-01T14:27:34.5172730Z a=0 b=3 e=4 price=6 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26365, buyer: 296654 }
2026-12-01T14:27:34.5288182Z a=0 b=3 e=4 price=6 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26316, buyer: 296569 }
2026-12-01T14:27:34.5405488Z a=0 b=3 e=4 price=6 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26236, buyer: 296501 }
2026-12-01T14:27:34.5621103Z a=0 b=3 e=4 price=6 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22882, buyer: 293783 }
2026-12-01T14:27:34.5736307Z a=0 b=3 e=4 price=6 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28765, buyer: 294254 }
2026-12-01T14:27:34.5853467Z a=0 b=3 e=4 price=6 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28716, buyer: 294169 }
2026-12-01T14:27:34.5970228Z a=0 b=3 e=4 price=6 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 28636, buyer: 294101 }
2026-12-01T14:27:34.6183074Z a=0 b=3 e=4 price=6 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 25282, buyer: 291383 }
2026-12-01T14:27:34.6296721Z a=0 b=3 e=4 price=40 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25549, buyer: 297470 }
2026-12-01T14:27:34.6412894Z a=0 b=3 e=4 price=40 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 25602, buyer: 297283 }
2026-12-01T14:27:34.6531019Z a=0 b=3 e=4 price=40 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 25488, buyer: 297249 }
2026-12-01T14:27:34.6745247Z a=0 b=3 e=4 price=40 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 20332, buyer: 296333 }
2026-12-01T14:27:34.6858215Z a=0 b=3 e=4 price=40 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27949, buyer: 295070 }
2026-12-01T14:27:34.6974756Z a=0 b=3 e=4 price=40 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28002, buyer: 294883 }
2026-12-01T14:27:34.7092742Z a=0 b=3 e=4 price=40 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 27888, buyer: 294849 }
2026-12-01T14:27:34.7309729Z a=0 b=3 e=4 price=40 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22732, buyer: 293933 }
2026-12-01T14:27:34.7423008Z a=0 b=3 e=4 price=100 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24109, buyer: 298910 }
2026-12-01T14:27:34.7537633Z a=0 b=3 e=4 price=100 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 24342, buyer: 298543 }
2026-12-01T14:27:34.7657456Z a=0 b=3 e=4 price=100 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 24168, buyer: 298569 }
2026-12-01T14:27:34.7871156Z a=0 b=3 e=4 price=100 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 15832, buyer: 300833 }
2026-12-01T14:27:34.7984332Z a=0 b=3 e=4 price=100 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26509, buyer: 296510 }
2026-12-01T14:27:34.8099662Z a=0 b=3 e=4 price=100 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26742, buyer: 296143 }
2026-12-01T14:27:34.8217610Z a=0 b=3 e=4 price=100 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26568, buyer: 296169 }
2026-12-01T14:27:34.8432274Z a=0 b=3 e=4 price=100 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 18232, buyer: 298433 }
2026-12-01T14:27:34.8544651Z a=1 b=2 e=-1 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:34.8637952Z a=1 b=2 e=-1 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:34.8734492Z a=1 b=2 e=-1 price=6 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26981, buyer: 297018 }
2026-12-01T14:27:34.8935713Z a=1 b=2 e=-1 price=6 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23257, buyer: 294122 }
2026-12-01T14:27:34.9049658Z a=1 b=2 e=-1 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:34.9143285Z a=1 b=2 e=-1 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:34.9239839Z a=1 b=2 e=-1 price=6 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29381, buyer: 294618 }
2026-12-01T14:27:34.9440408Z a=1 b=2 e=-1 price=6 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 25657, buyer: 291722 }
2026-12-01T14:27:34.9552306Z a=1 b=2 e=-1 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:34.9644192Z a=1 b=2 e=-1 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:34.9741663Z a=1 b=2 e=-1 price=40 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26879, buyer: 297120 }
2026-12-01T14:27:34.9943962Z a=1 b=2 e=-1 price=40 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 20809, buyer: 296570 }
2026-12-01T14:27:35.0055122Z a=1 b=2 e=-1 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:35.0151843Z a=1 b=2 e=-1 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:35.0247750Z a=1 b=2 e=-1 price=40 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29279, buyer: 294720 }
2026-12-01T14:27:35.0450195Z a=1 b=2 e=-1 price=40 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23209, buyer: 294170 }
2026-12-01T14:27:35.0563953Z a=1 b=2 e=-1 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:35.0658548Z a=1 b=2 e=-1 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:35.0756659Z a=1 b=2 e=-1 price=100 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26699, buyer: 297300 }
2026-12-01T14:27:35.0957879Z a=1 b=2 e=-1 price=100 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 16489, buyer: 300890 }
2026-12-01T14:27:35.1071463Z a=1 b=2 e=-1 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:35.1165440Z a=1 b=2 e=-1 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:35.1263130Z a=1 b=2 e=-1 price=100 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29099, buyer: 294900 }
2026-12-01T14:27:35.1466031Z a=1 b=2 e=-1 price=100 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 18889, buyer: 298490 }
2026-12-01T14:27:35.1579984Z a=1 b=2 e=2 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:35.1675028Z a=1 b=2 e=2 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:35.1794408Z a=1 b=2 e=2 price=6 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26163, buyer: 296488 }
2026-12-01T14:27:35.2021226Z a=1 b=2 e=2 price=6 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 22345, buyer: 293498 }
2026-12-01T14:27:35.2132416Z a=1 b=2 e=2 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:35.2235912Z a=1 b=2 e=2 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:35.2353257Z a=1 b=2 e=2 price=6 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 28563, buyer: 294088 }
2026-12-01T14:27:35.2581630Z a=1 b=2 e=2 price=6 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 24745, buyer: 291098 }
2026-12-01T14:27:35.2694405Z a=1 b=2 e=2 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:35.2787939Z a=1 b=2 e=2 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:35.2906416Z a=1 b=2 e=2 price=40 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 25245, buyer: 297406 }
2026-12-01T14:27:35.3134057Z a=1 b=2 e=2 price=40 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 19081, buyer: 296762 }
2026-12-01T14:27:35.3247340Z a=1 b=2 e=2 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:35.3340886Z a=1 b=2 e=2 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:35.3459929Z a=1 b=2 e=2 price=40 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 27645, buyer: 295006 }
2026-12-01T14:27:35.3689389Z a=1 b=2 e=2 price=40 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 21481, buyer: 294362 }
2026-12-01T14:27:35.3802366Z a=1 b=2 e=2 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:35.3894881Z a=1 b=2 e=2 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:35.4012982Z a=1 b=2 e=2 price=100 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 23625, buyer: 299026 }
2026-12-01T14:27:35.4237927Z a=1 b=2 e=2 price=100 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 13321, buyer: 302522 }
2026-12-01T14:27:35.4351706Z a=1 b=2 e=2 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:35.4445510Z a=1 b=2 e=2 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:35.4565041Z a=1 b=2 e=2 price=100 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26025, buyer: 296626 }
2026-12-01T14:27:35.4790745Z a=1 b=2 e=2 price=100 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 15721, buyer: 300122 }
2026-12-01T14:27:35.4903216Z a=1 b=2 e=4 price=6 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26365, buyer: 296654 }
2026-12-01T14:27:35.5017486Z a=1 b=2 e=4 price=6 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26316, buyer: 296569 }
2026-12-01T14:27:35.5137269Z a=1 b=2 e=4 price=6 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26236, buyer: 296501 }
2026-12-01T14:27:35.5352003Z a=1 b=2 e=4 price=6 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22882, buyer: 293783 }
2026-12-01T14:27:35.5464239Z a=1 b=2 e=4 price=6 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28765, buyer: 294254 }
2026-12-01T14:27:35.5580274Z a=1 b=2 e=4 price=6 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28716, buyer: 294169 }
2026-12-01T14:27:35.5698889Z a=1 b=2 e=4 price=6 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 28636, buyer: 294101 }
2026-12-01T14:27:35.5915261Z a=1 b=2 e=4 price=6 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 25282, buyer: 291383 }
2026-12-01T14:27:35.6029320Z a=1 b=2 e=4 price=40 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25549, buyer: 297470 }
2026-12-01T14:27:35.6145204Z a=1 b=2 e=4 price=40 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 25602, buyer: 297283 }
2026-12-01T14:27:35.6263164Z a=1 b=2 e=4 price=40 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 25488, buyer: 297249 }
2026-12-01T14:27:35.6477075Z a=1 b=2 e=4 price=40 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 20332, buyer: 296333 }
2026-12-01T14:27:35.6588635Z a=1 b=2 e=4 price=40 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27949, buyer: 295070 }
2026-12-01T14:27:35.6704640Z a=1 b=2 e=4 price=40 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28002, buyer: 294883 }
2026-12-01T14:27:35.6822173Z a=1 b=2 e=4 price=40 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 27888, buyer: 294849 }
2026-12-01T14:27:35.7039043Z a=1 b=2 e=4 price=40 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22732, buyer: 293933 }
2026-12-01T14:27:35.7151333Z a=1 b=2 e=4 price=100 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24109, buyer: 298910 }
2026-12-01T14:27:35.7266298Z a=1 b=2 e=4 price=100 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 24342, buyer: 298543 }
2026-12-01T14:27:35.7384099Z a=1 b=2 e=4 price=100 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 24168, buyer: 298569 }
2026-12-01T14:27:35.7596786Z a=1 b=2 e=4 price=100 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 15832, buyer: 300833 }
2026-12-01T14:27:35.7711903Z a=1 b=2 e=4 price=100 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26509, buyer: 296510 }
2026-12-01T14:27:35.7828523Z a=1 b=2 e=4 price=100 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26742, buyer: 296143 }
2026-12-01T14:27:35.7946072Z a=1 b=2 e=4 price=100 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26568, buyer: 296169 }
2026-12-01T14:27:35.8160396Z a=1 b=2 e=4 price=100 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 18232, buyer: 298433 }
2026-12-01T14:27:35.8274170Z a=2 b=1 e=-1 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:35.8368451Z a=2 b=1 e=-1 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:35.8464784Z a=2 b=1 e=-1 price=6 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26981, buyer: 297018 }
2026-12-01T14:27:35.8666904Z a=2 b=1 e=-1 price=6 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23257, buyer: 294122 }
2026-12-01T14:27:35.8779532Z a=2 b=1 e=-1 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:35.8874425Z a=2 b=1 e=-1 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:35.8971052Z a=2 b=1 e=-1 price=6 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29381, buyer: 294618 }
2026-12-01T14:27:35.9174565Z a=2 b=1 e=-1 price=6 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 25657, buyer: 291722 }
2026-12-01T14:27:35.9288060Z a=2 b=1 e=-1 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:35.9381868Z a=2 b=1 e=-1 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:35.9480066Z a=2 b=1 e=-1 price=40 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26879, buyer: 297120 }
2026-12-01T14:27:35.9683517Z a=2 b=1 e=-1 price=40 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 20809, buyer: 296570 }
2026-12-01T14:27:35.9796514Z a=2 b=1 e=-1 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:35.9889707Z a=2 b=1 e=-1 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:35.9987396Z a=2 b=1 e=-1 price=40 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29279, buyer: 294720 }
2026-12-01T14:27:36.0192143Z a=2 b=1 e=-1 price=40 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 23209, buyer: 294170 }
2026-12-01T14:27:36.0305749Z a=2 b=1 e=-1 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:36.0399014Z a=2 b=1 e=-1 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:36.0496447Z a=2 b=1 e=-1 price=100 reward=0 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26699, buyer: 297300 }
2026-12-01T14:27:36.0702197Z a=2 b=1 e=-1 price=100 reward=0 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 16489, buyer: 300890 }
2026-12-01T14:27:36.0816273Z a=2 b=1 e=-1 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:36.0910252Z a=2 b=1 e=-1 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:36.1007363Z a=2 b=1 e=-1 price=100 reward=100 mode=validated Row { steps: 6001, probes: 3, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 29099, buyer: 294900 }
2026-12-01T14:27:36.1209324Z a=2 b=1 e=-1 price=100 reward=100 mode=relearn Row { steps: 12621, probes: 72, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 18889, buyer: 298490 }
2026-12-01T14:27:36.1322613Z a=2 b=1 e=2 price=6 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26377, buyer: 296666 }
2026-12-01T14:27:36.1416481Z a=2 b=1 e=2 price=6 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27097, buyer: 297122 }
2026-12-01T14:27:36.1545210Z a=2 b=1 e=2 price=6 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26163, buyer: 296488 }
2026-12-01T14:27:36.1777705Z a=2 b=1 e=2 price=6 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 22345, buyer: 293498 }
2026-12-01T14:27:36.1891041Z a=2 b=1 e=2 price=6 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28777, buyer: 294266 }
2026-12-01T14:27:36.1984678Z a=2 b=1 e=2 price=6 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29497, buyer: 294722 }
2026-12-01T14:27:36.2102554Z a=2 b=1 e=2 price=6 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 28563, buyer: 294088 }
2026-12-01T14:27:36.2341760Z a=2 b=1 e=2 price=6 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 24745, buyer: 291098 }
2026-12-01T14:27:36.2442801Z a=2 b=1 e=2 price=40 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25561, buyer: 297482 }
2026-12-01T14:27:36.2536742Z a=2 b=1 e=2 price=40 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 27029, buyer: 297190 }
2026-12-01T14:27:36.2655166Z a=2 b=1 e=2 price=40 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 25245, buyer: 297406 }
2026-12-01T14:27:36.2882266Z a=2 b=1 e=2 price=40 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 19081, buyer: 296762 }
2026-12-01T14:27:36.2995078Z a=2 b=1 e=2 price=40 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27961, buyer: 295082 }
2026-12-01T14:27:36.3087858Z a=2 b=1 e=2 price=40 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29429, buyer: 294790 }
2026-12-01T14:27:36.3207136Z a=2 b=1 e=2 price=40 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 27645, buyer: 295006 }
2026-12-01T14:27:36.3434459Z a=2 b=1 e=2 price=40 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 21481, buyer: 294362 }
2026-12-01T14:27:36.3548006Z a=2 b=1 e=2 price=100 reward=0 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24121, buyer: 298922 }
2026-12-01T14:27:36.3642465Z a=2 b=1 e=2 price=100 reward=0 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 26909, buyer: 297310 }
2026-12-01T14:27:36.3760852Z a=2 b=1 e=2 price=100 reward=0 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 23625, buyer: 299026 }
2026-12-01T14:27:36.3989544Z a=2 b=1 e=2 price=100 reward=0 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 13321, buyer: 302522 }
2026-12-01T14:27:36.4102680Z a=2 b=1 e=2 price=100 reward=100 mode=direct Row { steps: 6957, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26521, buyer: 296522 }
2026-12-01T14:27:36.4197376Z a=2 b=1 e=2 price=100 reward=100 mode=unchecked Row { steps: 5781, probes: 2, sales: 24, rejected: 0, correct: 24, peak: 147, producer: 29309, buyer: 294910 }
2026-12-01T14:27:36.4316150Z a=2 b=1 e=2 price=100 reward=100 mode=validated Row { steps: 7349, probes: 27, sales: 24, rejected: 0, correct: 24, peak: 175, producer: 26025, buyer: 296626 }
2026-12-01T14:27:36.4545175Z a=2 b=1 e=2 price=100 reward=100 mode=relearn Row { steps: 14157, probes: 96, sales: 24, rejected: 0, correct: 24, peak: 173, producer: 15721, buyer: 300122 }
2026-12-01T14:27:36.4658165Z a=2 b=1 e=4 price=6 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26365, buyer: 296654 }
2026-12-01T14:27:36.4773957Z a=2 b=1 e=4 price=6 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26316, buyer: 296569 }
2026-12-01T14:27:36.4892482Z a=2 b=1 e=4 price=6 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26236, buyer: 296501 }
2026-12-01T14:27:36.5106988Z a=2 b=1 e=4 price=6 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22882, buyer: 293783 }
2026-12-01T14:27:36.5222740Z a=2 b=1 e=4 price=6 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 28765, buyer: 294254 }
2026-12-01T14:27:36.5338962Z a=2 b=1 e=4 price=6 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28716, buyer: 294169 }
2026-12-01T14:27:36.5455974Z a=2 b=1 e=4 price=6 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 28636, buyer: 294101 }
2026-12-01T14:27:36.5669088Z a=2 b=1 e=4 price=6 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 25282, buyer: 291383 }
2026-12-01T14:27:36.5782493Z a=2 b=1 e=4 price=40 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 25549, buyer: 297470 }
2026-12-01T14:27:36.5897624Z a=2 b=1 e=4 price=40 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 25602, buyer: 297283 }
2026-12-01T14:27:36.6015742Z a=2 b=1 e=4 price=40 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 25488, buyer: 297249 }
2026-12-01T14:27:36.6230861Z a=2 b=1 e=4 price=40 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 20332, buyer: 296333 }
2026-12-01T14:27:36.6344666Z a=2 b=1 e=4 price=40 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 27949, buyer: 295070 }
2026-12-01T14:27:36.6459767Z a=2 b=1 e=4 price=40 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 28002, buyer: 294883 }
2026-12-01T14:27:36.6578026Z a=2 b=1 e=4 price=40 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 27888, buyer: 294849 }
2026-12-01T14:27:36.6792014Z a=2 b=1 e=4 price=40 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 22732, buyer: 293933 }
2026-12-01T14:27:36.6905009Z a=2 b=1 e=4 price=100 reward=0 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 24109, buyer: 298910 }
2026-12-01T14:27:36.7020366Z a=2 b=1 e=4 price=100 reward=0 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 24342, buyer: 298543 }
2026-12-01T14:27:36.7138130Z a=2 b=1 e=4 price=100 reward=0 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 24168, buyer: 298569 }
2026-12-01T14:27:36.7355145Z a=2 b=1 e=4 price=100 reward=0 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 15832, buyer: 300833 }
2026-12-01T14:27:36.7468464Z a=2 b=1 e=4 price=100 reward=100 mode=direct Row { steps: 6981, probes: 24, sales: 24, rejected: 0, correct: 24, peak: 94, producer: 26509, buyer: 296510 }
2026-12-01T14:27:36.7584990Z a=2 b=1 e=4 price=100 reward=100 mode=unchecked Row { steps: 7115, probes: 21, sales: 24, rejected: 1, correct: 24, peak: 147, producer: 26742, buyer: 296143 }
2026-12-01T14:27:36.7703466Z a=2 b=1 e=4 price=100 reward=100 mode=validated Row { steps: 7263, probes: 22, sales: 24, rejected: 1, correct: 24, peak: 175, producer: 26568, buyer: 296169 }
2026-12-01T14:27:36.7916822Z a=2 b=1 e=4 price=100 reward=100 mode=relearn Row { steps: 13335, probes: 75, sales: 24, rejected: 3, correct: 24, peak: 173, producer: 18232, buyer: 298433 }
2026-12-01T14:27:36.7917635Z test c38_r7_native_paid_unknown_affine ... ok
2026-12-01T14:27:36.7918442Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.89s
```
