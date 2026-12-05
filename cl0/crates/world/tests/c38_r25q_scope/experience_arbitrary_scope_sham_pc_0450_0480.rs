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
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 463
        Op::Const { dst: 0, value: 205, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 0, value: 208, next: 467 }, // 466
        Op::Read { dst: 2, address: 0, next: 468 }, // 467
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 469 }, // 468
        Op::Const { dst: 2, value: 3+width, next: 470 }, // 469
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 471 }, // 470
        Op::Branch { test: 3, nonzero: 472, zero: 473 }, // 471
        Op::Const { dst: 1, value: 3+width, next: 473 }, // 472
        Op::Const { dst: 2, value: 100, next: 474 }, // 473
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 475 }, // 474
        Op::Const { dst: 2, value: 103+width, next: 476 }, // 475
        Op::Const { dst: 0, value: 118, next: 477 }, // 476
        Op::PatchConst { node: 0, value: 2, next: 478 }, // 477
        Op::Const { dst: 0, value: 132, next: 479 }, // 478
        Op::PatchConst { node: 0, value: 2, next: 480 }, // 479
        Op::Const { dst: 0, value: 34, next: 109 }, // 480
]
