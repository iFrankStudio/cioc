#[test]
fn c38_r16_native_compact_evidence(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","quad_grow","simplify","quad_local","holdout_trap","train_trap","shared_trap","alias"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [800,30000]{
                            for mode in ["direct","memo","table_repair","degree_adapt","robust_cool","cheap_cool","compact_fixed","compact_evidence","compact_off"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,48);
                                    if reg=="clean"&&mode.starts_with("compact"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if ["holdout_trap","train_trap"].contains(&reg)&&mode=="compact_fixed"{assert_eq!(r.quadratic,2);assert_eq!(r.false_rebuilds,0);}
                                    if reg=="shared_trap"&&mode=="compact_fixed"{assert_eq!(r.rebuilds,0);assert!(r.failed>0);}
                                    if reg=="alias"&&mode=="compact_fixed"{assert!(r.alias_bad>0);}
                                }
                                if mode=="compact_fixed"{assert_eq!(r.evidence_checks,0);}
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
