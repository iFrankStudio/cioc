#[test]
fn c38_r21_native_reuse_boundary(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast"]{
            for width in [2,7,28]{for horizon in [width as usize,56,112]{for price in [6,100]{
                for schedule in ["spread","grouped"]{let reward=480;let initial=100000;
                    for mode in ["direct","memo","table_repair","cheap_cool"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon,schedule);
                        assert_eq!(r.correct,horizon);assert_eq!(r.bad,0);
                        assert_eq!(r.query_service,258);
                        assert_eq!(r.verify_service,266);
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if reg=="affine"{
                            if mode=="memo"{assert_eq!(r.probes,width as u64);}
                            if ["table_repair","cheap_cool"].contains(&mode){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                        }
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}}
        }
    }
}
