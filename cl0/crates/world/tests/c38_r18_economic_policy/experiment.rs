#[test]
fn c38_r18_native_economic_policy(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","quad_grow","simplify","quad_local","holdout_trap","train_trap","shared_trap","alias"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [800,30000]{
                            for mode in ["direct","memo","table_repair","cheap_cool","econ_adapt","econ_reverse","econ_on","econ_off"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,48);
                                    if mode.starts_with("econ"){assert_eq!(r.blocks,6);assert_eq!(r.measured,5);}
                                    if mode=="econ_adapt"||mode=="econ_reverse"{assert!(r.learn_blocks>0&&r.learn_blocks<6);}
                                    if reg=="clean"&&mode.starts_with("econ"){assert_eq!(r.probes,2);assert_eq!(r.diag_cost,0);}
                                }
                                if mode=="econ_off"{assert_eq!(r.learn_blocks,0);assert_eq!(r.diag_cost,0);assert_eq!(r.rebuilds,0);}
                                if mode=="econ_on"{assert_eq!(r.learn_blocks,r.blocks);}
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
