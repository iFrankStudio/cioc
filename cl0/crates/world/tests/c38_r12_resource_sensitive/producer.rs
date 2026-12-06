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
    "layer_majority"=>{
        let mut code=Vec::with_capacity(199);
        code.extend(include!("../c38_frozen_shared/layer_majority_pc_0000_0198_9636cd65.rs"));
        code
    },
    "layer_fast"=>{
        let mut code=Vec::with_capacity(229);
        code.extend(include!("layer_fast_pc_0000_0228.rs"));
        code
    },
    "layer_budget"=>{
        let mut code=Vec::with_capacity(233);
        code.extend(include!("../c38_frozen_shared/layer_budget_pc_0000_0232_e2175766.rs"));
        code
    },
    "boot_adapt"|"boot_force"|"boot_no_upgrade"=>{
      let mut v=Vec::with_capacity(335);
      v.extend(include!("boot_adapt_pc_0000_0334.rs"));
      if mode=="boot_force"{if let Op::Branch{nonzero,zero,..}=&mut v[3]{*nonzero= *zero;}
      if let Op::Branch{nonzero,zero,..}=&mut v[7]{*nonzero= *zero;}}
      if mode=="boot_no_upgrade"{if let Op::Branch{nonzero,zero,..}=&mut v[3]{*zero= *nonzero;}
      if let Op::Branch{nonzero,zero,..}=&mut v[7]{*zero= *nonzero;}}
      v
    },
    _=>unreachable!()
    }
}
