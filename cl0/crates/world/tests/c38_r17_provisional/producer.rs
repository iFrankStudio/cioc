// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64)->Vec<Op>{
    match mode{
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("direct_pc_0000_0038.rs"));
        code
    },
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("table_repair_pc_0000_0098.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("memo_pc_0000_0086.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("cheap_cool_pc_0000_0278.rs"));
        code
    },
    "compact_fixed"=>{
        let mut code=Vec::with_capacity(303);
        code.extend(include!("compact_fixed_pc_0000_0302.rs"));
        code
    },
    "compact_evidence"=>{
        let mut code=Vec::with_capacity(323);
        code.extend(include!("compact_evidence_pc_0000_0322.rs"));
        code
    },
    "prov_one"=>{
        let mut code=Vec::with_capacity(361);
        code.extend(include!("prov_one_pc_0000_0360.rs"));
        code
    },
    "prov_two"=>{
        let mut code=Vec::with_capacity(361);
        code.extend(include!("prov_two_pc_0000_0360.rs"));
        code
    },
    "prov_off"=>{
        let mut code=Vec::with_capacity(361);
        code.extend(include!("prov_off_pc_0000_0360.rs"));
        code
    },
    _=>unreachable!()
    }
}
