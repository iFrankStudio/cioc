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
    "diagnose_each"=>{
        let mut code=Vec::with_capacity(163);
        code.extend(include!("../c38_frozen_shared/diagnose_each_pc_0000_0162_484980ca.rs"));
        code
    },
    "layer_fixed"=>{
        let mut code=Vec::with_capacity(199);
        code.extend(include!("layer_fixed_pc_0000_0198.rs"));
        code
    },
    "layer_majority"=>{
        let mut code=Vec::with_capacity(199);
        code.extend(include!("../c38_frozen_shared/layer_majority_pc_0000_0198_9636cd65.rs"));
        code
    },
    "layer_rotate"=>{
        let mut code=Vec::with_capacity(210);
        code.extend(include!("layer_rotate_pc_0000_0209.rs"));
        code
    },
    "layer_off"=>{
        let mut code=Vec::with_capacity(199);
        code.extend(include!("layer_off_pc_0000_0198.rs"));
        code
    },
    "layer_clear"=>{
        let mut code=Vec::with_capacity(206);
        code.extend(include!("layer_clear_pc_0000_0205.rs"));
        code
    },
    _=>unreachable!()
    }
}
