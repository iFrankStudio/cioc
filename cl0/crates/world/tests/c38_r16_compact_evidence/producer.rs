// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64)->Vec<Op>{
    match mode{
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("../c38_r17_provisional/direct_pc_0000_0038.rs"));
        code
    },
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("../c38_r17_provisional/table_repair_pc_0000_0098.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("../c38_r17_provisional/memo_pc_0000_0086.rs"));
        code
    },
    "degree_adapt"=>{
        let mut code=Vec::with_capacity(266);
        code.extend(include!("degree_adapt_pc_0000_0265.rs"));
        code
    },
    "robust_cool"=>{
        let mut code=Vec::with_capacity(425);
        code.extend(include!("robust_cool_pc_0000_0424.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("../c38_r17_provisional/cheap_cool_pc_0000_0278.rs"));
        code
    },
    "compact_fixed"=>{
        let mut code=Vec::with_capacity(303);
        code.extend(include!("../c38_r17_provisional/compact_fixed_pc_0000_0302.rs"));
        code
    },
    "compact_evidence"=>{
        let mut code=Vec::with_capacity(323);
        code.extend(include!("../c38_r17_provisional/compact_evidence_pc_0000_0322.rs"));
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
