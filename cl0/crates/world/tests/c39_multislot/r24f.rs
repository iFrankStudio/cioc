// C39-R24f: same frozen R24e CIL on longer matched-multiset demand.
// R24e native 47514784902 source a7758b9: 24 tests pass. Policy3
// 12/16, net -1345833/-1345794; policy5 12/16, +572954/+572993.
// Both skipped two failures with memory and paid one larger retry;
// no hard acquisition. Identical buyers and counterfactual fallback.
// R24f evaluates whether the same policy eventually learns the
// previously failed hard recipe when earned compute arrives between
// retries. No change to CIL or initial budget; 40 requests per life.
// Same multiset: 28 easy, 8 hard, 2 each remaining known recipes.
// Three orders: easy accumulation then hard; interleaved financing;
// adverse all-hard-first (no subsequent hard opportunity).
// Same-code policy3 vs 5; exact inventory and work, all failures
// retained. In addition to sales, log whether hard acquisition ever
// succeeds AFTER a prior hard failure; no assertion of improvement.
// Deliberately constructed diagnostic horizon from known task costs;
// not a random or held-out workload, no autonomous demand generation.
// Independent customer fallback remains counterfactual. B3/B4 NOT_MET.
#[test]
fn c39_r24f_failure_memory_long_horizon(){
 let tail=[2_usize,3,2,3];
 let mut grouped=vec![0;28];grouped.extend([1;8]);grouped.extend(tail);
 let mut spaced=vec![1];
 spaced.extend([0;8]);spaced.push(1);
 spaced.extend([0;9]);spaced.push(1);
 spaced.extend([0;11]);spaced.extend([1;5]);spaced.extend(tail);
 let mut adverse=vec![1;8];adverse.extend([0;28]);adverse.extend(tail);
 let streams=[grouped,spaced,adverse];
 for demand in &streams{
  assert_eq!(demand.len(),40);
  for (target,count) in [28,8,2,2].into_iter().enumerate(){
   assert_eq!(demand.iter().filter(|&&x|x==target).count(),count);
  }
 }
 r24e_failure_memory_lives("R24F",&streams,&[3,5]);
}


