// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience_arbitrary_gate"=>{
    let mut code=Vec::with_capacity(464);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0450_0463.rs"));
    code
},
"experience_arbitrary_stage_overlap"=>{
    let mut code=Vec::with_capacity(502);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0450_0501.rs"));
    code
},
"experience_arbitrary_stage_block_sham"=>{
    let mut code=Vec::with_capacity(540);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0000_0449.rs"));
    code.extend(include!("experience_arbitrary_stage_block_sham_pc_0450_0539.rs"));
    code
},
"experience_arbitrary_stage_block"=>{
    let mut code=Vec::with_capacity(540);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_block_pc_0450_0539_c0c33ab4.rs"));
    code
},
_=>unreachable!()
}}
