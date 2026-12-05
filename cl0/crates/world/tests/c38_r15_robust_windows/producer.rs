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
        code.extend(include!("../c38_r16_compact_evidence/degree_adapt_pc_0000_0265.rs"));
        code
    },
    "robust"=>{
        let mut code=Vec::with_capacity(414);
        code.extend(include!("robust_pc_0000_0413.rs"));
        code
    },
    "robust_cool"=>{
        let mut code=Vec::with_capacity(425);
        code.extend(include!("../c38_r16_compact_evidence/robust_cool_pc_0000_0424.rs"));
        code
    },
    "robust_off"=>{
        let mut code=Vec::with_capacity(425);
        code.extend(include!("robust_off_pc_0000_0424.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("../c38_r17_provisional/cheap_cool_pc_0000_0278.rs"));
        code
    },
    _=>unreachable!()
    }
}
