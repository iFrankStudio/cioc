// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64)->Vec<Op>{
    match mode{
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("../c38_frozen_shared/direct_pc_0000_0038_4ca66a02.rs"));
        code
    },
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("../c38_frozen_shared/table_repair_pc_0000_0098_6fb7372a.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("../c38_frozen_shared/memo_pc_0000_0086_bdb901ef.rs"));
        code
    },
    "degree_adapt"=>{
        let mut code=Vec::with_capacity(266);
        code.extend(include!("../c38_frozen_shared/degree_adapt_pc_0000_0265_b78a91a7.rs"));
        code
    },
    "robust_cool"=>{
        let mut code=Vec::with_capacity(425);
        code.extend(include!("../c38_frozen_shared/robust_cool_pc_0000_0424_8c60a2d5.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("../c38_frozen_shared/cheap_cool_pc_0000_0278_8ebab168.rs"));
        code
    },
    "compact_fixed"=>{
        let mut code=Vec::with_capacity(303);
        code.extend(include!("../c38_frozen_shared/compact_fixed_pc_0000_0302_04fb23dc.rs"));
        code
    },
    "compact_evidence"=>{
        let mut code=Vec::with_capacity(323);
        code.extend(include!("../c38_frozen_shared/compact_evidence_pc_0000_0322_2a5f795b.rs"));
        code
    },
    "compact_off"=>{
        let mut code=Vec::with_capacity(323);
        code.extend(include!("compact_off_pc_0000_0322.rs"));
        code
    },
    _=>unreachable!()
    }
}
