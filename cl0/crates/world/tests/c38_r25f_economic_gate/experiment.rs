#[test]
fn c38_r25f_native_economic_gate(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast","irregular","local","alias"]{
            for width in [7,28]{for price in [6,100]{
                for schedule in ["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst"]{let horizon=84;let reward=480;let initial=100000;
                    for mode in ["experience","experience_arbitrary","experience_arbitrary_compact","experience_arbitrary_gate"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon,schedule);
                        assert_eq!(r.correct,horizon);
                        if reg!="local"&&reg!="alias"{assert_eq!(r.query_service,258);assert_eq!(r.verify_service,266);}
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if mode.starts_with("experience"){assert!(r.rebuilds+r.failed<=r.diagnostics);assert_eq!(r.probes,2+r.rejected+r.diagnostics*(if mode=="experience_refresh"{3}else{1}));}
                        if mode=="experience_refresh"{assert_eq!(r.reused,0);}
                        if mode!="experience_refresh"&&mode.starts_with("experience"){assert_eq!(r.reused,2*r.diagnostics);}
                        if mode.starts_with("experience_arbitrary"){assert_eq!(r.arithmetic,r.arithmetic_reject+r.diagnostics);}
                        if reg=="affine"&&mode.starts_with("experience"){assert_eq!(r.probes,2);assert_eq!(r.diagnostics,0);}
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}
        }
    }
}
