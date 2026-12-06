fn producer(price:i64,width:i64)->Vec<Op>{
    let mut code=Vec::with_capacity(471);
    code.extend(include!("../c38_frozen_shared/experience_arbitrary_gate_pc_0000_0449.rs"));
    code.extend(include!("producer_pc_0450_0470.rs"));
    code
}
