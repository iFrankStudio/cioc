//! Paid bounded continuation helpers, used by R24N-B and intended for integration.
//! Addresses are fixed layout, not task identity. No new VM opcode.
use cl0_world::Op;

pub const VALID: i64 = 3100;
pub const SLOT: i64 = 3200;
pub const TRAIN: i64 = 2000;
pub const QUERIES: i64 = 2096;
pub const MAX_QUERIES: i64 = 16;
pub const QUERY_END: i64 = 304;
// 41 search cells, 96 training cells and up to 64 query cells.
pub const RANGES: [(i64,i64,i64);5] = [
    (99,6,SLOT), (300,29,SLOT+6), (399,6,SLOT+35),
    (TRAIN,96,SLOT+41), (QUERIES,64,SLOT+137),
];
pub const SLOT_CELLS: i64 = 201;

pub fn slot_for(key:i64)->i64 {
    for (src,n,dst) in RANGES {
        if (src..src+n).contains(&key) {return dst+key-src;}
    }
    panic!("not a checkpoint cell: {key}");
}
pub fn emit(code:&mut Vec<Op>,op:Op)->usize {
    let pc=code.len();code.push(op);pc
}
pub fn write_const(code:&mut Vec<Op>,cell:i64,value:i64,next:usize)->usize {
    let w=emit(code,Op::Write{address:3,value:0,next});
    let a=emit(code,Op::Const{dst:3,value:cell,next:w});
    emit(code,Op::Const{dst:0,value,next:a})
}
fn equal_const(code:&mut Vec<Op>,cell:i64,value:i64,yes:usize,no:usize)->usize {
    let b=emit(code,Op::Branch{test:2,nonzero:no,zero:yes});
    let s=emit(code,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let c=emit(code,Op::Const{dst:1,value,next:s});
    let r=emit(code,Op::Read{dst:0,address:3,next:c});
    emit(code,Op::Const{dst:3,value:cell,next:r})
}
fn bound(code:&mut Vec<Op>,cell:i64,yes:usize,no:usize)->usize {
    let mut next=no;
    for n in (0..=MAX_QUERIES).rev() {
        next=equal_const(code,cell,QUERIES+4*n,yes,next);
    }
    next
}
// Both pointers live in r0/r1. r2 is data, r3 is scratch.
// Every cell copy and every pointer advance is a paid native instruction.
fn copy_range(code:&mut Vec<Op>,src:i64,dst:i64,n:i64,next:usize)->usize {
    assert!(n>0);
    let head=emit(code,Op::Halt);
    let branch=emit(code,Op::Branch{test:3,nonzero:head,zero:next});
    let sub=emit(code,Op::Sub{dst:3,lhs:0,rhs:3,next:branch});
    let end=emit(code,Op::Const{dst:3,value:src+n,next:sub});
    let inc_dst=emit(code,Op::Add{dst:1,lhs:1,rhs:3,next:end});
    let inc_src=emit(code,Op::Add{dst:0,lhs:0,rhs:3,next:inc_dst});
    let one=emit(code,Op::Const{dst:3,value:1,next:inc_src});
    let write=emit(code,Op::Write{address:1,value:2,next:one});
    code[head]=Op::Read{dst:2,address:0,next:write};
    let d=emit(code,Op::Const{dst:1,value:dst,next:head});
    emit(code,Op::Const{dst:0,value:src,next:d})
}
fn compare_range(code:&mut Vec<Op>,src:i64,dst:i64,n:i64,yes:usize,no:usize)->usize {
    assert!(n>0);
    let head=emit(code,Op::Halt);
    let branch=emit(code,Op::Branch{test:3,nonzero:head,zero:yes});
    let sub=emit(code,Op::Sub{dst:3,lhs:0,rhs:3,next:branch});
    let end=emit(code,Op::Const{dst:3,value:src+n,next:sub});
    let inc_dst=emit(code,Op::Add{dst:1,lhs:1,rhs:3,next:end});
    let inc_src=emit(code,Op::Add{dst:0,lhs:0,rhs:3,next:inc_dst});
    let one=emit(code,Op::Const{dst:3,value:1,next:inc_src});
    let equal=emit(code,Op::Branch{test:2,nonzero:no,zero:one});
    let diff=emit(code,Op::Sub{dst:2,lhs:2,rhs:3,next:equal});
    let read_dst=emit(code,Op::Read{dst:3,address:1,next:diff});
    code[head]=Op::Read{dst:2,address:0,next:read_dst};
    let d=emit(code,Op::Const{dst:1,value:dst,next:head});
    emit(code,Op::Const{dst:0,value:src,next:d})
}
// Fixed-capacity slot; inactive query words are stored but never replayed.
// A malformed query pointer invalidates the slot before saving anything.
pub fn append_save(code:&mut Vec<Op>,next:usize)->usize {
    let mut save=write_const(code,VALID,1,next);
    for (src,n,dst) in RANGES.into_iter().rev() {
        save=copy_range(code,src,dst,n,save);
    }
    let checked=bound(code,QUERY_END,save,next);
    write_const(code,VALID,0,checked)
}
// Caller supplies appropriate fresh-budget, restart and refusal successors.
// Invalid training evidence can restart; failed query validation must refuse.
pub fn append_restore(code:&mut Vec<Op>,arm:u8,success:usize,restart:usize,training_bad:usize,feedback_bad:usize)->usize {
    assert!(arm<3);
    let bad_training=write_const(code,VALID,0,training_bad);
    let bad_feedback=write_const(code,VALID,0,feedback_bad);
    let mut restore=success;
    for (src,n,dst) in RANGES[..3].iter().copied().rev() {
        restore=copy_range(code,dst,src,n,restore);
    }
    let mut replay=restore;
    for q in (0..MAX_QUERIES).rev() {
        let b=QUERIES+4*q;
        let check=compare_range(code,b+3,slot_for(b+3),1,replay,bad_feedback);
        let request=write_const(code,64,b+3,check);
        let inputs=copy_range(code,slot_for(b),b,3,request);
        replay=equal_const(code,slot_for(QUERY_END),b,restore,inputs);
    }
    let training=compare_range(code,TRAIN,slot_for(TRAIN),96,replay,bad_training);
    let checked=bound(code,slot_for(QUERY_END),training,bad_training);
    let branch=emit(code,Op::Branch{test:0,nonzero:checked,zero:restart});
    let read=emit(code,if arm==0 {Op::Const{dst:0,value:0,next:branch}}
        else {Op::Read{dst:0,address:3,next:branch}});
    let addr=emit(code,Op::Const{dst:3,value:VALID,next:read});
    let write=emit(code,Op::Write{address:3,value:0,next:addr});
    let value=emit(code,if arm==2 {Op::Const{dst:0,value:0,next:write}}
        else {Op::Read{dst:0,address:3,next:write}});
    emit(code,Op::Const{dst:3,value:VALID,next:value})
}
