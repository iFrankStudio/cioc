//! U20b component: paid, lossless base-8 recipe encoding and decoding.
//! Inputs are externally supplied test fixtures, not survivor lists.
//! The supported domain is lengths 0..=5 and digits 0..=5.
//! No integration, no inconsistency certificate, no actor learning claim.
use cl0_world::{EventKind, Intervention, Op, Process, World};

fn emit(c: &mut Vec<Op>, op: Op) -> usize {
    let pc = c.len();
    c.push(op);
    pc
}

// Decode one base-8 digit with ordinary subtraction and comparison.
// r0: remainder; r1: digit; r2: power; r3: scratch.
fn digit(c: &mut Vec<Op>, power: i64, dst: i64, next: usize) -> usize {
    let write = emit(c, Op::Write { address: 3, value: 1, next });
    let address = emit(c, Op::Const { dst: 3, value: dst, next: write });
    let head = emit(c, Op::Halt);
    let inc = emit(c, Op::Add { dst: 1, lhs: 1, rhs: 3, next: head });
    let one = emit(c, Op::Const { dst: 3, value: 1, next: inc });
    let subtract = emit(c, Op::Sub { dst: 0, lhs: 0, rhs: 2, next: one });
    let branch = emit(c, Op::Branch { test: 3, nonzero: address, zero: subtract });
    c[head] = Op::LessThan { dst: 3, lhs: 0, rhs: 2, next: branch };
    let pow = emit(c, Op::Const { dst: 2, value: power, next: head });
    emit(c, Op::Const { dst: 1, value: 0, next: pow })
}

fn decode_length(c: &mut Vec<Op>, n: usize, halt: usize) -> usize {
    let mut next = halt;
    for i in (0..n).rev() {
        next = digit(c, 8_i64.pow((n - 1 - i) as u32), 4011 + i as i64, next);
    }
    let subtract = emit(c, Op::Sub { dst: 0, lhs: 0, rhs: 2, next });
    let power = emit(c, Op::Const { dst: 2, value: 8_i64.pow(n as u32), next: subtract });
    let write = emit(c, Op::Write { address: 3, value: 1, next: power });
    let address = emit(c, Op::Const { dst: 3, value: 4010, next: write });
    emit(c, Op::Const { dst: 1, value: n as i64, next: address })
}

fn codec() -> (Vec<Op>, usize) {
    let mut c = vec![Op::Halt];
    let mut decode = decode_length(&mut c, 0, 0);
    for n in 1..=5 {
        let yes = decode_length(&mut c, n, 0);
        let branch = emit(&mut c, Op::Branch { test: 1, nonzero: decode, zero: yes });
        let cmp = emit(&mut c, Op::LessThan { dst: 1, lhs: 0, rhs: 2, next: branch });
        decode = emit(&mut c, Op::Const { dst: 2, value: 8_i64.pow(n as u32), next: cmp });
    }
    let read = emit(&mut c, Op::Read { dst: 0, address: 3, next: decode });
    let read_addr = emit(&mut c, Op::Const { dst: 3, value: 4000, next: read });
    let write = emit(&mut c, Op::Write { address: 3, value: 0, next: read_addr });
    let mut next = emit(&mut c, Op::Const { dst: 3, value: 4000, next: write });
    for i in (0..5).rev() {
        let add = emit(&mut c, Op::Add { dst: 0, lhs: 0, rhs: 1, next });
        let rd = emit(&mut c, Op::Read { dst: 1, address: 3, next: add });
        let addr = emit(&mut c, Op::Const { dst: 3, value: 400 + i, next: rd });
        let mut scale = addr;
        for _ in 0..3 {
            scale = emit(&mut c, Op::Add { dst: 0, lhs: 0, rhs: 0, next: scale });
        }
        let branch = emit(&mut c, Op::Branch { test: 2, nonzero: scale, zero: next });
        let cmp = emit(&mut c, Op::LessThan { dst: 2, lhs: 2, rhs: 1, next: branch });
        let idx = emit(&mut c, Op::Const { dst: 2, value: i, next: cmp });
        let length = emit(&mut c, Op::Read { dst: 1, address: 3, next: idx });
        next = emit(&mut c, Op::Const { dst: 3, value: 310, next: length });
    }
    let entry = emit(&mut c, Op::Const { dst: 0, value: 1, next });
    (c, entry)
}

#[test]
fn u20b_paid_recipe_codec() {
    let (code, entry) = codec();
    assert!(code.len() <= 512);
    let mut seen = std::collections::BTreeSet::new();
    let mut total = 0_u64;
    let mut peak_steps = 0_u64;
    let mut peak_cells = 0;
    for n in 0..=5_u32 {
        for mut index in 0..6_usize.pow(n) {
            let mut p = vec![0_i64; n as usize];
            for d in p.iter_mut().rev() {
                *d = (index % 6) as i64;
                index /= 6;
            }
            let mut w = World::with_strict_capacity(32, 512, 544);
            let mut process = Process::new(1, code.clone(), 512);
            process.pc = entry;
            w.load(process).unwrap();
            w.intervene(Intervention::SetCell { key: 310, value: n as i64 }).unwrap();
            for (i, &d) in p.iter().enumerate() {
                w.intervene(Intervention::SetCell { key: 400 + i as i64, value: d }).unwrap();
            }
            let mut steps = 0_u64;
            loop {
                assert!(steps < 512 && w.step());
                steps += 1;
                assert_eq!(w.total_compute_inventory(), Some(512 - steps));
                let ev = w.events().last().unwrap();
                assert!(!matches!(&ev.kind, EventKind::Trapped(_)));
                if matches!(&ev.kind, EventKind::Halted) { break; }
            }
            let expected = p.iter().fold(1_i64, |a, &d| a * 8 + d);
            assert!(seen.insert(expected), "encoding collision");
            assert_eq!(w.cell(4000), Some(expected));
            assert_eq!(w.cell(4010), Some(n as i64));
            for (i, &d) in p.iter().enumerate() {
                assert_eq!(w.cell(4011 + i as i64), Some(d));
            }
            assert!(w.cell(4011 + n as i64).is_none());
            total += steps;
            peak_steps = peak_steps.max(steps);
            peak_cells = peak_cells.max(w.used_cells());
        }
    }
    assert_eq!(seen.len(), 9331);
    println!("U20B CODEC recipes={} nodes={} paid_steps={total} peak_steps={peak_steps} peak_cells={peak_cells}", seen.len(), code.len());
}
