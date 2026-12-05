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
        Op::Const { dst: 0, value: 223, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 2, value: 300, next: 467 }, // 466
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 468 }, // 467
        Op::Branch { test: 3, nonzero: 469, zero: 470 }, // 468
        Op::Const { dst: 1, value: 300, next: 471 }, // 469
        Op::Const { dst: 1, value: 100, next: 471 }, // 470
        Op::Const { dst: 0, value: 224, next: 472 }, // 471
        Op::Write { address: 0, value: 1, next: 473 }, // 472
        Op::Const { dst: 2, value: 3+width, next: 474 }, // 473
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 475 }, // 474
        Op::Const { dst: 0, value: 484, next: 476 }, // 475
        Op::PatchConst { node: 0, value: 2, next: 477 }, // 476
        Op::Const { dst: 0, value: 32, next: 478 }, // 477
        Op::Read { dst: 1, address: 0, next: 479 }, // 478
        Op::Const { dst: 0, value: 33, next: 480 }, // 479
        Op::Read { dst: 2, address: 0, next: 481 }, // 480
        Op::Const { dst: 0, value: 224, next: 482 }, // 481
        Op::Read { dst: 0, address: 0, next: 483 }, // 482
        Op::Write { address: 0, value: 1, next: 502 }, // 483
        Op::Const { dst: 3, value: 0, next: 485 }, // 484
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 486 }, // 485
        Op::Branch { test: 3, nonzero: 487, zero: 493 }, // 486
        Op::Const { dst: 3, value: 1, next: 488 }, // 487
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 489 }, // 488
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 490 }, // 489
        Op::Const { dst: 3, value: 34, next: 491 }, // 490
        Op::Read { dst: 3, address: 3, next: 492 }, // 491
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 483 }, // 492
        Op::Const { dst: 0, value: 10, next: 443 }, // 493
        Op::Const { dst: 0, value: 224, next: 495 }, // 494
        Op::Read { dst: 1, address: 0, next: 496 }, // 495
        Op::Const { dst: 0, value: 223, next: 497 }, // 496
        Op::Write { address: 0, value: 1, next: 498 }, // 497
        Op::Const { dst: 0, value: 46, next: 499 }, // 498
        Op::PatchConst { node: 0, value: 1, next: 500 }, // 499
        Op::Const { dst: 0, value: 145, next: 501 }, // 500
        Op::PatchConst { node: 0, value: 1, next: 141 }, // 501
        Op::Const { dst: 3, value: 225, next: 503 }, // 502
        Op::Read { dst: 3, address: 3, next: 504 }, // 503
        Op::Branch { test: 3, nonzero: 484, zero: 505 }, // 504
        Op::Const { dst: 3, value: 10, next: 506 }, // 505
        Op::Read { dst: 3, address: 3, next: 507 }, // 506
        Op::Branch { test: 3, nonzero: 484, zero: 508 }, // 507
        Op::Const { dst: 3, value: 226, next: 509 }, // 508
        Op::Write { address: 3, value: 0, next: 510 }, // 509
        Op::Const { dst: 3, value: 227, next: 511 }, // 510
        Op::Write { address: 3, value: 1, next: 512 }, // 511
        Op::Const { dst: 3, value: 228, next: 513 }, // 512
        Op::Write { address: 3, value: 2, next: 514 }, // 513
        Op::Const { dst: 0, value: 11, next: 515 }, // 514
        Op::Read { dst: 1, address: 0, next: 516 }, // 515
        Op::Const { dst: 0, value: 32, next: 517 }, // 516
        Op::Read { dst: 2, address: 0, next: 518 }, // 517
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 519 }, // 518
        Op::Branch { test: 3, nonzero: 529, zero: 520 }, // 519
        Op::Const { dst: 0, value: 225, next: 521 }, // 520
        Op::Const { dst: 1, value: 1, next: 522 }, // 521
        Op::Write { address: 0, value: 1, next: 523 }, // 522
        Op::Const { dst: 0, value: 226, next: 524 }, // 523
        Op::Read { dst: 0, address: 0, next: 525 }, // 524
        Op::Const { dst: 3, value: 227, next: 526 }, // 525
        Op::Read { dst: 1, address: 3, next: 527 }, // 526
        Op::Const { dst: 3, value: 228, next: 528 }, // 527
        Op::Read { dst: 2, address: 3, next: 484 }, // 528
        Op::Const { dst: 0, value: 10, next: 443 }, // 529
        Op::Const { dst: 0, value: 225, next: 531 }, // 530
        Op::Const { dst: 1, value: 0, next: 532 }, // 531
        Op::Write { address: 0, value: 1, next: 464 }, // 532
]
