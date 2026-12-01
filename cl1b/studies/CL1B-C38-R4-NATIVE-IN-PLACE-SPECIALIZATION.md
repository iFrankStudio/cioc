# C38-R4 — same-process compact specialization

Parent a92d9f66b3ee7a6e0c0b1b059284313a811bbdb5. R3 native confirmation: workflow 46609381523, job 142510357183, successful; all64 logged paired rows (192 worlds) verified against prior cost predictions. At N1/16/128/512 interpreter paid31/316/2444/9740, hoisted31/136/920/3608, construct162/373/1941/7317. Peaks45/179/181; construct polls9/62/454/1798. All outputs correct, actual GraphEncoded4, copied15, launched1 per constructed world, conservation and cleanup assertions pass. First R3 compilation failure E0689 was fixed by explicit usize loop index. Separate broad historical regression run46609381540 native-cl1b job142510358841 reports 28 observer failures; causes not verified, no global regression pass claimed, not evidence the R3 gate failed.

## R4 protocol

Test 4659fe69998960961dae30bce33caa04de7d94df, dedicated CI 9f19289f6a0f1163f085da7aeb7274115b85880b, run46609908425 initially in progress. No kernel changes. Same recipe/input and exact arithmetic as R3. All16 masks x4 horizons x4 arms at cap1024 (256 worlds), plus interpreter and in-place at cap64 (128 worlds); 64 hoisted admission checks at cap64 fail preflight by footprint, not executed worlds. Total384 executable worlds if all tests complete. Each world starts20000 credits and nine cells, no external reward or refill, opt-in normal halt reclaim. In-place root reads flags once, computes desired preexisting arithmetic node index via Add, patches one loop-entry anchor and both predecessor variants at each later site (seven paid PatchNext attempts). Setup30 instructions. Four arithmetic sites each preauthored add/sub; one anchor per iteration, loop counter; no child, no polling, no extra allocations. Same-code off control suppresses PatchNext effects; intentionally computes mask0, observer records wrong result count vs intended mask, not necessarily all nonzero masks because distinct recipes may coincide. No guarantee of publication safety; receipt is completion signal, not independent verified publication. Exact event count of changed edges expected popcount(mask bit0)+2*popcount(other bits), including zero changes for mask0. All resource conservation, no trap, final cells9, reclaim all actors asserted. Static decision tree is strong but not optimized affine algebra baseline. In-place is selection of preauthored operations and routing, not dynamic instruction construction or discovery.

Frozen predicted cost =42+8N; static interpreter =12+19N; hoisted =24+7N.

| N | interpreter | hoisted | R3 construct observed | R4 in-place predicted |
|---:|---:|---:|---:|---:|
|1|31|31|162|50|
|16|316|136|373|170|
|128|2444|920|1941|1066|
|512|9740|3608|7317|4138|

Peaks45/179/64 respectively for interpreter/hoisted/in-place predicted. In-place fits cap64, hoisted does not. This is an explicit compute/storage tradeoff, not claim of unique self-modification value or all-around optimality. R4 only one batch per actor; repeated re-specialization not yet tested. Next: after native verification, introduce successive recipes in same living root, compare paid updates vs static/shared compact evaluator and exact algebraic compression; assess whether generic live replacement is needed instead of adding kernel primitive prematurely. B3/B4 NOT_MET.

Native command: cd cl0 && cargo test --locked -p cl0-world --test cl1b_c38_r4_native_in_place_specialization -- --nocapture
