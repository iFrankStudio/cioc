#[test]
fn c38_r9_native_lazy_knowledge(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","transient","moving","global"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","unchecked","table_repair","lazy","lazy_off","memo","bank2","bank4"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if reg=="clean"&&mode=="lazy"{assert_eq!(r.probes,2);assert_eq!(r.rejected,0);}
                                    if reg=="clean"&&mode=="memo"{assert_eq!(r.probes,8);assert_eq!(r.rejected,0);}
                                    if reg=="fixed"&&mode=="lazy"{assert_eq!(r.probes,3);assert_eq!(r.rejected,1);}
                                    if reg=="fixed"&&mode=="lazy_off"{assert_eq!(r.probes,5);assert_eq!(r.rejected,3);}
                                }
                                if mode=="bank2"{assert!(r.data_peak<=18);}
                                if mode=="bank4"{assert!(r.data_peak<=22);}
                                if mode=="lazy"||mode=="lazy_off"||mode=="memo"{assert!(r.data_peak<=29);}
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
