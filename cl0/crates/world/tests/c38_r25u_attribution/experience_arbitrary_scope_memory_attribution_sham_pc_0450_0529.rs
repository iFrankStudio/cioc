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
        Op::Const { dst: 2, value: 103+width, next: 481 }, // 475
        Op::Const { dst: 0, value: 118, next: 477 }, // 476
        Op::PatchConst { node: 0, value: 1, next: 478 }, // 477
        Op::Const { dst: 0, value: 132, next: 479 }, // 478
        Op::PatchConst { node: 0, value: 1, next: 480 }, // 479
        Op::Const { dst: 0, value: 34, next: 109 }, // 480
        Op::Const { dst: 0, value: 222, next: 498 }, // 481
        Op::Branch { test: 3, nonzero: 483, zero: 484 }, // 482
        Op::Const { dst: 1, value: 103+width, next: 498 }, // 483
        Op::Const { dst: 0, value: 221, next: 485 }, // 484
        Op::Write { address: 0, value: 1, next: 476 }, // 485
        Op::Const { dst: 0, value: 221, next: 487 }, // 486
        Op::Read { dst: 2, address: 0, next: 488 }, // 487
        Op::Branch { test: 2, nonzero: 489, zero: 169 }, // 488
        Op::Const { dst: 0, value: 51, next: 490 }, // 489
        Op::Read { dst: 1, address: 0, next: 491 }, // 490
        Op::Const { dst: 0, value: 100, next: 492 }, // 491
        Op::Add { dst: 1, lhs: 1, rhs: 0, next: 493 }, // 492
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 494 }, // 493
        Op::Branch { test: 3, nonzero: 495, zero: 169 }, // 494
        Op::Const { dst: 0, value: 222, next: 502 }, // 495
        Op::Const { dst: 1, value: 1, next: 497 }, // 496
        Op::PatchConst { node: 0, value: 1, next: 169 }, // 497
        Op::Read { dst: 3, address: 0, next: 499 }, // 498
        Op::LessThan { dst: 2, lhs: 1, rhs: 3, next: 500 }, // 499
        Op::Branch { test: 2, nonzero: 501, zero: 484 }, // 500
        Op::Const { dst: 2, value: 0, next: 506 }, // 501
        Op::Read { dst: 2, address: 0, next: 503 }, // 502
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 504 }, // 503
        Op::Branch { test: 3, nonzero: 507, zero: 169 }, // 504
        Op::Write { address: 0, value: 1, next: 169 }, // 505
        Op::Add { dst: 1, lhs: 3, rhs: 2, next: 484 }, // 506
        Op::Const { dst: 0, value: 36, next: 508 }, // 507
        Op::Read { dst: 1, address: 0, next: 509 }, // 508
        Op::Const { dst: 0, value: 37, next: 510 }, // 509
        Op::Read { dst: 2, address: 0, next: 511 }, // 510
        Op::Const { dst: 0, value: 51, next: 512 }, // 511
        Op::Read { dst: 3, address: 0, next: 513 }, // 512
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 514 }, // 513
        Op::Const { dst: 0, value: 38, next: 515 }, // 514
        Op::Read { dst: 0, address: 0, next: 516 }, // 515
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 517 }, // 516
        Op::Const { dst: 0, value: 1, next: 518 }, // 517
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 519 }, // 518
        Op::Branch { test: 3, nonzero: 513, zero: 520 }, // 519
        Op::Const { dst: 0, value: 12, next: 521 }, // 520
        Op::Read { dst: 2, address: 0, next: 522 }, // 521
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 523 }, // 522
        Op::Branch { test: 3, nonzero: 524, zero: 524 }, // 523
        Op::Const { dst: 0, value: 51, next: 525 }, // 524
        Op::Read { dst: 1, address: 0, next: 526 }, // 525
        Op::Const { dst: 0, value: 100, next: 527 }, // 526
        Op::Add { dst: 1, lhs: 1, rhs: 0, next: 528 }, // 527
        Op::Const { dst: 0, value: 222, next: 529 }, // 528
        Op::Write { address: 0, value: 1, next: 169 }, // 529
]
