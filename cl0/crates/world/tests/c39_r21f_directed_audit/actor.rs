fn actor()->Vec<Op>{
    let mut code=Vec::with_capacity(1618);
    code.extend(include!("../c39_r21jk_shared/actor_pc_0000_0449.rs"));
    code.extend(include!("actor_pc_0450_0899.rs"));
    code.extend(include!("../c39_r21jk_shared/actor_pc_0900_1349.rs"));
    code.extend(include!("actor_pc_1350_1617.rs"));
    code
}
