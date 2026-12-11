# R24N-U17-R1: finite recipe consistency and limits of replay agreement

2026-12-11 UTC. U17 [48807394449](https://github.com/iFrankStudio/cioc/actions/runs/48807394449) completed during this research turn: native jobs 150061348645 and 150061348047 and comparison 150064165019 all SUCCESS. Source inspection of r24n_continuation.rs shows the baseline helper compares stored query responses to newly paid responses, and only then copies the search frontier. Equality does not itself establish truth. The native customer/correctness gate remains separate.

## Native acceptance

Independently parsed both full U17 native logs and frozen U10 corrupt controls (149923516410 and 149923516744). Each log has 36 lives and 2304 completed requests; U17 adds 72 native lives and 4608 completed requests. All eight affected deterministic configurations agree. At epoch30 the corrupted third response agrees with its stored corrupted value; both policies restore the checkpoint, report zero feedback mismatch, reach status3, spend 766732 world steps, publish no new checkpoint and complete no sale. At epoch33 the now-clean response conflicts and both policies defer once. First later hard sale at epoch48 for both. Retention minus one-strike discard lifetime sales, net and world expenditure are all zero within U17. Against U10 old-corruption-only, the same retention policy loses 282522 net and spends 282522 extra steps with unchanged sales; the same one-strike discard policy loses one sale and 6278561 net, spending 278327 extra steps. The historical epoch30 request cost was 2875/2878 respectively, with no restore. Thus correlated false agreement is a concrete failure of the replay predicate, not a false successful transaction. No independent random trials, no autonomous learner.

## Independent offline calculation

Parsed TRAIN (24 distinct input triples) and task 1 recipe [5,0,0,4,4] directly from common.rs and r24k.rs at 6a08d219b2bc9800277e7c79f3668d4aa2f83b45. Evaluated the mathematical superset of 9,331 sequences of length 0 through 5 over the six recipe operations (not a claim of exact native enumeration order or pruning). Of these, 289 agree with all 24 frozen training labels. Across the three paid replay inputs (9,1,-6), (-9,1,-9), (9,1,-5), their complete response partition is:

| Response vector | Consistent recipes |
|---|---:|
| [1,1,1] | 282 |
| [1,0,1] | 1 |
| [0,1,0] | 3 |
| [1,1,0] | 3 |

The clean vector [1,1,1] leaves 282 recipes, all equivalent to the target on the tested finite [-15,15]^3 domain (29,791 triples). This does not assert equivalence on all integers. The positive third corruption [1,1,2] leaves zero recipes. Removing its third observation leaves 285; removing either of the other two leaves zero. The negative third corruption [1,1,0] leaves three recipes, all incorrect on the tested domain; deleting the first, second or third query leaves 6, 3 or 285 respectively. Thus equal replay responses can be jointly impossible under a bounded model, or can be internally consistent but wrong. Agreement and satisfiability are distinct from truth.

These counts were computed independently in JavaScript in this research turn, including the finite-domain checks; the response partition was independently recomputed from source-parsed inputs. A reproducible Python analyzer, cl1b/analysis/r24nu17r1_recipe_consistency.py, has been committed with asserted counts but has not yet been run in repository CI. It is observer-only, reconstructs training labels from frozen fixture truth, and introduces no information or computation to the actor. No new native worlds. These are known-case diagnostic calculations, not heldout validation or an evolved epistemic mechanism.

## Next research gate

The question is no longer just retry duration: a bounded search may in principle expose a contradiction without any new world query, but only if the actor pays for a sound exhaustion witness. No contradiction may be inferred from a budget stop, a partial enumeration, an unsupported model class, or a terminal status alone. Zero surviving recipes means the supplied evidence and model class are inconsistent, not automatically that a particular response is faulty. In the negative-corruption case, model consistency cannot disambiguate truth at all.

With U17 native acceptance complete, inspect the existing native exhaustion/status3 path and its completeness relative to the finite recipe set. Establish paid witness semantics before attempting a native evidence-quarantine mechanism. If an exhaustive witness is too costly, retain that negative economic result. No free offline oracle, externally supplied suspect index, new truth channel or predetermined error-location policy may be installed. The preexisting research goal remains endogenous resource-efficient individual adaptation, not a researcher-selected collection of fixed heuristics. B3/B4 NOT MET.
