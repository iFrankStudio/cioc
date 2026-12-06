// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience"=>{
    let mut code=Vec::with_capacity(281);
    code.extend(include!("../c38_frozen_shared/experience_pc_0000_0280_7fe54075.rs"));
    code
},
"experience_arbitrary_gate"=>{
    let mut code=Vec::with_capacity(464);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
    code
},
"experience_arbitrary_budget_sham"=>{
    let mut code=Vec::with_capacity(477);
    code.extend(include!("experience_arbitrary_budget_sham_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_budget_sham_pc_0450_0476.rs"));
    code
},
"experience_arbitrary_budget"=>{
    let mut code=Vec::with_capacity(477);
    code.extend(include!("experience_arbitrary_budget_sham_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_budget_pc_0450_0476.rs"));
    code
},
_=>unreachable!()
}}
