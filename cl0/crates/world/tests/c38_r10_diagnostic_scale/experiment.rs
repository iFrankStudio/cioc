#[test]
fn c38_r10_native_diagnostic_scale(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","transient","moving","global","global_local","anchor_trap"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","unchecked","memo","table_repair","diagnose","diagnose_off","diagnose_each"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if reg=="clean"&&mode.starts_with("diagnose"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if reg=="global"&&mode=="diagnose"{assert!(r.rebuilds>0);assert_eq!(r.false_rebuilds,0);}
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
