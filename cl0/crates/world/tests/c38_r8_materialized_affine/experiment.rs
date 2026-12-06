#[test]
fn c38_r8_native_materialized_affine(){
    for a in [-2,0,2]{
        let b=3-a;
        for e in [-1,2,4]{
            for price in [6,40,100]{
                for reward in [100,180]{
                    for initial in [240,800,30000]{
                        for mode in ["direct","unchecked","validated","table_drop","table_repair","table_off"]{
                            let r=trial(mode,a,b,e,price,reward,initial);
                            if initial==30000{
                                assert_eq!(r.correct,24);
                                if mode=="table_repair"{assert_eq!(r.probes,if e==4{3}else{2});assert_eq!(r.rejected,if e==4{1}else{0});}
                                if mode=="table_off"{assert_eq!(r.probes,if e==4{5}else{2});assert_eq!(r.rejected,if e==4{3}else{0});}
                                if e!=4&&mode.starts_with("table"){assert_eq!(r.probes,2);assert_eq!(r.rejected,0);}
                            }
                            println!("a={a} b={b} e={e} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                        }
                    }
                }
            }
        }
    }
}
