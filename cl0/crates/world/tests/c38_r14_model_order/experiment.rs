#[test]
fn c38_r14_native_model_order(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","affine_shift","quad_static","quad_grow","simplify","mixed","quad_local","holdout_trap","train_trap"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [800,30000]{
                            for mode in ["direct","memo","table_repair","refit_cheap","degree_adapt","degree_each","degree_off","degree_affine","degree_fixed"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,48);
                                    if reg=="clean"&&mode.starts_with("degree"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if mode=="degree_adapt"&&reg=="quad_static"{assert_eq!(r.quadratic,1);assert_eq!(r.false_rebuilds,0);}
                                    if mode=="degree_adapt"&&reg=="simplify"{assert_eq!(r.quadratic,1);assert!(r.down>=1);assert_eq!(r.false_rebuilds,0);}
                                    if mode=="degree_affine"{assert_eq!(r.quadratic,0);}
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
