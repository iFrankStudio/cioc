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
    "refit_cheap"=>{
        let mut code=Vec::with_capacity(182);
        code.extend(include!("../c38_frozen_shared/refit_cheap_pc_0000_0181_fb9146d6.rs"));
        code
    },
    "degree_adapt"=>{
        let mut code=Vec::with_capacity(266);
        code.extend(include!("../c38_frozen_shared/degree_adapt_pc_0000_0265_b78a91a7.rs"));
        code
    },
    "degree_each"=>{
        let mut code=Vec::with_capacity(256);
        code.extend(include!("degree_each_pc_0000_0255.rs"));
        code
    },
    "degree_off"=>{
        let mut code=Vec::with_capacity(266);
        code.extend(include!("degree_off_pc_0000_0265.rs"));
        code
    },
    "degree_affine"=>{
        let mut code=Vec::with_capacity(266);
        code.extend(include!("degree_affine_pc_0000_0265.rs"));
        code
    },
    "degree_fixed"=>{
        let mut code=Vec::with_capacity(266);
        code.extend(include!("degree_fixed_pc_0000_0265.rs"));
        code
    },
    _=>unreachable!()
    }
}
