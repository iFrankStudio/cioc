# R24N-U18-R1 and U19: static grammar versus actual rejection coverage

2026-12-11 UTC. U18 native termination census 48809135677 remained in progress during the initial review. No U18 acceptance inferred from static inspection.

## Exact static grammar census

Read TABLE directly from common.rs. Frozen generator PC433–475 uses row zero for the first digit, otherwise row 1+previous digit; the six legal operation values precede sentinel 6. Several entries are duplicated (e.g. the row following operation 2 contains 2,2,2,4,4,5), so the distinct grammar is smaller than the mathematical superset.

| Length | Distinct grammar recipes |
|---|---:|
| 0 | 1 |
| 1 | 6 |
| 2 | 28 |
| 3 | 132 |
| 4 | 624 |
| 5 | 2948 |
| Total | 3739 |

The total equals the counter constant at PC1659/1673. Source-parsed independent JavaScript enumeration produced 204 training-compatible distinct grammar recipes, with response partition [1,1,1]:200; [1,0,1]:1; [0,1,0]:2; [1,1,0]:1. The target is represented. The [1,1,2] evidence is unsatisfiable within this grammar; [1,1,0] is satisfiable by one grammar recipe, though it is wrong on the finite verification domain as shown by the prior superset analysis. No proof of semantic completeness of the pruning for arbitrary domains, no proof that the native execution enumerates all 3739 candidates, and no sound exhaustion claim from the counter equality alone.

Python analyzer cl1b/analysis/r24nu18r1_source_grammar.py reproduces the static calculation; CI pending at submission.

## U19 observational coverage pilot

Source c18dbc6a3ddfced80b3d07917c7e77acdaa91fc0. Reproduce one frozen U17 control job (36 lives) and require exact historical parsed logs including resource, publication and exposure equality. Detailed candidate tracing is restricted to one prespecified affected configuration (arm6/stream0/advance0) and epochs27/30 after restart/restoration markers. Record candidate length and digits at PC564; record observed native rejections at PC610->526 and passes at PC623. The independent observer accepts a rejection witness only if the input/address and label belong to the final frozen evidence, the native computed result equals the independent recipe evaluation, and the result differs from the label. Count distinct verified rejections against the static grammar, explicitly report missing recipes, outside-grammar candidates, missing outcomes and exclusions. No assertion that full coverage occurs; no automatic inference from admission counts, and no unverified candidate treated as rejected. This is a first trace of relevant paths, not a completeness proof for every native rejection path. A partial trace can only yield a lower bound on observed verified rejections; missing trace records do not prove a candidate was never evaluated. No new actor inputs or paid instructions, no policy changes. CI separately verifies the static analyzers.

If full coverage is not observed, distinguish alternate rejection paths, prior stages and sound pruning before considering paid proof construction. Even full observer coverage in a frozen case would not be an actor-readable certificate. B3/B4 NOT MET. U19 pending at this checkpoint.
