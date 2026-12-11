# R24N-U21a: bounded paid candidate ledger append (preregistered)

Prerequisite: U20a/b accepted, source d33eb70. Objective: isolate native append and fail-closed overflow before integrating paid search. No known residual list in actor state; no new opcode, free host callback or world capacity change.

## Resource envelope

U20a observed headroom: 299 data cells, 1039 shared units, 931 seller nodes, not a guarantee for new trajectories. Assign 96 entries (192 cells) from a 224-cell incremental envelope; reserve 32 cells for headers and scratch, leaving 75 observed data units uncommitted. This is an engineering allocation from the measured envelope, not the known residual cardinality. Use addresses 4032..4223 for pairs (packed recipe ID, evidence version), 4020..4027 for metadata, 4000..4015 for codec workspace; remaining addresses reserved. Count at 4020; sticky overflow at 4021. Zero ID means empty, valid IDs are positive. Set provisional incremental code ceiling 700 nodes including codec, ledger and integration; nominal combined increment <=924 shared units, leaving 115 observed shared and 231 node headroom. Actual combined peaks must be measured, including buyer arrival; if exceeded, reduce budget or declare infeasibility, never increase production caps silently.

## Component gate U21a

Use a strict micro-world with preallocated zero-valued entry cells and valid inputs supplied by a test fixture (not the observed U19 residuals). Native CIL append uses paid reads, comparisons, adds and writes. Valid input contract: 0<=count<=96, unique candidate in one enumeration pass, positive valid packed ID and evidence version. Write ID and version, then commit count last. If full, set sticky overflow and leave all entries and count unchanged. The count is the visibility boundary, not a crash-atomic transaction guarantee; no reader concurrency. Preserve overflow on successful append. Measure charged steps, code nodes, allocated cells and inventory conservation. Focused cases: empty, last free slot, full, previously sticky overflow. Assert untouched prefix/suffix and no new data allocations. Inputs at 3990..3991 are micro-fixture only; production integration must supply them from paid search and use reserved scratch. Preallocation is a fixture here, not a claimed free actor operation; charge all production allocation and guard resource failure in U21b.

## Subsequent gate (not implemented)

Connect to native paid search only after U21a succeeds. Start a ledger generation before complete enumeration; append actual surviving candidates, never inject external survivors. Count/overflow, enumeration completeness and evidence version jointly determine whether closure can be claimed; overflow or incomplete scan means unknown, never a false unique solution. On evidence growth revalidate stored IDs using paid decoder and actual queries, compact or update versions only after completed evaluation; preserve unknown on budget interruption. Repeated candidates across passes are not additional survivors. Explicitly test changed evidence, overflow, resource interruption and incomplete coverage against original controls. Do not interpret this bounded ledger as B3/B4 or open-ended evolution.

## U21a acceptance

Run [48826334557](https://github.com/iFrankStudio/cioc/actions/runs/48826334557), job 150128439529 SUCCESS, source 9d873b2. All five cases passed: (count,sticky)=(0,0),(95,0),(96,0),(95,1),(96,1). Successful append 21 paid steps, full rejection 9; 24 code nodes, 196 preallocated cells unchanged, exact prefix/suffix preservation and inventory conservation. Isolated fixture only; production allocation, interrupted writes, enumeration and evidence revalidation remain unverified.
