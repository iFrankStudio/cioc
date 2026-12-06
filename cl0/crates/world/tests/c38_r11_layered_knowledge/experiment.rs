#[test]
fn c38_r11_native_layered_knowledge(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","transient","moving","global","global_local","anchor_trap","anchor_move"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","memo","table_repair","diagnose_each","layer_fixed","layer_majority","layer_rotate","layer_off","layer_clear"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if reg=="clean"&&mode.starts_with("layer"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if reg=="global"&&mode=="layer_majority"{assert_eq!(r.rebuilds,2);assert_eq!(r.false_rebuilds,0);}
                                    if reg=="anchor_trap"&&mode=="layer_majority"{assert_eq!(r.rebuilds,2);assert_eq!(r.false_rebuilds,0);}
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
