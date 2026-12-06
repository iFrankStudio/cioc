#[test]
fn c38_r12_native_resource_sensitive(){
    assert_eq!(Op::decode_instruction([36,2,0,1,3]).unwrap(),Op::LessThan{dst:2,lhs:0,rhs:1,next:3});
    for (a,b) in [(i64::MIN,i64::MAX),(i64::MAX,i64::MIN),(0,0),(-1,0)]{
        let mut w=World::new(0,8);
        w.load(Process::new(1,vec![Op::Const{dst:0,value:a,next:1},Op::Const{dst:1,value:b,next:2},Op::LessThan{dst:2,lhs:0,rhs:1,next:3},Op::Halt],10)).unwrap();
        assert_eq!(w.run(3),3);assert_eq!(w.process(1).unwrap().registers[2],i64::from(a<b));assert_eq!(w.process(1).unwrap().credits,7);
    }
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","moving","global","global_local","anchor_trap","anchor_move"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","memo","table_repair","diagnose_each","layer_majority","layer_fast","layer_budget","boot_adapt","boot_force","boot_no_upgrade"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if mode=="boot_adapt"||mode=="boot_force"{assert!(r.upgraded);assert_eq!(r.upgrade_at,0);}
                                    if reg=="clean"&&["layer_fast","layer_budget","boot_adapt","boot_force"].contains(&mode){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                }
                                if mode=="boot_no_upgrade"{assert!(!r.upgraded);}
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
