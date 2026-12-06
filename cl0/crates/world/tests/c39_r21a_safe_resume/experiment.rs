#[test]
fn c39_r21a_native_safe_resume(){
 let recipes:Vec<Vec<i64>>=vec![vec![],vec![4],vec![0,5,3,3,4],vec![5,3,3,4],vec![0,0,0,0,0],vec![1,2,3,4,5],vec![6],vec![7],vec![4,1,5],vec![5,2,3,0],vec![5,5,1,3,1],vec![0,4,3,5,2]];
 let mut candidates=Vec::new();for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let p:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if p.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){candidates.push(p)}}}assert_eq!(candidates.len(),3739);
 let mut stats=[[0_u64;9];3];
 for(i,p)in recipes.iter().enumerate(){let a=trial(p,0,&candidates);let b=trial(p,1,&candidates);let c=trial(p,2,&candidates);
  assert_ne!(a.status,0);assert_ne!(b.status,0);assert_eq!((&a.status,&a.selected,&a.probes,a.emitted,a.errors),(&b.status,&b.selected,&b.probes,b.emitted,b.errors));assert_eq!(c.status,0);assert!(b.pauses>0&&b.draws>0);assert_eq!(c.pauses,1);assert_eq!(c.draws,0);assert!(b.probes.starts_with(&c.probes));assert!(c.emitted<=b.emitted);
  for(arm,z)in [a,b,c].into_iter().enumerate(){let s=&mut stats[arm];s[0]+=u64::from(z.errors==Some(0));s[1]+=u64::from(z.errors.is_some_and(|n|n>0));s[2]+=u64::from(z.status==-1);s[3]+=u64::from(z.status==0);s[4]+=z.steps;s[5]+=z.pauses;s[6]+=z.draws;s[7]+=z.injected;s[8]=s[8].max(z.peak as u64);println!("R21A i={i} arm={arm} {z:?}");}
 }
 println!("R21A AGG [correct,wrong,reject,paused,steps,pauses,draws,injected,peak] {stats:?}");
}
