// Frozen producer graphs; PC addresses are absolute within each mode.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience_arbitrary_stage_overlap"=>{
    let mut code=Vec::with_capacity(502);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0450_0501.rs"));
    code
},
"experience_arbitrary_stage_block"=>{
    let mut code=Vec::with_capacity(540);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_overlap_pc_0000_0449.rs"));
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_stage_block_pc_0450_0539_c0c33ab4.rs"));
    code
},
"experience_arbitrary_stage_block_adapt_sham"=>{
    let mut code=Vec::with_capacity(554);
    code.extend(include!("../c38_frozen_shared/adapt_pc_0000_0449_4d8428b9.rs"));
    code.extend(include!("adapt_sham_pc_0450_0553.rs"));
    code
},
"experience_arbitrary_stage_block_adapt"=>{
    let mut code=Vec::with_capacity(554);
    code.extend(include!("../c38_frozen_shared/adapt_pc_0000_0449_4d8428b9.rs"));
    code.extend(include!("adapt_pc_0450_0553.rs"));
    code
},
_=>unreachable!()
}}
