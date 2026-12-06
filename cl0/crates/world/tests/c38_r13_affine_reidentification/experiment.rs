#[test]
fn c38_r13_native_affine_reidentification(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","offset","slope","mixed","slope_local","slope_anchor","slope_moving"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","memo","table_repair","layer_budget","refit_trigger","refit_each","refit_off","refit_cheap"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if reg=="clean"&&mode.starts_with("refit"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if ["slope","mixed","slope_anchor"].contains(&reg)&&mode=="refit_each"{assert_eq!(r.rebuilds,2);assert_eq!(r.false_rebuilds,0);}
                                    if reg=="slope_moving"&&mode=="refit_each"{assert!(r.rebuilds>=2);assert_eq!(r.false_rebuilds,0);}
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
