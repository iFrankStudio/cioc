# C38-R0 — native reusable knowledge slot and graph lifetime preflight

Parent 5777f55bca63c9e63fce9ca944eec25de522afb3; native test a80f95a453355bd73662e9c43a8d1845aa1e6bdd; CI workflow 0e04a82c893d64381adedba140c54a39136fe9b4. Evidence status: SOURCE_AUDIT_AND_SUBSET_MODEL_ONLY, native execution NOT VERIFIED.

## Source audit

Inspected cl0/crates/world/src/lib.rs, blob 72e8d66a1c25dad930cedd9935448a84336b803b. CIL has four i64 registers, Add/Sub (no direct Mul/Div), paid ordinary Read/Write/Delete, PatchConst/PatchNext, CloneNode and graph object operations. GraphReplace replaces one graph-object node using five existing descriptor cells; not a general live-code replacement opcode. GraphDrop removes an owned graph object; GraphLaunch moves its nodes into a new process rather than copying, consuming graph header and creating strict process header. Halt/trap set stopped=true without deleting process; occupied_units counts all process code and headers, including stopped processes. CloneNode appends to live code, no corresponding live-node removal. Thus repeated launch or append is not a sustainable allocation/reclamation strategy under strict capacity without a separate mechanism. Source interpretation only, not a native measurement.

## Frozen native tests

1. C38 reusable knowledge slot: same C36 paid buyer protocol, 24 offers with offset 3 for first8, 7 for next8, 3 for last8; x=1..24. Initial producer220, buyer15000, no pool, eight shared cells, 37 producer nodes,29 buyer nodes, strict storage76. Compare cached offset in shared cell15, real PatchConst of producer node13, retained register3; equal-length paths, same initial knowledge, all pay for probes (6 transfer plus instruction fees) and buyer verification. Literal_off uses existing narrowly scoped suppression at producer PC11 target13; all other instructions unchanged. Buyer pays100 only on correct candidate; formal publication follows ack. No host credits/refills or patch; host changes offered input/offset only after completed receipt. All three representations preauthored, not autonomous algorithm invention; register variant specifically retains offset across production, but uses r3 for probe fee and replaces it after paid observation. Padding unused cell15 and one instruction to equalize footprint/path cost biases against possible optimized register/data alternatives; no claim of uniquely useful executable mutation.

Independent JS subset interpreter preflight of instruction vectors (executed in research tool, not Rust): predicted:

| arm | complete | paid world steps | probes | sales | rejected candidates | install attempts | final producer credits |
|---|---:|---:|---:|---:|---:|---:|---:|
|cell|24|2443|3|24|2|3|1380|
|literal|24|2443|3|24|2|3|1380|
|register|24|2443|3|24|2|3|1380|
|literal_off|0|391|4|0|3|3|0|

No modeled wrong formal publication; rejected candidates are not formal outputs. Predictions frozen in Rust assertions, not native observations. Three installations correspond to 3 -> 7 -> 3 (initial install then change and restoration). Effect suppression removes learning at the chosen storage location, not proof that source edits are necessary when equivalent memory exists. No broad semantic claim from one schedule.

2. Reclaim unlaunched object: guest repeatedly creates graph, copies one Halt, drops graph; strict cap8, parent footprint6. Predicted four cycles16 paid steps, peak8, back to6 after every drop, graph_count0, no credits remaining. Tests actual native occupancy rather than virtual free resource accounting.

3. Halted launched graph retention: parent footprint7, strict cap13; creates/copies one Halt and launches with one transferred credit. Each child halts, but retains two strict units; predict three stopped children, occupancy13, fourth GraphNew traps parent, no graph object remains. Tests current lifetime limitation, not an implementation of reclamation.

## Verification status and next gate

Local execution blocked: neither cargo nor rustc available; container GitHub DNS resolution failed. GitHub connector can read and write repository. Dedicated workflow added without skip-ci, separate jobs for C38 and outstanding C36 R6/R7/R8. Commit status returned empty; workflow run listing returns empty and connector documentation restricts that listing to pull-request runs. This does not establish whether push CI ran or passed. Earlier C36 status also empty. No native pass/fail asserted. Obtain actual job logs/artifacts before promoting evidence. Next if C38 passes: compare unpadded equally informed representations and design generic bounded code replacement/reclamation semantics only if needed, with no host semantic repair or hidden free credits. Until then retain source-audit tier. B3/B4 NOT_MET.

Native command: cd cl0 && cargo test --locked -p cl0-world --test cl1b_c38_r0_native_reuse_lifetime -- --nocapture
