// C39-R24h: demand-conditioned learning investment.
// R24g native 47516049998 source 4f2d054: 26 tests pass. Transient
// retry/refusal seller nets +30792359/+48388923, persistent
// +30795863/+24487083. Same 40-request prefix; future tail unknown.
// R24h adds a paid counter keyed to the existing one-record exact
// 24-label failed signature. Start count at 1 on first failure,
// increment on matched cold requests (including rejected ones),
// preserve through failed retries, reset on replacement. Policy7
// delays retry until 9 observed requests and then uses identical
// balance/spend gate. Policy5 and6 are same-source controls.
// Threshold chosen after R24g (known 8-request prefix): diagnostic
// construction, NOT learned or blind. Add two matched-multiset
// 64-request sequences with hard demand interspersed early/late;
// preserve original transient/persistent controls. No future labels
// or demand totals given to actor, no new resource endowment.
// Counting realized demand is not forecasting remaining demand.
// Full-adjusted world saving imputes independent solve, not executed.
// B3/B4 NOT_MET, generic CI red.
#[test]
fn c39_r24h_demand_conditioned_investment(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let mut early=vec![0;12];early.extend([1;16]);early.extend([0;16]);early.extend([1;16]);early.extend([2,3,2,3]);
 let mut alternating=Vec::new();
 for _ in 0..28{alternating.extend([0,1]);}
 alternating.extend([1;4]);alternating.extend([2,3,2,3]);
 let streams=[transient,persistent,early,alternating];
 for demand in &streams{assert_eq!(demand.len(),64);}
 for demand in &streams[1..]{
  for (target,count) in [28,32,2,2].into_iter().enumerate(){
   assert_eq!(demand.iter().filter(|&&x|x==target).count(),count);
  }
 }
 r24e_failure_memory_lives("R24H",&streams,&[5,6,7]);
}


