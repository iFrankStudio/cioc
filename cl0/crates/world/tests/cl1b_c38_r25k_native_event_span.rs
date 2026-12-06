//! C38-R25d native equal-spacing production pilot, based on R24 finite differences. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B: u64 = 300000;
fn producer(mode: &str, price: i64, width: i64) -> Vec<Op> {
    match mode {
        "table_repair" => include!("fixtures/c38_r25/table_repair.rs"),
        "experience" => include!("fixtures/c38_r25/experience.rs"),
        "experience_arbitrary_span_sham" => {
            include!("fixtures/c38_r25/experience_arbitrary_span_sham.rs")
        }
        "experience_arbitrary_span" => include!("fixtures/c38_r25/experience_arbitrary_span.rs"),
        "experience_arbitrary_density_sham" => {
            include!("fixtures/c38_r25/experience_arbitrary_density_sham.rs")
        }
        "experience_arbitrary_density" => {
            include!("fixtures/c38_r25/experience_arbitrary_density.rs")
        }
        "experience_arbitrary_recovery_sham" => {
            include!("fixtures/c38_r25/experience_arbitrary_recovery_sham.rs")
        }
        "experience_arbitrary_recovery" => {
            include!("fixtures/c38_r25/experience_arbitrary_recovery.rs")
        }
        "experience_arbitrary_compact" => {
            include!("fixtures/c38_r25/experience_arbitrary_compact.rs")
        }
        "experience_arbitrary_gate" => include!("fixtures/c38_r25/experience_arbitrary_gate.rs"),
        "experience_arbitrary" => include!("fixtures/c38_r25/experience_arbitrary.rs"),
        "experience_arbitrary_off" => include!("fixtures/c38_r25/experience_arbitrary_off.rs"),
        _ => unreachable!(),
    }
}
fn buyer(intercept: i64, reward: i64) -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: 10,
            next: 1,
        }, // 0
        Op::Read {
            dst: 1,
            address: 0,
            next: 2,
        }, // 1
        Op::Branch {
            test: 1,
            nonzero: 3,
            zero: 1,
        }, // 2
        Op::Const {
            dst: 0,
            value: 16,
            next: 4,
        }, // 3
        Op::Read {
            dst: 2,
            address: 0,
            next: 5,
        }, // 4
        Op::Const {
            dst: 1,
            value: intercept,
            next: 6,
        }, // 5
        Op::Const {
            dst: 0,
            value: 53,
            next: 46,
        }, // 6
        Op::Branch {
            test: 2,
            nonzero: 8,
            zero: 12,
        }, // 7
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next: 47,
        }, // 8
        Op::Const {
            dst: 0,
            value: 1,
            next: 10,
        }, // 9
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 11,
        }, // 10
        Op::Branch {
            test: 2,
            nonzero: 8,
            zero: 12,
        }, // 11
        Op::Const {
            dst: 0,
            value: 16,
            next: 60,
        }, // 12
        Op::Read {
            dst: 2,
            address: 0,
            next: 14,
        }, // 13
        Op::Const {
            dst: 0,
            value: 50,
            next: 42,
        }, // 14
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: 16,
        }, // 15
        Op::Branch {
            test: 2,
            nonzero: 43,
            zero: 17,
        }, // 16
        Op::Const {
            dst: 3,
            value: 7,
            next: 18,
        }, // 17
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next: 43,
        }, // 18
        Op::Const {
            dst: 0,
            value: 10,
            next: 20,
        }, // 19
        Op::Read {
            dst: 2,
            address: 0,
            next: 21,
        }, // 20
        Op::Const {
            dst: 3,
            value: 1,
            next: 22,
        }, // 21
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: 23,
        }, // 22
        Op::Branch {
            test: 2,
            nonzero: 27,
            zero: 24,
        }, // 23
        Op::Const {
            dst: 0,
            value: 11,
            next: 25,
        }, // 24
        Op::Write {
            address: 0,
            value: 1,
            next: 26,
        }, // 25
        Op::Const {
            dst: 3,
            value: 0,
            next: 39,
        }, // 26
        Op::Const {
            dst: 0,
            value: 12,
            next: 28,
        }, // 27
        Op::Read {
            dst: 2,
            address: 0,
            next: 29,
        }, // 28
        Op::Sub {
            dst: 2,
            lhs: 1,
            rhs: 2,
            next: 30,
        }, // 29
        Op::Branch {
            test: 2,
            nonzero: 36,
            zero: 31,
        }, // 30
        Op::Const {
            dst: 2,
            value: 1,
            next: 32,
        }, // 31
        Op::Const {
            dst: 3,
            value: reward,
            next: 33,
        }, // 32
        Op::TransferCompute {
            recipient: 2,
            amount: 3,
            next: 34,
        }, // 33
        Op::Const {
            dst: 1,
            value: 1,
            next: 35,
        }, // 34
        Op::Const {
            dst: 3,
            value: 0,
            next: 37,
        }, // 35
        Op::Const {
            dst: 1,
            value: 0,
            next: 37,
        }, // 36
        Op::Const {
            dst: 0,
            value: 11,
            next: 38,
        }, // 37
        Op::Write {
            address: 0,
            value: 1,
            next: 39,
        }, // 38
        Op::Const {
            dst: 0,
            value: 10,
            next: 40,
        }, // 39
        Op::Const {
            dst: 1,
            value: 0,
            next: 41,
        }, // 40
        Op::Write {
            address: 0,
            value: 1,
            next: 1,
        }, // 41
        Op::Read {
            dst: 3,
            address: 0,
            next: 15,
        }, // 42
        Op::Const {
            dst: 0,
            value: 52,
            next: 44,
        }, // 43
        Op::Read {
            dst: 3,
            address: 0,
            next: 45,
        }, // 44
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next: 50,
        }, // 45
        Op::Read {
            dst: 3,
            address: 0,
            next: 7,
        }, // 46
        Op::Const {
            dst: 0,
            value: 54,
            next: 48,
        }, // 47
        Op::Read {
            dst: 0,
            address: 0,
            next: 49,
        }, // 48
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 0,
            next: 9,
        }, // 49
        Op::Const {
            dst: 0,
            value: 55,
            next: 51,
        },
        Op::Read {
            dst: 3,
            address: 0,
            next: 52,
        },
        Op::Branch {
            test: 3,
            nonzero: 53,
            zero: 19,
        },
        Op::Const {
            dst: 0,
            value: 16,
            next: 54,
        },
        Op::Read {
            dst: 2,
            address: 0,
            next: 55,
        },
        Op::Const {
            dst: 3,
            value: 9,
            next: 56,
        },
        Op::LessThan {
            dst: 0,
            lhs: 2,
            rhs: 3,
            next: 57,
        },
        Op::Branch {
            test: 0,
            nonzero: 19,
            zero: 58,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 59,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next: 19,
        },
        // Exactly 32 total recurrence/padding iterations, seven paid ops per iteration.
        Op::Read {
            dst: 2,
            address: 0,
            next: 61,
        }, // 60
        Op::Const {
            dst: 3,
            value: 32,
            next: 62,
        },
        Op::Sub {
            dst: 2,
            lhs: 3,
            rhs: 2,
            next: 63,
        },
        Op::Branch {
            test: 2,
            nonzero: 64,
            zero: 71,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 65,
        },
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 66,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 67,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 0,
            next: 68,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 69,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 0,
            next: 70,
        },
        Op::Branch {
            test: 2,
            nonzero: 64,
            zero: 71,
        },
        Op::Const {
            dst: 0,
            value: 16,
            next: 13,
        }, // 71
    ]
}
fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}
fn state(reg: &str, i: usize, a: i64) -> (i64, i64, i64, i64) {
    let phase = match reg {
        "slow" | "alias" => (i / 42) % 3,
        "fast" => (i / 8) % 3,
        "irregular" => [5, 17, 23, 47, 56, 73].iter().filter(|&&k| i >= k).count() % 3,
        _ => 0,
    };
    match reg {
        "affine" => (-1, 0, a, 0),
        "quadratic" => (-1, 0, a, 2),
        "slow" | "fast" | "irregular" | "alias" => (
            -1,
            [0, 5, -3][phase],
            [a, -a, a + 1][phase],
            [0, 2, -2][phase],
        ),
        "local" => (if i >= 42 { 7 } else { -1 }, 0, a, 0),
        _ => unreachable!(),
    }
}
fn target(x: i64, a: i64, b: i64, reg: &str, i: usize) -> i64 {
    let (e, d, s, c) = state(reg, i, a);
    s * x
        + b
        + d
        + c * x * (x - 1) / 2
        + (if x == e { 7 } else { 0 })
        + (if reg == "alias" && i >= 42 && x >= 9 {
            11
        } else {
            0
        })
}

#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Preserve historical evidence metadata.
    steps: u64,
    probes: u64,
    sales: u64,
    rejected: u64,
    correct: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    peak: usize,
    producer: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    buyer: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    trap: bool,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    data_peak: usize,
    diagnostics: u64,
    rebuilds: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    bad: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    distinct: usize,
    query_service: u64,
    verify_service: u64,
    own_steps: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    skips: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    permits: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    blocks: u64,
    reused: u64,
    failed: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    domain_bad: u64,
    arithmetic: u64,
    arithmetic_reject: u64,
    recovery_opportunities: u64,
    recovery_blocks: u64,
    density_opportunities: u64,
    density_blocks: u64,
    span_opportunities: u64,
    span_blocks: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    span_disagree: u64,
}
#[allow(clippy::too_many_arguments)] // Preserve the frozen positional experiment matrix.
fn trial(
    mode: &str,
    a: i64,
    b: i64,
    reg: &str,
    price: i64,
    reward: i64,
    initial: u64,
    width: i64,
    horizon: usize,
    schedule: &str,
) -> Row {
    let mut w = World::with_strict_capacity(128, 512, 640);
    let p0 = producer(mode, price, width);
    w.load(Process::new(1, p0.clone(), initial)).unwrap();
    w.load(Process::new(2, buyer(b, reward), B)).unwrap();
    for k in [
        10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 50, 51, 52, 53, 54, 55,
    ] {
        set(&mut w, k, 0)
    }
    let xs: Vec<i64> = (0..horizon)
        .map(|i| {
            let i = i as i64;
            let n = (width - 1) / 2 + 1;
            match schedule {
                "spread" => 4 + i % width,
                "grouped" => 4 + i / (horizon as i64 / width),
                "burst" => 4 + ((i / 4 * 5 + i % 2) % width),
                "stride2" => 4 + 2 * (i % n),
                "stride3" => 4 + 3 * (i % ((width - 1) / 3 + 1)),
                "reverse" => 3 + width - i % width,
                "reverse2" => 4 + 2 * (n - 1 - i % n),
                "alternating" => {
                    4 + if (i / width) % 2 == 0 {
                        i % width
                    } else {
                        width - 1 - i % width
                    }
                }
                "sparse_burst" => 4 + 2 * ((i / 3) % n),
                "shift_asc_sparse" => {
                    if i < 42 {
                        4 + i % width
                    } else {
                        4 + 2 * ((i - 42) % n)
                    }
                }
                "shift_sparse_repeat" => {
                    if i < 42 {
                        4 + 2 * (i % n)
                    } else {
                        4 + 2 * (((i - 42) / 3) % n)
                    }
                }
                "shift_reverse_repeat" => {
                    if i < 28 {
                        3 + width - i % width
                    } else if i < 56 {
                        4 + ((i - 28) / 4) % width
                    } else {
                        4 + 2 * ((i - 56) % n)
                    }
                }
                _ => unreachable!(),
            }
        })
        .collect();
    assert!(xs.iter().all(|x| *x >= 4 && *x <= 31));
    let mut distinct = 0;
    let mut seen = std::collections::BTreeSet::new();
    for (i, x) in xs.iter().enumerate() {
        if i > 0 && state(reg, i, a) != state(reg, i - 1, a) {
            distinct += seen.len();
            seen.clear();
        }
        seen.insert(*x);
    }
    distinct += seen.len();
    let (e, d, s, c) = state(reg, 0, a);
    set(&mut w, 50, e);
    set(&mut w, 52, d);
    set(&mut w, 53, s);
    set(&mut w, 54, c);
    set(&mut w, 51, xs[0]);
    let (mut steps, mut probes, mut sales, mut rejected, mut correct) = (0_u64, 0, 0, 0, 0_usize);
    let (mut diagnostics, mut rebuilds, mut bad) = (0_u64, 0_u64, 0_u64);
    let mut trap = false;
    let (mut service, mut query_service, mut verify_service, mut own_steps) =
        (0_u64, 0_u64, 0_u64, 0_u64);
    let mut request = 0_i64;
    let (skips, mut permits, blocks) = (0_u64, 0_u64, 0_u64);
    let (mut reused, mut failed, mut domain_bad) = (0_u64, 0_u64, 0_u64);
    let (mut arithmetic, mut arithmetic_reject) = (0_u64, 0_u64);
    let (mut recovery_opportunities, mut recovery_blocks) = (0_u64, 0_u64);
    let (mut density_opportunities, mut density_blocks) = (0_u64, 0_u64);
    let (mut older, mut newer) = (-1_i64, -1_i64);
    let (mut span_opportunities, mut span_blocks, mut span_disagree) = (0_u64, 0_u64, 0_u64);
    let (mut prior_balance, mut latest_balance) = (0_i64, 0_i64);
    let mut peak = w.occupied_units();
    let mut data_peak = w.used_cells();
    while correct < xs.len() && w.process(1).unwrap().credits > 0 {
        let pp = w.process(1).unwrap();
        let bp = w.process(2).unwrap();
        let (pc, bc, pc0, bc0) = (pp.credits, bp.credits, pp.pc, bp.pc);
        assert!(w.step());
        steps += 1;
        assert!(steps < 600000);
        let p = w.process(1).unwrap();
        let q = w.process(2).unwrap();
        assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(), Some(initial + B - steps));
        assert_eq!(w.available_compute_pool(), 0);
        peak = peak.max(w.occupied_units());
        data_peak = data_peak.max(w.used_cells());
        assert!(peak <= 640);
        let ev = w.events().last().unwrap();
        if ev.process == 1 {
            own_steps += 1;
            if mode.starts_with("experience_arbitrary_span") {
                if pc0 == 458 {
                    prior_balance = latest_balance;
                    latest_balance = w.cell(220).unwrap();
                    assert_eq!(w.cell(221), Some(prior_balance));
                }
                if pc0 == 470 {
                    span_opportunities += 1;
                    assert_eq!(p.registers[2] != 0, p.registers[1] < prior_balance);
                    assert_eq!(p.registers[3] != 0, p.registers[1] < latest_balance);
                    if p.registers[2] != p.registers[3] {
                        span_disagree += 1;
                    }
                    if p.pc == 456 {
                        span_blocks += 1;
                    }
                }
            }
            if mode.starts_with("experience_arbitrary_density") {
                if pc0 == 203 {
                    older = newer;
                    newer = correct as i64;
                }
                if pc0 == 471 {
                    density_opportunities += 1;
                    assert_eq!(w.cell(222), Some(correct as i64));
                    assert_eq!(w.cell(221), Some(older));
                    assert_eq!(w.cell(220), Some(newer));
                    assert_eq!(p.registers[3] != 0, correct as i64 - older <= 4);
                    if p.pc == 456 {
                        density_blocks += 1;
                    }
                }
            }
            if mode.starts_with("experience_arbitrary_recovery") && pc0 == 466 {
                recovery_opportunities += 1;
                if p.pc == 469 {
                    recovery_blocks += 1;
                }
            }
        }
        if ev.process == 2 {
            if bc0 == 3 {
                service = 0;
                request = w.cell(10).unwrap();
            }
            if bc0 >= 3 {
                service += 1;
            }
            if bc0 == 41 {
                if request == 1 {
                    if query_service != 0 && reg != "local" && reg != "alias" {
                        assert_eq!(service, query_service);
                    }
                    query_service = service;
                } else if w.cell(11) == Some(1) {
                    if verify_service != 0 && reg != "local" && reg != "alias" {
                        assert_eq!(service, verify_service);
                    }
                    verify_service = service;
                }
            }
        }
        if ev.process == 1 && mode.starts_with("experience") {
            if matches!(&ev.kind, EventKind::CellWritten { key: 77, value: 1 }) {
                arithmetic += 1;
            }
            if matches!(&ev.kind, EventKind::CellWritten { key: 78, value: 1 }) {
                arithmetic_reject += 1;
            }
            if matches!(&ev.kind, EventKind::CellWritten { key: 75, value: 1 }) {
                permits += 1;
                diagnostics += 1;
            }
            if matches!(&ev.kind, EventKind::CellWritten { key: 74, value: 1 }) {
                failed += 1;
            }
            if matches!(&ev.kind, EventKind::CellWritten { key: 76, value: 2 }) {
                reused += 2;
            }
        }
        if p.stopped {
            assert_eq!(ev.process, 1);
            assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));
            trap = true;
            break;
        }
        if ev.process == 1 && matches!(p0[pc0], Op::TransferCompute { .. }) {
            if (mode == "experience_arbitrary" && pc0 == 469
                || (mode == "experience_arbitrary_compact"
                    || mode == "experience_arbitrary_gate"
                    || mode.starts_with("experience_arbitrary_recovery")
                    || mode.starts_with("experience_arbitrary_density")
                    || mode.starts_with("experience_arbitrary_span"))
                    && pc0 == 441)
            {
                assert_eq!(w.cell(16), Some(0), "holdout must query f(0)");
            }
            probes += 1;
            assert_eq!(pc - p.credits, price as u64 + 1);
            assert_eq!(q.credits - bc, price as u64);
        }
        if ev.process == 2 && matches!(q.code.nodes[bc0], Op::TransferCompute { .. }) {
            sales += 1;
            assert_eq!(bc - q.credits, reward as u64 + 1);
            assert_eq!(p.credits - pc, reward as u64);
        }
        if ev.process == 2
            && matches!(&ev.kind, EventKind::CellWritten { key: 11, value: 0 })
            && w.cell(10) == Some(2)
        {
            rejected += 1;
        }
        if (mode == "cheap_cool" || mode.starts_with("experience")) && ev.process == 1 {
            if mode == "cheap_cool"
                && matches!(&ev.kind, EventKind::CellWritten { key: 21, value: 0 })
            {
                diagnostics += 1;
            }
            if matches!(&ev.kind, EventKind::CellWritten { key: 30, value: 1 }) {
                rebuilds += 1;
                let (_, d, s, c) = state(reg, correct, a);
                if w.cell(32) != Some(b + d)
                    || w.cell(33) != Some(s)
                    || w.cell(34).unwrap_or(0) != c
                {
                    bad += 1;
                }
                let (b0, d0, c0) = (
                    w.cell(32).unwrap(),
                    w.cell(33).unwrap(),
                    w.cell(34).unwrap_or(0),
                );
                if (4..=3 + width)
                    .any(|x| b0 + d0 * x + c0 * x * (x - 1) / 2 != target(x, a, b, reg, correct))
                {
                    domain_bad += 1;
                }
            }
        }
        if ev.process == 1 && matches!(&ev.kind, EventKind::CellWritten { key: 13, .. }) {
            assert_eq!(w.cell(11), Some(1));
            assert_eq!(w.cell(13), Some(target(xs[correct], a, b, reg, correct)));
        }
        if ev.process == 1 && matches!(&ev.kind, EventKind::CellWritten { key: 14, value: 1 }) {
            correct += 1;
            if correct < xs.len() {
                set(&mut w, 51, xs[correct]);
                set(&mut w, 14, 0);
                let (e, d, s, c) = state(reg, correct, a);
                set(&mut w, 50, e);
                set(&mut w, 52, d);
                set(&mut w, 53, s);
                set(&mut w, 54, c);
                set(&mut w, 55, i64::from(reg == "alias" && correct >= 42));
            }
        }
    }
    assert!(sales >= correct as u64 && sales <= correct as u64 + 1);
    assert_eq!(w.process(1).unwrap().code.nodes, p0);
    Row {
        steps,
        probes,
        sales,
        rejected,
        correct,
        peak,
        producer: w.process(1).unwrap().credits,
        buyer: w.process(2).unwrap().credits,
        trap,
        data_peak,
        diagnostics,
        rebuilds,
        bad,
        distinct,
        query_service,
        verify_service,
        own_steps,
        skips,
        permits,
        blocks,
        reused,
        failed,
        domain_bad,
        arithmetic,
        arithmetic_reject,
        recovery_opportunities,
        recovery_blocks,
        density_opportunities,
        density_blocks,
        span_opportunities,
        span_blocks,
        span_disagree,
    }
}

#[test]
fn c38_r25k_native_event_span() {
    for a in [-2, 2] {
        let b = 3 - a;
        for reg in ["affine", "slow", "fast", "irregular", "local", "alias"] {
            for width in [7, 28] {
                for price in [6, 100] {
                    for schedule in [
                        "spread",
                        "grouped",
                        "burst",
                        "stride2",
                        "stride3",
                        "reverse",
                        "reverse2",
                        "alternating",
                        "sparse_burst",
                        "shift_asc_sparse",
                        "shift_sparse_repeat",
                        "shift_reverse_repeat",
                    ] {
                        let horizon = 84;
                        let reward = 480;
                        let initial = 100000;
                        for mode in [
                            "experience",
                            "experience_arbitrary_gate",
                            "experience_arbitrary_span_sham",
                            "experience_arbitrary_span",
                        ] {
                            let r = trial(
                                mode, a, b, reg, price, reward, initial, width, horizon, schedule,
                            );
                            assert_eq!(r.correct, horizon);
                            if reg != "local" && reg != "alias" {
                                assert_eq!(r.query_service, 258);
                                assert_eq!(r.verify_service, 266);
                            }
                            assert_eq!(
                                r.producer as i64 - initial as i64,
                                reward * r.sales as i64
                                    - price * r.probes as i64
                                    - r.own_steps as i64
                            );
                            if mode.starts_with("experience") {
                                assert!(r.rebuilds + r.failed <= r.diagnostics);
                                assert_eq!(
                                    r.probes,
                                    2 + r.rejected
                                        + r.diagnostics
                                            * (if mode == "experience_refresh" { 3 } else { 1 })
                                );
                            }
                            if mode == "experience_refresh" {
                                assert_eq!(r.reused, 0);
                            }
                            if mode != "experience_refresh" && mode.starts_with("experience") {
                                assert_eq!(r.reused, 2 * r.diagnostics);
                            }
                            if mode.starts_with("experience_arbitrary") {
                                assert_eq!(r.arithmetic, r.arithmetic_reject + r.diagnostics);
                            }
                            if mode.starts_with("experience_arbitrary_recovery") {
                                assert_eq!(
                                    r.recovery_opportunities,
                                    r.arithmetic + r.recovery_blocks
                                );
                            }
                            if mode.starts_with("experience_arbitrary_density") {
                                assert_eq!(
                                    r.density_opportunities,
                                    r.arithmetic + r.density_blocks
                                );
                            }
                            if mode.starts_with("experience_arbitrary_span") {
                                assert_eq!(r.span_opportunities, r.arithmetic + r.span_blocks);
                            }
                            if reg == "affine" && mode.starts_with("experience") {
                                assert_eq!(r.probes, 2);
                                assert_eq!(r.diagnostics, 0);
                            }
                            println!("a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                        }
                    }
                }
            }
        }
    }
}
