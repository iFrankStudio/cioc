# CL1B C39 R24N-T — retrospective exposure preflight

Parent checkpoint: 91fbb26cb1683ee39670d503f0287df4307c7582. Original native R24N-S run: https://github.com/iFrankStudio/cioc/actions/runs/48216692333 (source fd79a6a224413b2734467af7b930f65c4dc00786). This is a retrospective exposure audit, not a new native experiment, and not an amendment to the T factorial preregistration.

## Method and result

Fetched all eight original native job logs from GitHub Actions; each contains 2,304 SALE rows. Grouped by arm, stream, advance and ordered by epoch. Restricted the exposure analysis to arms 6 and 8: 64 trajectories × 64 requests = 4,096 SALE rows. Classify terminal conflicts by occurrence within life, publication ordinal (increment on saved), and inferred pre-conflict RETRY state. Start RETRY=0; after feedback_mismatch set RETRY=deferred, after successful restored or saved reset to zero. This reconstruction follows the H/J/L paid graph and its observer assertion of RETRY==VALID at mismatch completion; it is an observer inference from request boundary records, not an instruction-level state replay. A later conflict with inferred RETRY=1 is forced discard regardless of permission; RETRY=0 is a candidate for a later-policy intervention, not evidence of benefit.

| Schedule | First terminal conflicts | Later candidate (RETRY=0) | Later forced (RETRY=1) | Lives with later candidate / 16 | Candidate epochs, observed |
|---|---:|---:|---:|---:|---|
| migrating | 16 | 16 | 16 | 16 | 30 |
| return21 | 16 | 16 | 8 | 8 | 21,30 |
| return24 | 16 | 16 | 16 | 16 | 24 |
| return27 | 16 | 16 | 16 | 16 | 27 |
| total | 64 | 64 | 56 | 56/64 | |

All first terminal conflicts were at epoch16, on publication ordinal 2, with inferred RETRY=0. All 64 later candidate events were after a new publication relative to first conflict; none was a second chance on the original publication. In the permit-first trajectories the epoch18 original-publication conflict had RETRY=1. Return21 permit-first has no later candidate; skip-first has two on distinct new publications (21,30). In all other schedules both fixed endpoints have exactly one later candidate per trajectory. Across four finance/order settings each arm/variant has identical event classification within each schedule. There are 184 total terminal conflicts across the affected trajectories. No new worlds; no unseen cohort.

Job mapping, control then flipped:
- migrating: 148006223404 / 148006224064
- return21: 148006222984 / 148006223300
- return24: 148006223382 / 148006223706
- return27: 148006223355 / 148006223360

## T implementation constraints derived from source

The J history path branches directly to discard or retry_check. H defines retry_check as a read of RETRY followed by branch to discard if nonzero, defer otherwise. Publication resets RETRY and TERMINAL_SEEN; successful restore resets RETRY. Therefore T must only choose discard vs the original retry_check; it must never jump straight to defer. It must read actual TERMINAL_SEEN on affected arms even for permit-first, since the original permit endpoint uses Const(0) and cannot distinguish terminal from ordinary conflicts. Preserve the original nonterminal retry path. A first-ever terminal-conflict marker must not be reset by publication or ordinary restore; its write must occur before the chosen action and be charged. Both endpoints require extra paid bookkeeping and therefore must be checked against S timing/truth/throughput rather than assumed equivalent.

No isolated persistent memory address has been verified yet. Known reserved addresses VALID=3100, RETRY=3101, TERMINAL=3102, ACTIVE=3103, TERMINAL_SEEN=3104; adjacent address availability cannot be assumed. Materialized historical fixture and every reachable direct/indirect access range must be checked before allocating a marker. Do not implement an actor-visible host epoch or schedule as a substitute. Next: complete isolated-location audit, implement four equal-bookkeeping factorial cells per pause base, original controls, and run native validation. This preflight is an additional retrospective analysis chosen to quantify experimental exposure, not a change to the registered study. B3/B4 remain NOT MET.
