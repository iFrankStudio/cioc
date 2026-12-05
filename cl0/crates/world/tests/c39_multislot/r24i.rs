// C39-R24i: willingness-to-pay sensitivity, no new seller policy.
// R24h native 47516348050 source 4a0c3ad: 27 tests pass. At transient
// demand policy7 matched refusal (-35 credits); persistent seller
// nets p5 +30795638,p6 +24486668,p7 +23807110. Early and alternating
// policy7 same service outcomes as p5, slightly more expensive.
// Thus fixed count threshold not a general improvement.
// R24i preserves p5/p6 native code, same 64-request streams as R24g.
// Hard-task customer reward is 1M/3M/5M, others remain 1M. The
// external scripted buyer terms define each treatment; no difficulty
// flag or price schedule is passed to seller. Native buyer still pays
// only after verification. Both seller policies use same offers and
// budget; premium stays below observed independent hard solving cost.
// This establishes economic sensitivity, not endogenous price setting,
// autonomous bargaining or prediction. Each world retains accounting of
// all customer payments, resource expenditure and unmet demand.
// No claimed generalization (known workloads), B3/B4 NOT_MET.
#[test]
fn c39_r24i_capability_reward_sensitivity(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let streams=[transient,persistent];
 assert_eq!(&streams[0][..40],&streams[1][..40]);
 // R24g already covers 1M in both streams. Do not rerun duplicate
 // treatment here; use 3M/5M and historical 1M reference.
 for hard_reward in [3_000_000,5_000_000]{
  r24_paid_demand_lives("R24I",&streams,&[5,6],hard_reward);
 }
}


