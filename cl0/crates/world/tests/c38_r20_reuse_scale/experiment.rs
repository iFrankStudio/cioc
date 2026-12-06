#[test]
fn c38_r20_native_reuse_scale(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","quadratic","slow","fast"]{
            for width in [7,14,28]{for horizon in [48,144]{for price in [6,100]{
                for initial in [800,30000]{let reward=360;
                    for mode in ["direct","memo","table_repair","cheap_cool","lazy_refit"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon);
                        if initial==30000{assert_eq!(r.correct,horizon);}
                        if reg=="affine"&&initial==30000&&["table_repair","cheap_cool","lazy_refit"].contains(&mode){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                        assert_eq!(r.bad,0);
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                    }
                }
            }}}
        }
    }
}
