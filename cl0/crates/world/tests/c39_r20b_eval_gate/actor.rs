fn actor()->Vec<Op>{
    let mut code=Vec::with_capacity(878);
    code.extend(include!("../c39_r21jk_shared/actor_pc_0000_0449.rs"));
    code.extend(include!("actor_pc_0450_0877.rs"));
    code
}
