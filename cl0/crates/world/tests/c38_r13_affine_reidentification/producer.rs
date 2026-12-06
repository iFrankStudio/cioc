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
    "layer_budget"=>{
        let mut code=Vec::with_capacity(233);
        code.extend(include!("../c38_frozen_shared/layer_budget_pc_0000_0232_e2175766.rs"));
        code
    },
    "refit_trigger"=>{
        let mut code=Vec::with_capacity(282);
        code.extend(include!("refit_trigger_pc_0000_0281.rs"));
        code
    },
    "refit_each"=>{
        let mut code=Vec::with_capacity(272);
        code.extend(include!("refit_each_pc_0000_0271.rs"));
        code
    },
    "refit_off"=>{
        let mut code=Vec::with_capacity(282);
        code.extend(include!("refit_off_pc_0000_0281.rs"));
        code
    },
    "refit_cheap"=>{
        let mut code=Vec::with_capacity(182);
        code.extend(include!("../c38_frozen_shared/refit_cheap_pc_0000_0181_fb9146d6.rs"));
        code
    },
    _=>unreachable!()
    }
}
