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
    "cheap_cool"=>{
        let mut code=Vec::with_capacity(279);
        code.extend(include!("../c38_frozen_shared/cheap_cool_pc_0000_0278_8ebab168.rs"));
        code
    },
    "shadow_adapt"|"shadow_force"|"shadow_credit_off"=>{
      let mut v=Vec::with_capacity(377);
      v.extend(include!("shadow_adapt_pc_0000_0376.rs"));
      if mode=="shadow_force"{if let Op::Branch{nonzero,zero,..}=&mut v[290]{*nonzero= *zero;}}
      if mode=="shadow_credit_off"{v[358]=Op::Write{address:0,value:1,next:359};}
      v
    },
    _=>unreachable!()
    }
}
