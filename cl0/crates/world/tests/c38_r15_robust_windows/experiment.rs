#[test]
fn c38_r15_native_robust_windows(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","quad_grow","simplify","quad_local","holdout_trap","train_trap","shared_trap","alias"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [800,30000]{
                            for mode in ["direct","memo","table_repair","degree_adapt","robust","robust_cool","robust_off","cheap_cool"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,48);
                                    if reg=="clean"&&["degree_adapt","robust","robust_cool","robust_off","cheap_cool"].contains(&mode){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if ["holdout_trap","train_trap"].contains(&reg)&&mode=="robust"{assert_eq!(r.quadratic,2);assert_eq!(r.false_rebuilds,0);assert!(r.alternate>=2);}
                                    if reg=="shared_trap"&&mode=="robust"{assert_eq!(r.rebuilds,0);assert!(r.failed>0);}
                                    if reg=="alias"&&mode=="robust"{assert!(r.alias_bad>0);}
                                }
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
