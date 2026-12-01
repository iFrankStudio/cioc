# C38-R3 — native runtime construction versus static controls

Parent a1bbab060c6a4a304e1a9115b1d8b8816d31699b. Integration test fade16426c485855c682a42c254ecdab3df16ba3; CI 2039bd8bfceedc2e6a7e7ec14b99b7f4f59279ea. Status NATIVE_PENDING until actual logs are retrieved. No kernel change. Uses C38-R1 opt-in normal-Halt reclaim.

## Protocol

192 worlds: all16 four-bit recipes × batch lengths1/16/128/512 ×3 arms, initial seed7, amount3. Shared cells contain count, seed, amount, four binary Add/Sub flags and result/receipt. Flags constitute supplied task information, not hidden target or induced algorithm. Every loop applies four ordered operations using accumulator, amount and descending counter, including reversed operand order at sites2/3. All arms must compute identical exact outputs, independently checked by observer. No host changes or refill during execution. Initial20000 private credits, strict capacity1024, max512 nodes, shared cell limit16. Each native step paid, conserved total inventory checked after each; final normal Halt reclaims all executable state and transfers unused credits to pool, shared inputs and output persist. Observer validates no traps, one completion receipt, final9 cells, zero graph objects, no remaining actors, exact value and total ledger.

- Interpreter reads each flag in every iteration (Const/Read/Branch then Add/Sub).
- Hoisted static decision tree reads flags once and chooses one of sixteen pre-authored loop bodies. No host selects a winning code path. Larger initial graph than interpreter.
- Construct root creates graph, copies15 inert template nodes with already-authored child-local control edges, generates four arithmetic nodes from five-word descriptors explicitly written by guest using paid flag reads and ordinary instructions, GraphEncode. Deletes all five descriptor cells, transfers6000 existing credits to child, polls paid receipt until done, then halts. Child halts and is reclaimed. GraphEncoded tag/index, copied count and launch size asserted. Templates contain placeholder Add nodes not copied at the four generated sites. Not autonomous discovery, only runtime construction of a provided recipe. One batch per world, no persistent parent after final Halt; repeated reusable construction not yet tested. Parent polling is deliberately charged rather than free host synchronization.

## Frozen analytical predictions (not measured)

Interpreter instructions =12+19N; hoisted =24+7N. Construction: 123 parent instructions through launch (1 GraphNew +30 copy setup/copy +80 descriptor-generation +10 descriptor deletion +2 launch setup/launch); child L=12+7N; parent polls after launch, predicted postlaunch steps 2*ceil((L-1)/2)+2 under normal round-robin scheduling. Thus total predicted 123+L+2*ceil((L-1)/2)+2. Predicted initial node counts interpreter35, hoisted169, builder146 (including19 inert template nodes). Peak occupied units interpreter45, hoisted179, construction181 (graph19 + header + five descriptor cells while parent live), subject to native verification.

| N | interpreter | hoisted | construct predicted |
|---:|---:|---:|---:|
|1|31|31|162|
|16|316|136|373|
|128|2444|920|1941|
|512|9740|3608|7317|

Predicted dynamic construction can beat repeated interpretation at long horizon but cannot beat hoisted control in this restricted family. No claim that either wins against all optimized data-driven evaluators: algebraic composition of affine operations may be an even stronger baseline. Must account for construction storage, scheduling/polling, and resource conservation. Correct final outputs are not transactional external service payments or evidence of survival; finite batch spends credits, no rewards. No arbitrary multiplication/division or new opcode. Next after native run, investigate communication amortization and a less enumerably small recipe family, include compact static evaluator and stronger algebraic alternative, then persistent root and repeated paid task selection. B3/B4 NOT_MET.

Native command: cd cl0 && cargo test --locked -p cl0-world --test cl1b_c38_r3_native_construction_economics -- --nocapture
