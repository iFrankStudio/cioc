// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience_arbitrary_gate"=>{
    let mut code=Vec::with_capacity(464);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
    code
},
"experience_arbitrary_lazy"=>{
    let mut code=Vec::with_capacity(453);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_lazy_pc_0000_0449_23688266.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_lazy_pc_0450_0452_147bf88e.rs"));
    code
},
"experience_arbitrary_retain"=>{
    let mut code=Vec::with_capacity(453);
    code.extend(include!("experience_arbitrary_retain_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_lazy_pc_0450_0452_147bf88e.rs"));
    code
},
"experience_arbitrary_partial"=>{
    let mut code=Vec::with_capacity(464);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_partial_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
    code
},
_=>unreachable!()
}}
