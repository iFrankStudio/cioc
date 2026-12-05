[
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::Const { dst: 0, value: 221, next: 457 }, // 456
        Op::Read { dst: 1, address: 0, next: 458 }, // 457
        Op::Const { dst: 2, value: 1, next: 459 }, // 458
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 460 }, // 459
        Op::Write { address: 0, value: 1, next: 149 }, // 460
        Op::Const { dst: 0, value: 221, next: 462 }, // 461
        Op::Read { dst: 1, address: 0, next: 463 }, // 462
        Op::Const { dst: 2, value: 1, next: 464 }, // 463
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 465 }, // 464
        Op::Write { address: 0, value: 1, next: 169 }, // 465
        Op::Const { dst: 0, value: 221, next: 467 }, // 466
        Op::Read { dst: 1, address: 0, next: 468 }, // 467
        Op::Const { dst: 2, value: 0, next: 469 }, // 468
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 470 }, // 469
        Op::Branch { test: 3, nonzero: 474, zero: 471 }, // 470
        Op::Const { dst: 1, value: 2, next: 472 }, // 471
        Op::Const { dst: 0, value: 221, next: 473 }, // 472
        Op::Write { address: 0, value: 1, next: 205 }, // 473
        Op::Const { dst: 1, value: 0, next: 475 }, // 474
        Op::Const { dst: 0, value: 221, next: 476 }, // 475
        Op::Write { address: 0, value: 1, next: 188 }, // 476
]
