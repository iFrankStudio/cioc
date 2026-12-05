// Frozen graph: preserve instruction order and numeric PC addresses.
fn actor()->Vec<Op>{
    let mut code=Vec::with_capacity(1909);
    code.extend(include!("actor_pc_0000_0449.rs"));
    code.extend(include!("actor_pc_0450_0899.rs"));
    code.extend(include!("actor_pc_0900_1349.rs"));
    code.extend(include!("actor_pc_1350_1799.rs"));
    code.extend(include!("actor_pc_1800_1908.rs"));
    code
}
