#[test]
fn c38_r22_native_demand_gate(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast","local"]{
            for width in [7,28]{for price in [6,100]{
                for schedule in ["spread","grouped","burst","mixed"]{let horizon=112;let reward=480;let initial=100000;
                    for mode in ["memo","table_repair","cheap_cool","demand","demand_on","demand_off"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon,schedule);
                        assert_eq!(r.correct,horizon);assert_eq!(r.bad,0);
                        if reg!="local"{assert_eq!(r.query_service,258);assert_eq!(r.verify_service,266);}
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if mode.starts_with("demand"){assert_eq!(r.blocks,13);assert_eq!(r.permits,r.diagnostics);}
                        if mode=="demand_on"{assert_eq!(r.skips,0);}
                        if mode=="demand_off"{assert_eq!(r.permits,0);assert_eq!(r.rebuilds,0);}
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}
        }
    }
}
