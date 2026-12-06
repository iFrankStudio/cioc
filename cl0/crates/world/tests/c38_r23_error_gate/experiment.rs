#[test]
fn c38_r23_native_error_gate(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast","irregular","local"]{
            for width in [7,28]{for price in [6,100]{
                for schedule in ["spread","grouped","burst"]{let horizon=84;let reward=480;let initial=100000;
                    for mode in ["direct","memo","table_repair","cheap_cool","event","event_on","event_off"]{
                        let r=trial(mode,(a,b),reg,(price,reward,initial),(width,horizon),schedule);
                        assert_eq!(r.correct,horizon);assert_eq!(r.bad,0);
                        if reg!="local"{assert_eq!(r.query_service,258);assert_eq!(r.verify_service,266);}
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if mode.starts_with("event"){assert_eq!(r.blocks,r.rejected);assert_eq!(r.permits,r.diagnostics);}
                        if mode=="event_on"{assert_eq!(r.skips,0);}
                        if mode=="event_off"{assert_eq!(r.permits,0);assert_eq!(r.rebuilds,0);}
                        if reg=="affine"&&mode.starts_with("event"){assert_eq!(r.repair_debit,0);assert_eq!(r.diag_debit,0);assert_eq!(r.probes,2);}
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}
        }
    }
}
