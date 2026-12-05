// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience_arbitrary_gate"=>{
    let mut code=Vec::with_capacity(464);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
    code
},
"experience_arbitrary_scope_memory"=>{
    let mut code=Vec::with_capacity(507);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_scope_memory_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_scope_memory_pc_0450_0506.rs"));
    code
},
"experience_arbitrary_scope_memory_attribution_sham"=>{
    let mut code=Vec::with_capacity(530);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_scope_memory_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_scope_memory_attribution_sham_pc_0450_0529.rs"));
    code
},
"experience_arbitrary_scope_memory_attribution"=>{
    let mut code=Vec::with_capacity(530);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_scope_memory_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_scope_memory_attribution_pc_0450_0529.rs"));
    code
},
_=>unreachable!()
}}
