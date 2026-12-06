// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
    match mode{
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("../c38_frozen_shared/table_repair_pc_0000_0098_52af7960.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("../c38_frozen_shared/memo_pc_0000_0086_bdb901ef.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("../c38_frozen_shared/cheap_cool_pc_0000_0278_b4294eae.rs"));
        code
    },
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("../c38_frozen_shared/direct_pc_0000_0038_4ca66a02.rs"));
        code
    },
    "experience_arbitrary"=>{
        let mut code=Vec::with_capacity(484);
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_pc_0000_0449_05f22b80.rs"));
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_off_pc_0450_0483_acbaaaaa.rs"));
        code
    },
    "experience_arbitrary_off"=>{
        let mut code=Vec::with_capacity(484);
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_off_pc_0000_0449_2851e5fa.rs"));
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_off_pc_0450_0483_acbaaaaa.rs"));
        code
    },
    "experience"=>{
        let mut code=Vec::with_capacity(281);
        code.extend(include!("../c38_frozen_shared/experience_pc_0000_0280_7fe54075.rs"));
        code
    },
    "experience_refresh"=>{
        let mut code=Vec::with_capacity(314);
        code.extend(include!("../c38_frozen_shared/experience_refresh_pc_0000_0313_2829a18b.rs"));
        code
    },
    "experience_off"=>{
        let mut code=Vec::with_capacity(281);
        code.extend(include!("../c38_frozen_shared/experience_off_pc_0000_0280_467f1e3e.rs"));
        code
    },
    _=>unreachable!()
    }
}
