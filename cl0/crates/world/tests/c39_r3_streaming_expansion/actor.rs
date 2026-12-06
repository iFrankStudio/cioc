fn actor(mode:&str)->Vec<Op>{match mode{
"fixed"=>{
    let mut code=Vec::with_capacity(287);
    code.extend(include!("fixed_pc_0000_0286.rs"));
    code
},
"interpret"=>{
    let mut code=Vec::with_capacity(312);
    code.extend(include!("interpret_pc_0000_0311.rs"));
    code
},
"construct"=>{
    let mut code=Vec::with_capacity(365);
    code.extend(include!("construct_pc_0000_0364.rs"));
    code
},
_=>unreachable!()
}}
