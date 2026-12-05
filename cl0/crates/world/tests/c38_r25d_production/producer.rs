// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
    match mode{
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("table_repair_pc_0000_0098.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("memo_pc_0000_0086.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("cheap_cool_pc_0000_0278.rs"));
        code
    },
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("direct_pc_0000_0038.rs"));
        code
    },
    "experience_arbitrary"=>{
        let mut code=Vec::with_capacity(484);
        code.extend(include!("experience_arbitrary_pc_0000_0449.rs"));
        code.extend(include!("experience_arbitrary_pc_0450_0483.rs"));
        code
    },
    "experience_arbitrary_off"=>{
        let mut code=Vec::with_capacity(484);
        code.extend(include!("experience_arbitrary_off_pc_0000_0449.rs"));
        code.extend(include!("experience_arbitrary_off_pc_0450_0483.rs"));
        code
    },
    "experience"=>{
        let mut code=Vec::with_capacity(281);
        code.extend(include!("experience_pc_0000_0280.rs"));
        code
    },
    "experience_refresh"=>{
        let mut code=Vec::with_capacity(314);
        code.extend(include!("experience_refresh_pc_0000_0313.rs"));
        code
    },
    "experience_off"=>{
        let mut code=Vec::with_capacity(281);
        code.extend(include!("experience_off_pc_0000_0280.rs"));
        code
    },
    _=>unreachable!()
    }
}
