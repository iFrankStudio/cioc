# C38-R25a — exact equally spaced experience fit: algebra preflight

Parent 7aa53c0e44d88932e376d7174f200f04f9616731. HOST_PREFLIGHT_OBSERVED; NATIVE_NOT_RUN. No kernel or actor changes. Follow-up to R24: generalize the adjacency restriction, but do not claim native feasibility or improved survival from interpolation alone.

For sorted distinct production keys x,x+h,x+2h, h>0, represent f(k)=b+s*k+c*k*(k-1)/2. Compute c=(y2-2*y1+y0)/h²; reject unless exact integer division. Compute s=(2*(y1-y0)-c*h*(2*x+h-1))/(2*h); reject unless exact integer division. Compute b=y0-s*x-c*x*(x-1)/2. No rounding. Descending arrival order must reverse observations before interpolation. A bounded native implementation must charge every operation, reject before overflow or budget exhaustion, and leave old materialized state unchanged until validation.

Host preflight enumerates all equal-spaced triples in width 7/28 and slopes -2/2, both ascending and descending temporal arrival; clean stable phases, arbitrary mixed clean phase assignments (not a frequency distribution), stable local exception x=7 and stable alias x>=9 (+11), including clean controls in local/alias arms. Anchor is independently acquired f(0) in current phase (last chronological sample). Second hypothetical independent holdout chooses a production key maximizing minimum distance to triple keys, low key on ties. No native service timing, no actual query payments, no adaptation, no trace replay; enumerated cases are correlated and counts are not rates of actual deployed failure. Arbitrary includes adjacent. Local/alias include clean controls. All counts aggregate both widths and slopes.

|scenario|spacing|cases|exact|anchor pass|anchor false accept|dual pass|dual false accept|
|---|---|---:|---:|---:|---:|---:|---:|
|stable|adjacent|372|372|372|0|372|0|
|stable|arbitrary|2292|2292|2292|0|2292|0|
|mixed|adjacent|2976|2976|0|0|0|0|
|mixed|arbitrary|18336|3474|0|0|0|0|
|local|adjacent|248|248|224|100|224|100|
|local|arbitrary|1528|1468|1444|680|1444|680|
|alias|adjacent|248|248|148|24|128|4|
|alias|arbitrary|1528|1296|796|32|768|4|

False accept means candidate differs from current target at any production-domain key despite passing the specified holdout(s). Stable model recovery and every exact interpolation checked by assertions. Even two holdouts do not generally identify the entire domain; representative surviving counterexamples:
```json
{
  "local/adjacent": {
    "ks": [
      4,
      5,
      6
    ],
    "ys": [
      -3,
      -5,
      -7
    ],
    "held": 10,
    "model": [
      5,
      -2,
      0
    ],
    "current": [
      5,
      -2,
      0,
      7,
      false
    ],
    "witness": 7
  },
  "local/arbitrary": {
    "ks": [
      4,
      5,
      6
    ],
    "ys": [
      -3,
      -5,
      -7
    ],
    "held": 10,
    "model": [
      5,
      -2,
      0
    ],
    "current": [
      5,
      -2,
      0,
      7,
      false
    ],
    "witness": 7
  },
  "alias/adjacent": {
    "ks": [
      6,
      7,
      8
    ],
    "ys": [
      52,
      66,
      82
    ],
    "held": 4,
    "model": [
      10,
      2,
      2
    ],
    "current": [
      10,
      2,
      2,
      -1,
      true
    ],
    "witness": 9
  },
  "alias/arbitrary": {
    "ks": [
      6,
      7,
      8
    ],
    "ys": [
      52,
      66,
      82
    ],
    "held": 4,
    "model": [
      10,
      2,
      2
    ],
    "current": [
      10,
      2,
      2,
      -1,
      true
    ],
    "witness": 9
  }
}
```

## Next native decision (not executed)
Preserve R24 experience, refresh, and off controls. Compare a rolling three-distinct-error-key equal-spacing learner allowing both directions, with non-equally-spaced triples retaining last two chronological distinct observations; repeated current key replaces its sample. Do not read host phase or hidden target. On valid arithmetic candidate, require the existing paid f(0) anchor; separately compare a second paid farthest production-key holdout, with matched query controls and identical per-publication verification. Track triplet eligibility, arithmetic rejected, holdout rejected, actual charged compute, probe count, old-policy retention, full-domain mismatch, verified receipts, strict final credit and paired net. Keep horizon/schedules/credit from R24 first; low-credit trial separate, no claim until complete horizon measured. Cap arithmetic using native credit gate and deterministic work bound; avoid adding continuous monitoring. If arbitrary spacing costs erase the value, keep R24 adjacent policy. The extra holdout is a separate factor, not a change silently confounded with spacing. No unrestricted model-family discovery, no autonomous evolution milestone. Historical observer failures unresolved; B3/B4 NOT_MET.

Reproduce: node cl1b/analysis/c38_r25a_equal_spacing_preflight.mjs
