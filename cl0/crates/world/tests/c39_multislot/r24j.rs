// C39-R24j: native offer-value exposure and price-aware retry admission.
// R24i native 47518980674 source d9587be: 28 tests pass. In transient
// demand, retry net +40.792M at 3M price and +50.792M at 5M vs refusal
// +48.389M; crossover ~4.519M at identical outcomes (5 hard sales).
// Persistent 3M/5M retry nets +88.796M/+146.796M vs +24.487M.
// No change in system computation at each price; transfers redistribute.
// R24j buyer pays 3 instructions to announce its reward before parking;
// verified transfer still conditional on correct solution. Seller reads
// current offer only; all arms pay identical announcement protocol.
// Policy8 accumulates announced offer values matching the failed
// training signature, resets on new failed signature, retains sum on
// repeat failure. Retry only if sum >= 4*last measured failed spend
// AND existing balance gate permits. Policy5/6/7 same-source controls.
// Announced offers are not binding commitments; past lost offers cannot
// be collected; threshold 4 is a diagnostic heuristic, not a learned
// demand forecast, not proof of ROI. Prices trusted in this cooperative
// environment; dishonest and volatile offers not tested. Initial
// budget, task stream, grammar, and storage capacity unchanged.
// Compare 1M/5M hard offers in same transient/persistent streams, all
// easy offers 1M. No host-written quote or future horizon supplied.
// B3/B4 NOT_MET; generic CI red.
#[test]
fn c39_r24j_native_announced_offer_gate(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let streams=[transient,persistent];
 for hard_reward in [1_000_000,5_000_000]{
  r24_paid_demand_lives("R24J",&streams,&[5,6,7,8],hard_reward);
 }
}

