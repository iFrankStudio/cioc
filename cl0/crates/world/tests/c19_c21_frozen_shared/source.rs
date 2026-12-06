fn decode(v:&Value)->Op {
    let tag=v["kind"].as_str().unwrap();
    let raw=if tag=="Halt" {json!("Halt")} else {
        let mut m=v.as_object().unwrap().clone();
        m.remove("kind");
        let mut out=serde_json::Map::new();
        out.insert(tag.to_string(),Value::Object(m));
        Value::Object(out)
    };
    serde_json::from_value(raw).expect("source node")
}
fn source(m:&Value,arm:&str)->Vec<Op> {
    let evaluator=arm=="truth_paid_live_self_executed_source_difference_gate"||arm.starts_with("same_source_");
    let cached=evaluator||arm=="different_source_c18b_historical_cached_gate";
    let probe=cached;
    let ticket=probe;
    let reentry=ticket;
    let c14=reentry;
    let old_c9=arm=="different_source_c9_fixed_abstain";
    assert!(c14||old_c9);
    let key=if old_c9{"frozen_source_g2_C9_checkpoint_abstain"}
        else{"frozen_source_g2_rollback"};
    let mut code=m[key].as_array().unwrap().iter().map(decode).collect::<Vec<_>>();
    assert_eq!(code.len(),180);
    if c14 {
        assert_eq!(code[6],Op::Branch{test:0,nonzero:29,zero:7});
        assert_eq!(code[99],Op::Const{dst:2,value:42,next:100});
        code[6]=Op::Branch{test:0,nonzero:180,zero:7};
        code[99]=Op::Const{dst:2,value:44,next:100};
        code.extend([
            json!({"kind":"Const","dst":2,"value":41,"next":181}),
            json!({"kind":"ReadLastWriter","dst":0,"address":2,"next":182}),
            json!({"kind":"Const","dst":2,"value":1,"next":183}),
            json!({"kind":"Sub","dst":0,"lhs":0,"rhs":2,"next":184}),
            json!({"kind":"Branch","test":0,"nonzero":29,"zero":185}),
            json!({"kind":"Const","dst":2,"value":41,"next":186}),
            json!({"kind":"Read","dst":0,"address":2,"next":187}),
            json!({"kind":"Const","dst":2,"value":44,"next":188}),
            json!({"kind":"Write","address":2,"value":0,"next":29})
        ].iter().map(decode));
    }
    if reentry {
        assert_eq!(code[95],Op::Branch{test:0,nonzero:99,zero:86});
        assert_eq!(code[102],Op::PatchConst{node:1,value:0,next:103});
        code[95]=Op::Branch{test:0,nonzero:189,zero:86};
        code[102]=Op::PatchConst{node:1,value:0,next:173};
        code.extend([
            json!({"kind":"Const","dst":2,"value":44,"next":190}),
            json!({"kind":"ReadLastWriter","dst":0,"address":2,"next":191}),
            json!({"kind":"Const","dst":2,"value":1,"next":192}),
            json!({"kind":"Sub","dst":0,"lhs":0,"rhs":2,"next":193}),
            json!({"kind":"Branch","test":0,"nonzero":103,"zero":99})
        ].iter().map(decode));
    }
    if ticket {
        assert_eq!(code[188],Op::Write{address:2,value:0,next:29});
        assert_eq!(code[95],Op::Branch{test:0,nonzero:189,zero:86});
        assert_eq!(code[102],Op::PatchConst{node:1,value:0,next:173});
        code[188]=Op::Write{address:2,value:0,next:194};
        code[95]=Op::Branch{test:0,nonzero:197,zero:86};
        code[102]=Op::PatchConst{node:1,value:0,next:200};
        code.extend([
            json!({"kind":"Const","dst":2,"value":45,"next":195}),
            json!({"kind":"Const","dst":0,"value":0,"next":196}),
            json!({"kind":"Write","address":2,"value":0,"next":29}),
            json!({"kind":"Const","dst":2,"value":45,"next":198}),
            json!({"kind":"Read","dst":0,"address":2,"next":199}),
            json!({"kind":"Branch","test":0,"nonzero":103,"zero":189}),
            json!({"kind":"Const","dst":2,"value":45,"next":201}),
            json!({"kind":"Const","dst":0,"value":1,"next":202}),
            json!({"kind":"Write","address":2,"value":0,"next":173}),
        ].iter().map(decode));
    }
    if probe {
        assert_eq!(code[202],Op::Write{address:2,value:0,next:173});
        assert_eq!(code[95],Op::Branch{test:0,nonzero:197,zero:86});
        code[202]=Op::Write{address:2,value:0,next:203};
        code[95]=Op::Branch{test:0,nonzero:213,zero:86};
        code.extend([
            json!({"kind":"Const","dst":1,"value":5,"next":204}),
            json!({"kind":"Const","dst":0,"value":206,"next":205}),
            json!({"kind":"PatchNext","node":1,"target":0,"next":173}),
            json!({"kind":"Const","dst":1,"value":5,"next":207}),
            json!({"kind":"Const","dst":2,"value":6,"next":208}),
            json!({"kind":"PatchNext","node":1,"target":2,"next":209}),
            json!({"kind":"Branch","test":0,"nonzero":6,"zero":210}),
            json!({"kind":"Const","dst":2,"value":46,"next":211}),
            json!({"kind":"Const","dst":1,"value":1,"next":212}),
            json!({"kind":"Write","address":2,"value":1,"next":6}),
            json!({"kind":"Const","dst":2,"value":46,"next":214}),
            json!({"kind":"Read","dst":0,"address":2,"next":215}),
            json!({"kind":"Branch","test":0,"nonzero":103,"zero":197})
        ].iter().map(decode));
    }
    if cached {
        assert_eq!(code.len(),216);
        assert_eq!(code[101],Op::Const{dst:1,value:173,next:102});
        assert_eq!(code[202],Op::Write{address:2,value:0,next:203});
        code[101]=Op::Const{dst:1,value:173,next:216};
        code[202]=Op::Write{address:2,value:0,next:226};
        code.extend([
            json!({"kind":"Const","dst":2,"value":47,"next":217}),
            json!({"kind":"Const","dst":3,"value":0,"next":218}),
            json!({"kind":"Write","address":2,"value":3,"next":219}),
            json!({"kind":"Const","dst":2,"value":41,"next":220}),
            json!({"kind":"Read","dst":3,"address":2,"next":221}),
            json!({"kind":"Sub","dst":3,"lhs":3,"rhs":0,"next":222}),
            json!({"kind":"Branch","test":3,"nonzero":102,"zero":223}),
            json!({"kind":"Const","dst":2,"value":47,"next":224}),
            json!({"kind":"Const","dst":3,"value":1,"next":225}),
            json!({"kind":"Write","address":2,"value":3,"next":102}),
            json!({"kind":"Const","dst":2,"value":47,"next":227}),
            json!({"kind":"Read","dst":3,"address":2,"next":228}),
            json!({"kind":"Branch","test":3,"nonzero":173,"zero":203})
        ].iter().map(decode));
    }
    if evaluator {
        assert_eq!(code.len(),229);
        assert_eq!(code[218],Op::Write{address:2,value:3,next:219});
        code[218]=Op::Write{address:2,value:3,next:229};
        code.extend([
            json!({"kind":"Const","dst":2,"value":48,"next":230}),
            json!({"kind":"Write","address":2,"value":0,"next":231}),
            json!({"kind":"Const","dst":1,"value":173,"next":232}),
            json!({"kind":"Const","dst":0,"value":234,"next":233}),
            json!({"kind":"PatchNext","node":1,"target":0,"next":173}),
            json!({"kind":"Const","dst":1,"value":173,"next":235}),
            json!({"kind":"Const","dst":0,"value":24,"next":236}),
            json!({"kind":"PatchNext","node":1,"target":0,"next":237}),
            json!({"kind":"Const","dst":3,"value":0,"next":238}),
            json!({"kind":"Add","dst":3,"lhs":2,"rhs":3,"next":239}),
            json!({"kind":"Const","dst":2,"value":48,"next":240}),
            json!({"kind":"Read","dst":0,"address":2,"next":221}),
        ].iter().map(decode));
    }
    assert_eq!(code.len(),if evaluator{241}else if cached{229}else{180});
    code
}
fn signature(code:&[Op])->[i64;7] {
    let ed=|i:usize|match &code[i] {
        Op::Write{next,..}=>*next as i64,
        x=>panic!("expected Write[{i}]: {x:?}")
    };
    let lit=|i:usize|match &code[i] {
        Op::Const{value,..}=>*value,
        x=>panic!("expected Const[{i}]: {x:?}")
    };
    [ed(12),ed(34),lit(46),ed(133),lit(173),
        match &code[5] {Op::Read{next,..}=>*next as i64,
            x=>panic!("expected source Read[5]: {x:?}")},
        match &code[173] {Op::Const{next,..}=>*next as i64,
            x=>panic!("expected source Const[173]: {x:?}")}]
}
