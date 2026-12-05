// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
    match mode{
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("table_repair_pc_0000_0098.rs"));
        code
    },
    "experience"=>{
        let mut code=Vec::with_capacity(281);
        code.extend(include!("experience_pc_0000_0280.rs"));
        code
    },
    "experience_arbitrary_compact"=>{
        let mut code=Vec::with_capacity(464);
        code.extend(include!("experience_arbitrary_compact_pc_0000_0449.rs"));
        code.extend(include!("experience_arbitrary_compact_pc_0450_0463.rs"));
        code
    },
    "experience_arbitrary_gate"=>{
        let mut code=Vec::with_capacity(464);
        code.extend(include!("experience_arbitrary_gate_pc_0000_0449.rs"));
        code.extend(include!("experience_arbitrary_gate_pc_0450_0463.rs"));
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
    _=>unreachable!()
    }
}
