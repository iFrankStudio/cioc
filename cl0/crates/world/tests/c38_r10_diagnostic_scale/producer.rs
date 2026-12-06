// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64)->Vec<Op>{
    match mode{
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("../c38_frozen_shared/direct_pc_0000_0038_4ca66a02.rs"));
        code
    },
    "unchecked"=>{
        let mut code=Vec::with_capacity(92);
        code.extend(include!("unchecked_pc_0000_0091.rs"));
        code
    },
    "validated"=>{
        let mut code=Vec::with_capacity(120);
        code.extend(include!("validated_pc_0000_0119.rs"));
        code
    },
    "relearn"=>{
        let mut code=Vec::with_capacity(118);
        code.extend(include!("relearn_pc_0000_0117.rs"));
        code
    },
    "table_drop"=>{
        let mut code=Vec::with_capacity(93);
        code.extend(include!("table_drop_pc_0000_0092.rs"));
        code
    },
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("../c38_frozen_shared/table_repair_pc_0000_0098_6fb7372a.rs"));
        code
    },
    "table_off"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("table_off_pc_0000_0098.rs"));
        code
    },
    "lazy"=>{
        let mut code=Vec::with_capacity(115);
        code.extend(include!("lazy_pc_0000_0114.rs"));
        code
    },
    "lazy_off"=>{
        let mut code=Vec::with_capacity(115);
        code.extend(include!("lazy_off_pc_0000_0114.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("../c38_frozen_shared/memo_pc_0000_0086_bdb901ef.rs"));
        code
    },
    "bank2"=>{
        let mut code=Vec::with_capacity(136);
        code.extend(include!("bank2_pc_0000_0135.rs"));
        code
    },
    "bank4"=>{
        let mut code=Vec::with_capacity(144);
        code.extend(include!("bank4_pc_0000_0143.rs"));
        code
    },
    "diagnose"=>{
        let mut code=Vec::with_capacity(184);
        code.extend(include!("diagnose_pc_0000_0183.rs"));
        code
    },
    "diagnose_off"=>{
        let mut code=Vec::with_capacity(184);
        code.extend(include!("diagnose_off_pc_0000_0183.rs"));
        code
    },
    "diagnose_each"=>{
        let mut code=Vec::with_capacity(163);
        code.extend(include!("../c38_frozen_shared/diagnose_each_pc_0000_0162_484980ca.rs"));
        code
    },
    _=>unreachable!()
    }
}
