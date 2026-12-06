// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
    match mode{
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("../c38_frozen_shared/table_repair_pc_0000_0098_52af7960.rs"));
        code
    },
    "experience"=>{
        let mut code=Vec::with_capacity(281);
        code.extend(include!("../c38_frozen_shared/experience_pc_0000_0280_7fe54075.rs"));
        code
    },
    "experience_arbitrary_compact"=>{
        let mut code=Vec::with_capacity(464);
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
        code.extend(include!("experience_arbitrary_compact_pc_0450_0463.rs"));
        code
    },
    "experience_arbitrary_gate"=>{
        let mut code=Vec::with_capacity(464);
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
        code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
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
    _=>unreachable!()
    }
}
