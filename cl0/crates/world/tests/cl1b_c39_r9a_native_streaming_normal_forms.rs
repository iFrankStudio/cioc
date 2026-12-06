//! C39-R9a: paid native streaming normal-form generator, isolated mechanism gate.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 4_000_000;
fn actor() -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: 0,
            next: 1,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 2,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 4,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 5,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 6,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 7,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 8,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 9,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 10,
        },
        Op::Branch {
            test: 0,
            nonzero: 66,
            zero: 11,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 12,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 13,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 14,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 15,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 16,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 17,
        },
        Op::Branch {
            test: 3,
            nonzero: 18,
            zero: 75,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 19,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 20,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 21,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 22,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 23,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 24,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 25,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 26,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 27,
        },
        Op::Const {
            dst: 0,
            value: -1,
            next: 28,
        },
        Op::Write {
            address: 1,
            value: 0,
            next: 29,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 30,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 31,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 32,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 33,
        },
        Op::Read {
            dst: 2,
            address: 1,
            next: 34,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 35,
        },
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 1,
            next: 36,
        },
        Op::Branch {
            test: 0,
            nonzero: 38,
            zero: 37,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 43,
        },
        Op::Const {
            dst: 1,
            value: 99,
            next: 39,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 40,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 41,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 42,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 43,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 0,
            next: 44,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 0,
            next: 45,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 0,
            next: 46,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 47,
        },
        Op::Const {
            dst: 1,
            value: 200,
            next: 48,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 49,
        },
        Op::Read {
            dst: 2,
            address: 0,
            next: 50,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 51,
        },
        Op::Sub {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 52,
        },
        Op::Branch {
            test: 3,
            nonzero: 53,
            zero: 72,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 54,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 55,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 56,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 57,
        },
        Op::Write {
            address: 1,
            value: 2,
            next: 58,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 59,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 60,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 61,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 62,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 63,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 64,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 65,
        },
        Op::Branch {
            test: 3,
            nonzero: 23,
            zero: 5,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 67,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 68,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 69,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 71,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 29,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 73,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 74,
        },
        Op::Branch {
            test: 0,
            nonzero: 66,
            zero: 11,
        },
        Op::Const {
            dst: 0,
            value: -1,
            next: 76,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 77,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 78,
        },
        Op::Halt,
    ]
}
fn table(canonical: bool) -> Vec<i64> {
    let mut out = Vec::new();
    for row in 0..7 {
        let allowed: &[i64] = if !canonical || row == 0 || row >= 5 {
            &[0, 1, 2, 3, 4, 5]
        } else {
            match row {
                1 => &[0, 2, 3, 4, 5],
                2 => &[1, 2, 3, 4, 5],
                3 => &[2, 4, 5],
                4 => &[3, 4, 5],
                _ => unreachable!(),
            }
        };
        for d in 0..8 {
            out.push(allowed.iter().copied().find(|x| *x >= d).unwrap_or(6));
        }
    }
    out
}
fn normal(p: &[i64]) -> bool {
    p.windows(2).all(|w| {
        let (a, b) = (w[0], w[1]);
        !((a == 0 && b == 1)
            || (a == 1 && b == 0)
            || (a == 2 && b < 4 && b != 2)
            || (a == 3 && b < 4 && b != 3))
    })
}
fn expected(canonical: bool) -> Vec<Vec<i64>> {
    let mut out = Vec::new();
    for n in 0..=5 {
        for k in 0..6_usize.pow(n) {
            let p: Vec<_> = (0..n)
                .map(|i| (k / 6_usize.pow(n - i - 1) % 6) as i64)
                .collect();
            if !canonical || normal(&p) {
                out.push(p)
            }
        }
    }
    out
}
fn trial(canonical: bool) -> (u64, usize, usize) {
    let code = actor();
    let mut w = World::with_strict_capacity(80, 512, 640);
    w.load(Process::new(1, code, CREDIT)).unwrap();
    for (i, x) in table(canonical).into_iter().enumerate() {
        w.intervene(Intervention::SetCell {
            key: 200 + i as i64,
            value: x,
        })
        .unwrap();
    }
    let want = expected(canonical);
    let (mut steps, mut count, mut peak) = (0_u64, 0_usize, w.occupied_units());
    loop {
        assert!(steps < CREDIT);
        assert!(w.step());
        steps += 1;
        assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
        assert_eq!(w.available_compute_pool(), 0);
        peak = peak.max(w.occupied_units());
        assert!(peak <= 640);
        let e = w.events().last().unwrap();
        assert!(!matches!(&e.kind, EventKind::Trapped(_)));
        if let EventKind::CellWritten { key: 60, value } = &e.kind {
            if *value == -1 {
                break;
            }
            assert_eq!(*value, 1);
            let n = w.cell(10).unwrap() as usize;
            let p: Vec<_> = (0..n).map(|i| w.cell(100 + i as i64).unwrap()).collect();
            assert_eq!(p, want[count]);
            count += 1;
        }
    }
    assert_eq!(count, want.len());
    assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
    (steps, count, peak)
}
#[test]
fn c39_r9a_native_streaming_normal_forms() {
    let a = trial(false);
    let b = trial(true);
    assert_eq!((a.0, a.1), (585581, 9331));
    assert_eq!((b.0, b.1), (253229, 3739));
    println!("R9A raw steps,count,peak={a:?} canonical={b:?}");
}
