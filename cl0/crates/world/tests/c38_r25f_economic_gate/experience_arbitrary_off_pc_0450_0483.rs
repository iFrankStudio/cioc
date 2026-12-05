[
        Op::Const { dst: 0, value: 0, next: 141 }, // 450
        Op::Const { dst: 1, value: 0, next: 452 }, // 451
        Op::Const { dst: 0, value: 201, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 1, value: 0, next: 455 }, // 454
        Op::Const { dst: 0, value: 203, next: 456 }, // 455
        Op::Write { address: 0, value: 1, next: 457 }, // 456
        Op::Const { dst: 1, value: 1, next: 458 }, // 457
        Op::Const { dst: 0, value: 75, next: 459 }, // 458
        Op::Write { address: 0, value: 1, next: 460 }, // 459
        Op::Const { dst: 1, value: 2, next: 461 }, // 460
        Op::Const { dst: 0, value: 76, next: 462 }, // 461
        Op::Write { address: 0, value: 1, next: 483 }, // 462
        Op::Const { dst: 0, value: 16, next: 464 }, // 463
        Op::Write { address: 0, value: 1, next: 465 }, // 464
        Op::Const { dst: 0, value: 10, next: 466 }, // 465
        Op::Const { dst: 1, value: 1, next: 467 }, // 466
        Op::Const { dst: 2, value: 2, next: 468 }, // 467
        Op::Const { dst: 3, value: price, next: 469 }, // 468
        Op::TransferCompute { recipient: 2, amount: 3, next: 470 }, // 469
        Op::Write { address: 0, value: 1, next: 471 }, // 470
        Op::Read { dst: 1, address: 0, next: 472 }, // 471
        Op::Branch { test: 1, nonzero: 471, zero: 473 }, // 472
        Op::Const { dst: 0, value: 11, next: 474 }, // 473
        Op::Read { dst: 1, address: 0, next: 475 }, // 474
        Op::Const { dst: 0, value: 32, next: 476 }, // 475
        Op::Read { dst: 2, address: 0, next: 477 }, // 476
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 478 }, // 477
        Op::Branch { test: 3, nonzero: 479, zero: 68 }, // 478
        Op::Const { dst: 1, value: 1, next: 480 }, // 479
        Op::Const { dst: 0, value: 74, next: 481 }, // 480
        Op::Write { address: 0, value: 1, next: 482 }, // 481
        Op::Const { dst: 3, value: 0, next: 141 }, // 482
        Op::Const { dst: 1, value: 0, next: 463 }, // 483
]
