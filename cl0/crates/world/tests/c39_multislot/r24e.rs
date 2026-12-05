#[test]
fn c39_r24e_failure_memory_retry_gate(){
 r24e_failure_memory_lives("R24E",&[
  vec![0,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],
  vec![1,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3],
 ],&[3,5]);
}

