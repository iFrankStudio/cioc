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
    "direct"=>{
        let mut code=Vec::with_capacity(39);
        code.extend(include!("../c38_frozen_shared/direct_pc_0000_0038_4ca66a02.rs"));
        code
    },
    "event"|"event_on"|"event_off"=>{
        let mut v=Vec::with_capacity(353);
        v.extend(include!("event_pc_0000_0352.rs"));
        if mode=="event_on"{if let Op::Branch{nonzero,zero,..}=&mut v[329]{*zero = *nonzero;}}
        if mode=="event_off"{if let Op::Branch{nonzero,zero,..}=&mut v[329]{*nonzero = *zero;}}
        v
    },
    _=>unreachable!()
    }
}
