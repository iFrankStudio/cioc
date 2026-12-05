// C39-R24g: opportunity cost of developing difficult capabilities.
// R24f native 47515518018 source 2189ed5: 25 tests passed.
// On grouped/spaced streams, failure-memory escalation acquired hard
// after 3 failures, sold 37/40 vs fixed cap 32/40. System adjusted
// savings 78832013/78832052 vs 36642817/36642856, but producer
// net +6934463/+6934502 vs +10534247/+10534286. On adverse
// stream memory sold 32/40 with +24534517 vs 0/40 and -5970770.
// R24g replaces the inefficient repeated-attempt baseline with a
// one-record indefinite refusal policy after first failed investment.
// Both policies use identical initial source and capacity (2508 nodes).
// Identical 40-request prefix (28 easy,8 hard,2 each other tasks);
// append 24 requests, either easy or hard. Prefix causal comparison
// reveals producer opportunity cost; tail tests whether expensive
// capability becomes profitable when demand persists. All prices
// fixed 1M, no future demand information. Policy6 is not optimal:
// negative record replacement can erase refusal; no frontier resumption.
// Full-adjusted system cost imputes independent completion of refusals.
// Constructed horizon based on known costs, not a held-out evaluation.
// No claim of autonomous ROI learning or B3/B4 attainment.
#[test]
fn c39_r24g_capability_investment_amortization(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let streams=[transient,persistent];
 assert_eq!(streams[0].len(),64);assert_eq!(streams[1].len(),64);
 assert_eq!(&streams[0][..40],&streams[1][..40]);
 r24e_failure_memory_lives("R24G",&streams,&[5,6]);
}


