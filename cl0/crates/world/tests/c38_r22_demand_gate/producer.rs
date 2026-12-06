// Frozen producer graphs: preserve each mode's absolute PC addresses.
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
    match mode{
    "table_repair"=>{
        let mut code=Vec::with_capacity(99);
        code.extend(include!("../c38_frozen_shared/table_repair_pc_0000_0098_52af7960.rs"));
        code
    },
    "memo"=>{
        let mut code=Vec::with_capacity(87);
        code.extend(include!("../c38_frozen_shared/memo_pc_0000_0086_bdb901ef.rs"));
        code
    },
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("../c38_frozen_shared/cheap_cool_pc_0000_0278_b4294eae.rs"));
        code
    },
    "demand"|"demand_on"|"demand_off"=>{
        let threshold=(4*(price+262)+11*(width+4)+60)/(price+540)+1;
        let mut v=Vec::with_capacity(348);
        v.extend(include!("demand_pc_0000_0347.rs"));
        if mode=="demand_on"{if let Op::Branch{nonzero,zero,..}=&mut v[339]{*nonzero= *zero;}}
        if mode=="demand_off"{if let Op::Branch{nonzero,zero,..}=&mut v[339]{*zero= *nonzero;}}
        v
    },
    _=>unreachable!()
    }
}
