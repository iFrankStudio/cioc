#[test]
fn c38_r19_native_shadow_return(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","quad_grow","simplify","quad_local","holdout_trap","train_trap","shared_trap","alias"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [800,30000]{
                            for mode in ["direct","memo","table_repair","cheap_cool","shadow_adapt","shadow_force","shadow_credit_off"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,48);
                                    if reg=="clean"&&mode.starts_with("shadow"){assert_eq!(r.probes,2);assert_eq!(r.diag_cost,0);assert_eq!(r.shadow_checks,0);}
                                }
                                if mode.starts_with("shadow"){assert!(r.saved+r.extra<=r.shadow_checks);}
                                if mode=="shadow_force"{assert_eq!(r.skips,0);}
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
