[
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 458 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Const { dst: 0, value: 221, next: 464 }, // 463
        Op::Read { dst: 2, address: 0, next: 465 }, // 464
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 466 }, // 465
        Op::Branch { test: 3, nonzero: 467, zero: 467 }, // 466
        Op::Write { address: 0, value: 1, next: 468 }, // 467
        Op::Const { dst: 0, value: 0, next: 205 }, // 468
        Op::Const { dst: 1, value: 0, next: 470 }, // 469
        Op::Write { address: 0, value: 1, next: 456 }, // 470
]
