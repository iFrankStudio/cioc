// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience_arbitrary_gate"=>{
    let mut code=Vec::with_capacity(464);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
    code
},
"experience_arbitrary_scope"=>{
    let mut code=Vec::with_capacity(481);
    code.extend(include!("experience_arbitrary_scope_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_scope_pc_0450_0480.rs"));
    code
},
"experience_arbitrary_scope_rollback_sham"=>{
    let mut code=Vec::with_capacity(498);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_scope_memory_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_scope_rollback_sham_pc_0450_0497.rs"));
    code
},
"experience_arbitrary_scope_rollback"=>{
    let mut code=Vec::with_capacity(498);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_scope_memory_pc_0000_0449.rs"));
    code.extend(include!("../c38_r25t_failure_memory/experience_arbitrary_scope_rollback_pc_0450_0497.rs"));
    code
},
_=>unreachable!()
}}
