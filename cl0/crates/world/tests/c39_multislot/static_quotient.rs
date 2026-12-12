//! Offline exact control-graph quotient for non-reflective native code.
//! Never apply to a graph with executable-address data or native code edits.
use cl0_world::Op;
use std::collections::BTreeMap;
fn remap(op:&Op,classes:&[usize])->Op{
    let n=|i:usize|classes[i];
    match *op{
        Op::Halt=>Op::Halt,
        Op::Const{dst,value,next}=>Op::Const{dst,value,next:n(next)},
        Op::Read{dst,address,next}=>Op::Read{dst,address,next:n(next)},
        Op::Write{address,value,next}=>Op::Write{address,value,next:n(next)},
        Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:n(next)},
        Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:n(next)},
        Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:n(next)},
        Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:n(nonzero),zero:n(zero)},
        _=>panic!("unsupported reflective or nonprimitive opcode in cognitive prefix"),
    }
}
fn key(op:&Op)->(u8,usize,usize,usize,i64,usize,usize){
    match *op{
        Op::Halt=>(0,0,0,0,0,0,0),
        Op::Const{dst,value,next}=>(1,dst,0,0,value,next,0),
        Op::Read{dst,address,next}=>(2,dst,address,0,0,next,0),
        Op::Write{address,value,next}=>(3,address,value,0,0,next,0),
        Op::Add{dst,lhs,rhs,next}=>(4,dst,lhs,rhs,0,next,0),
        Op::Sub{dst,lhs,rhs,next}=>(5,dst,lhs,rhs,0,next,0),
        Op::LessThan{dst,lhs,rhs,next}=>(6,dst,lhs,rhs,0,next,0),
        Op::Branch{test,nonzero,zero}=>(7,test,0,0,0,nonzero,zero),
        _=>panic!("unsupported opcode"),
    }
}
pub(super) fn quotient(code:Vec<Op>,entry:usize)->(Vec<Op>,usize){
    assert!(!code.is_empty()&&entry<code.len());
    let mut classes=vec![0;code.len()];
    let mut rounds=0;
    loop{
        let mut map=BTreeMap::new();
        let next=code.iter().map(|op|{
            // Preserve the previous partition explicitly. Refinement never
            // joins classes split by an earlier iteration.
            key(&remap(op,&classes))
        }).enumerate().map(|(i,k)|{
            let next_id=map.len();
            *map.entry((classes[i],k)).or_insert(next_id)
        }).collect::<Vec<_>>();
        rounds+=1;
        if classes==next{break;}
        classes=next;
        assert!(rounds<=code.len()+1);
    }
    let len=1+classes.iter().copied().max().unwrap();
    let mut compact=vec![None;len];
    for (i,op) in code.iter().enumerate(){
        let mapped=remap(op,&classes);
        let slot=&mut compact[classes[i]];
        if let Some(existing)=slot.as_ref(){assert_eq!(existing,&mapped);}
        else{*slot=Some(mapped);}
    }
    let compact=compact.into_iter().map(Option::unwrap).collect::<Vec<_>>();
    // Entire original graph, not just a successful observed trace.
    for (i,op) in code.iter().enumerate(){assert_eq!(compact[classes[i]],remap(op,&classes));}
    println!("U27B QUOTIENT original={} compact={} rounds={rounds}",code.len(),compact.len());
    (compact,classes[entry])
}
