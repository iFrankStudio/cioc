//! C38-R11 native layered knowledge and robust anchor diagnosis. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B:u64=300000;
fn producer(mode:&str,price:i64)->Vec<Op>{
    match mode{
    "direct"=>vec![
        Op::Const { dst: 0, value: 51, next: 1 }, // 0
        Op::Read { dst: 1, address: 0, next: 2 }, // 1
        Op::Const { dst: 0, value: 16, next: 3 }, // 2
        Op::Write { address: 0, value: 1, next: 4 }, // 3
        Op::Const { dst: 0, value: 10, next: 5 }, // 4
        Op::Const { dst: 1, value: 1, next: 6 }, // 5
        Op::Const { dst: 2, value: 2, next: 7 }, // 6
        Op::Const { dst: 3, value: price, next: 8 }, // 7
        Op::TransferCompute { recipient: 2, amount: 3, next: 9 }, // 8
        Op::Write { address: 0, value: 1, next: 10 }, // 9
        Op::Read { dst: 1, address: 0, next: 11 }, // 10
        Op::Branch { test: 1, nonzero: 10, zero: 12 }, // 11
        Op::Const { dst: 0, value: 11, next: 13 }, // 12
        Op::Read { dst: 1, address: 0, next: 14 }, // 13
        Op::Const { dst: 0, value: 12, next: 15 }, // 14
        Op::Write { address: 0, value: 1, next: 16 }, // 15
        Op::Const { dst: 1, value: 0, next: 17 }, // 16
        Op::Const { dst: 0, value: 19, next: 18 }, // 17
        Op::Write { address: 0, value: 1, next: 19 }, // 18
        Op::Const { dst: 0, value: 51, next: 20 }, // 19
        Op::Read { dst: 1, address: 0, next: 21 }, // 20
        Op::Const { dst: 0, value: 16, next: 22 }, // 21
        Op::Write { address: 0, value: 1, next: 23 }, // 22
        Op::Const { dst: 0, value: 10, next: 24 }, // 23
        Op::Const { dst: 1, value: 2, next: 25 }, // 24
        Op::Write { address: 0, value: 1, next: 26 }, // 25
        Op::Read { dst: 1, address: 0, next: 27 }, // 26
        Op::Branch { test: 1, nonzero: 26, zero: 28 }, // 27
        Op::Const { dst: 0, value: 11, next: 29 }, // 28
        Op::Read { dst: 1, address: 0, next: 30 }, // 29
        Op::Branch { test: 1, nonzero: 31, zero: 0 }, // 30
        Op::Const { dst: 0, value: 12, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 13, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 1, value: 1, next: 36 }, // 35
        Op::Const { dst: 0, value: 14, next: 37 }, // 36
        Op::Write { address: 0, value: 1, next: 38 }, // 37
        Op::Const { dst: 3, value: 0, next: 0 }, // 38
    ],
    "unchecked"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 3, value: 0, next: 34 }, // 33
        Op::Const { dst: 0, value: 51, next: 35 }, // 34
        Op::Read { dst: 2, address: 0, next: 36 }, // 35
        Op::Const { dst: 0, value: 15, next: 37 }, // 36
        Op::Read { dst: 1, address: 0, next: 38 }, // 37
        Op::Const { dst: 0, value: 17, next: 39 }, // 38
        Op::Read { dst: 3, address: 0, next: 40 }, // 39
        Op::Branch { test: 2, nonzero: 41, zero: 45 }, // 40
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 42 }, // 41
        Op::Const { dst: 0, value: 1, next: 43 }, // 42
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 44 }, // 43
        Op::Branch { test: 2, nonzero: 41, zero: 45 }, // 44
        Op::Const { dst: 0, value: 12, next: 46 }, // 45
        Op::Write { address: 0, value: 1, next: 47 }, // 46
        Op::Const { dst: 1, value: 1, next: 48 }, // 47
        Op::Const { dst: 0, value: 19, next: 49 }, // 48
        Op::Write { address: 0, value: 1, next: 50 }, // 49
        Op::Const { dst: 3, value: 0, next: 70 }, // 50
        Op::Const { dst: 0, value: 51, next: 52 }, // 51
        Op::Read { dst: 1, address: 0, next: 53 }, // 52
        Op::Const { dst: 0, value: 16, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Const { dst: 0, value: 10, next: 56 }, // 55
        Op::Const { dst: 1, value: 1, next: 57 }, // 56
        Op::Const { dst: 2, value: 2, next: 58 }, // 57
        Op::Const { dst: 3, value: price, next: 59 }, // 58
        Op::TransferCompute { recipient: 2, amount: 3, next: 60 }, // 59
        Op::Write { address: 0, value: 1, next: 61 }, // 60
        Op::Read { dst: 1, address: 0, next: 62 }, // 61
        Op::Branch { test: 1, nonzero: 61, zero: 63 }, // 62
        Op::Const { dst: 0, value: 11, next: 64 }, // 63
        Op::Read { dst: 1, address: 0, next: 65 }, // 64
        Op::Const { dst: 0, value: 12, next: 66 }, // 65
        Op::Write { address: 0, value: 1, next: 67 }, // 66
        Op::Const { dst: 1, value: 0, next: 68 }, // 67
        Op::Const { dst: 0, value: 19, next: 69 }, // 68
        Op::Write { address: 0, value: 1, next: 70 }, // 69
        Op::Const { dst: 0, value: 51, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 16, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 10, next: 75 }, // 74
        Op::Const { dst: 1, value: 2, next: 76 }, // 75
        Op::Write { address: 0, value: 1, next: 77 }, // 76
        Op::Read { dst: 1, address: 0, next: 78 }, // 77
        Op::Branch { test: 1, nonzero: 77, zero: 79 }, // 78
        Op::Const { dst: 0, value: 11, next: 80 }, // 79
        Op::Read { dst: 1, address: 0, next: 81 }, // 80
        Op::Branch { test: 1, nonzero: 82, zero: 51 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 1, address: 0, next: 84 }, // 83
        Op::Const { dst: 0, value: 13, next: 85 }, // 84
        Op::Write { address: 0, value: 1, next: 86 }, // 85
        Op::Const { dst: 1, value: 1, next: 87 }, // 86
        Op::Const { dst: 0, value: 14, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Const { dst: 0, value: 19, next: 90 }, // 89
        Op::Read { dst: 1, address: 0, next: 91 }, // 90
        Op::Branch { test: 1, nonzero: 34, zero: 51 }, // 91
    ],
    "validated"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 1, value: 2, next: 34 }, // 33
        Op::Const { dst: 0, value: 16, next: 35 }, // 34
        Op::Write { address: 0, value: 1, next: 36 }, // 35
        Op::Const { dst: 0, value: 10, next: 37 }, // 36
        Op::Const { dst: 1, value: 1, next: 38 }, // 37
        Op::Const { dst: 2, value: 2, next: 39 }, // 38
        Op::Const { dst: 3, value: price, next: 40 }, // 39
        Op::TransferCompute { recipient: 2, amount: 3, next: 41 }, // 40
        Op::Write { address: 0, value: 1, next: 42 }, // 41
        Op::Read { dst: 1, address: 0, next: 43 }, // 42
        Op::Branch { test: 1, nonzero: 42, zero: 44 }, // 43
        Op::Const { dst: 0, value: 11, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 18, next: 47 }, // 46
        Op::Write { address: 0, value: 1, next: 48 }, // 47
        Op::Const { dst: 2, value: 2, next: 49 }, // 48
        Op::Const { dst: 0, value: 15, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 17, next: 52 }, // 51
        Op::Read { dst: 3, address: 0, next: 53 }, // 52
        Op::Branch { test: 2, nonzero: 54, zero: 58 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 55 }, // 54
        Op::Const { dst: 0, value: 1, next: 56 }, // 55
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 57 }, // 56
        Op::Branch { test: 2, nonzero: 54, zero: 58 }, // 57
        Op::Const { dst: 0, value: 18, next: 59 }, // 58
        Op::Read { dst: 2, address: 0, next: 60 }, // 59
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 61 }, // 60
        Op::Branch { test: 3, nonzero: 79, zero: 62 }, // 61
        Op::Const { dst: 0, value: 51, next: 63 }, // 62
        Op::Read { dst: 2, address: 0, next: 64 }, // 63
        Op::Const { dst: 0, value: 15, next: 65 }, // 64
        Op::Read { dst: 1, address: 0, next: 66 }, // 65
        Op::Const { dst: 0, value: 17, next: 67 }, // 66
        Op::Read { dst: 3, address: 0, next: 68 }, // 67
        Op::Branch { test: 2, nonzero: 69, zero: 73 }, // 68
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 70 }, // 69
        Op::Const { dst: 0, value: 1, next: 71 }, // 70
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 72 }, // 71
        Op::Branch { test: 2, nonzero: 69, zero: 73 }, // 72
        Op::Const { dst: 0, value: 12, next: 74 }, // 73
        Op::Write { address: 0, value: 1, next: 75 }, // 74
        Op::Const { dst: 1, value: 1, next: 76 }, // 75
        Op::Const { dst: 0, value: 19, next: 77 }, // 76
        Op::Write { address: 0, value: 1, next: 78 }, // 77
        Op::Const { dst: 3, value: 0, next: 98 }, // 78
        Op::Const { dst: 0, value: 51, next: 80 }, // 79
        Op::Read { dst: 1, address: 0, next: 81 }, // 80
        Op::Const { dst: 0, value: 16, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Const { dst: 0, value: 10, next: 84 }, // 83
        Op::Const { dst: 1, value: 1, next: 85 }, // 84
        Op::Const { dst: 2, value: 2, next: 86 }, // 85
        Op::Const { dst: 3, value: price, next: 87 }, // 86
        Op::TransferCompute { recipient: 2, amount: 3, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Read { dst: 1, address: 0, next: 90 }, // 89
        Op::Branch { test: 1, nonzero: 89, zero: 91 }, // 90
        Op::Const { dst: 0, value: 11, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 12, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 1, value: 0, next: 96 }, // 95
        Op::Const { dst: 0, value: 19, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 51, next: 99 }, // 98
        Op::Read { dst: 1, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 16, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 10, next: 103 }, // 102
        Op::Const { dst: 1, value: 2, next: 104 }, // 103
        Op::Write { address: 0, value: 1, next: 105 }, // 104
        Op::Read { dst: 1, address: 0, next: 106 }, // 105
        Op::Branch { test: 1, nonzero: 105, zero: 107 }, // 106
        Op::Const { dst: 0, value: 11, next: 108 }, // 107
        Op::Read { dst: 1, address: 0, next: 109 }, // 108
        Op::Branch { test: 1, nonzero: 110, zero: 79 }, // 109
        Op::Const { dst: 0, value: 12, next: 111 }, // 110
        Op::Read { dst: 1, address: 0, next: 112 }, // 111
        Op::Const { dst: 0, value: 13, next: 113 }, // 112
        Op::Write { address: 0, value: 1, next: 114 }, // 113
        Op::Const { dst: 1, value: 1, next: 115 }, // 114
        Op::Const { dst: 0, value: 14, next: 116 }, // 115
        Op::Write { address: 0, value: 1, next: 117 }, // 116
        Op::Const { dst: 0, value: 19, next: 118 }, // 117
        Op::Read { dst: 1, address: 0, next: 119 }, // 118
        Op::Branch { test: 1, nonzero: 62, zero: 79 }, // 119
    ],
    "relearn"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 1, value: 2, next: 34 }, // 33
        Op::Const { dst: 0, value: 16, next: 35 }, // 34
        Op::Write { address: 0, value: 1, next: 36 }, // 35
        Op::Const { dst: 0, value: 10, next: 37 }, // 36
        Op::Const { dst: 1, value: 1, next: 38 }, // 37
        Op::Const { dst: 2, value: 2, next: 39 }, // 38
        Op::Const { dst: 3, value: price, next: 40 }, // 39
        Op::TransferCompute { recipient: 2, amount: 3, next: 41 }, // 40
        Op::Write { address: 0, value: 1, next: 42 }, // 41
        Op::Read { dst: 1, address: 0, next: 43 }, // 42
        Op::Branch { test: 1, nonzero: 42, zero: 44 }, // 43
        Op::Const { dst: 0, value: 11, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 18, next: 47 }, // 46
        Op::Write { address: 0, value: 1, next: 48 }, // 47
        Op::Const { dst: 2, value: 2, next: 49 }, // 48
        Op::Const { dst: 0, value: 15, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 17, next: 52 }, // 51
        Op::Read { dst: 3, address: 0, next: 53 }, // 52
        Op::Branch { test: 2, nonzero: 54, zero: 58 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 55 }, // 54
        Op::Const { dst: 0, value: 1, next: 56 }, // 55
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 57 }, // 56
        Op::Branch { test: 2, nonzero: 54, zero: 58 }, // 57
        Op::Const { dst: 0, value: 18, next: 59 }, // 58
        Op::Read { dst: 2, address: 0, next: 60 }, // 59
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 61 }, // 60
        Op::Branch { test: 3, nonzero: 79, zero: 62 }, // 61
        Op::Const { dst: 0, value: 51, next: 63 }, // 62
        Op::Read { dst: 2, address: 0, next: 64 }, // 63
        Op::Const { dst: 0, value: 15, next: 65 }, // 64
        Op::Read { dst: 1, address: 0, next: 66 }, // 65
        Op::Const { dst: 0, value: 17, next: 67 }, // 66
        Op::Read { dst: 3, address: 0, next: 68 }, // 67
        Op::Branch { test: 2, nonzero: 69, zero: 73 }, // 68
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 70 }, // 69
        Op::Const { dst: 0, value: 1, next: 71 }, // 70
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 72 }, // 71
        Op::Branch { test: 2, nonzero: 69, zero: 73 }, // 72
        Op::Const { dst: 0, value: 12, next: 74 }, // 73
        Op::Write { address: 0, value: 1, next: 75 }, // 74
        Op::Const { dst: 1, value: 1, next: 76 }, // 75
        Op::Const { dst: 0, value: 19, next: 77 }, // 76
        Op::Write { address: 0, value: 1, next: 78 }, // 77
        Op::Const { dst: 3, value: 0, next: 98 }, // 78
        Op::Const { dst: 0, value: 51, next: 80 }, // 79
        Op::Read { dst: 1, address: 0, next: 81 }, // 80
        Op::Const { dst: 0, value: 16, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Const { dst: 0, value: 10, next: 84 }, // 83
        Op::Const { dst: 1, value: 1, next: 85 }, // 84
        Op::Const { dst: 2, value: 2, next: 86 }, // 85
        Op::Const { dst: 3, value: price, next: 87 }, // 86
        Op::TransferCompute { recipient: 2, amount: 3, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Read { dst: 1, address: 0, next: 90 }, // 89
        Op::Branch { test: 1, nonzero: 89, zero: 91 }, // 90
        Op::Const { dst: 0, value: 11, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 12, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 1, value: 0, next: 96 }, // 95
        Op::Const { dst: 0, value: 19, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 51, next: 99 }, // 98
        Op::Read { dst: 1, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 16, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 10, next: 103 }, // 102
        Op::Const { dst: 1, value: 2, next: 104 }, // 103
        Op::Write { address: 0, value: 1, next: 105 }, // 104
        Op::Read { dst: 1, address: 0, next: 106 }, // 105
        Op::Branch { test: 1, nonzero: 105, zero: 107 }, // 106
        Op::Const { dst: 0, value: 11, next: 108 }, // 107
        Op::Read { dst: 1, address: 0, next: 109 }, // 108
        Op::Branch { test: 1, nonzero: 110, zero: 79 }, // 109
        Op::Const { dst: 0, value: 12, next: 111 }, // 110
        Op::Read { dst: 1, address: 0, next: 112 }, // 111
        Op::Const { dst: 0, value: 13, next: 113 }, // 112
        Op::Write { address: 0, value: 1, next: 114 }, // 113
        Op::Const { dst: 1, value: 1, next: 115 }, // 114
        Op::Const { dst: 0, value: 14, next: 116 }, // 115
        Op::Write { address: 0, value: 1, next: 117 }, // 116
        Op::Const { dst: 3, value: 0, next: 0 }, // 117
    ],
    "table_drop"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 12, next: 47 }, // 46
        Op::Write { address: 0, value: 1, next: 48 }, // 47
        Op::Const { dst: 1, value: 1, next: 49 }, // 48
        Op::Const { dst: 0, value: 19, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Const { dst: 3, value: 0, next: 71 }, // 51
        Op::Const { dst: 0, value: 51, next: 53 }, // 52
        Op::Read { dst: 1, address: 0, next: 54 }, // 53
        Op::Const { dst: 0, value: 16, next: 55 }, // 54
        Op::Write { address: 0, value: 1, next: 56 }, // 55
        Op::Const { dst: 0, value: 10, next: 57 }, // 56
        Op::Const { dst: 1, value: 1, next: 58 }, // 57
        Op::Const { dst: 2, value: 2, next: 59 }, // 58
        Op::Const { dst: 3, value: price, next: 60 }, // 59
        Op::TransferCompute { recipient: 2, amount: 3, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Branch { test: 1, nonzero: 62, zero: 64 }, // 63
        Op::Const { dst: 0, value: 11, next: 65 }, // 64
        Op::Read { dst: 1, address: 0, next: 66 }, // 65
        Op::Const { dst: 0, value: 12, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Const { dst: 1, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 19, next: 70 }, // 69
        Op::Write { address: 0, value: 1, next: 71 }, // 70
        Op::Const { dst: 0, value: 51, next: 72 }, // 71
        Op::Read { dst: 1, address: 0, next: 73 }, // 72
        Op::Const { dst: 0, value: 16, next: 74 }, // 73
        Op::Write { address: 0, value: 1, next: 75 }, // 74
        Op::Const { dst: 0, value: 10, next: 76 }, // 75
        Op::Const { dst: 1, value: 2, next: 77 }, // 76
        Op::Write { address: 0, value: 1, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Branch { test: 1, nonzero: 78, zero: 80 }, // 79
        Op::Const { dst: 0, value: 11, next: 81 }, // 80
        Op::Read { dst: 1, address: 0, next: 82 }, // 81
        Op::Branch { test: 1, nonzero: 83, zero: 52 }, // 82
        Op::Const { dst: 0, value: 12, next: 84 }, // 83
        Op::Read { dst: 1, address: 0, next: 85 }, // 84
        Op::Const { dst: 0, value: 13, next: 86 }, // 85
        Op::Write { address: 0, value: 1, next: 87 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 14, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 19, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Branch { test: 1, nonzero: 41, zero: 52 }, // 92
    ],
    "table_repair"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 12, next: 47 }, // 46
        Op::Write { address: 0, value: 1, next: 48 }, // 47
        Op::Const { dst: 1, value: 1, next: 49 }, // 48
        Op::Const { dst: 0, value: 19, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Const { dst: 3, value: 0, next: 77 }, // 51
        Op::Const { dst: 0, value: 51, next: 53 }, // 52
        Op::Read { dst: 1, address: 0, next: 54 }, // 53
        Op::Const { dst: 0, value: 16, next: 55 }, // 54
        Op::Write { address: 0, value: 1, next: 56 }, // 55
        Op::Const { dst: 0, value: 10, next: 57 }, // 56
        Op::Const { dst: 1, value: 1, next: 58 }, // 57
        Op::Const { dst: 2, value: 2, next: 59 }, // 58
        Op::Const { dst: 3, value: price, next: 60 }, // 59
        Op::TransferCompute { recipient: 2, amount: 3, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Branch { test: 1, nonzero: 62, zero: 64 }, // 63
        Op::Const { dst: 0, value: 11, next: 65 }, // 64
        Op::Read { dst: 1, address: 0, next: 66 }, // 65
        Op::Const { dst: 0, value: 51, next: 67 }, // 66
        Op::Read { dst: 2, address: 0, next: 68 }, // 67
        Op::Const { dst: 0, value: 100, next: 69 }, // 68
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 70 }, // 69
        Op::Read { dst: 2, address: 0, next: 71 }, // 70
        Op::Write { address: 0, value: 1, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 1, value: 1, next: 75 }, // 74
        Op::Const { dst: 0, value: 19, next: 76 }, // 75
        Op::Write { address: 0, value: 1, next: 77 }, // 76
        Op::Const { dst: 0, value: 51, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 16, next: 80 }, // 79
        Op::Write { address: 0, value: 1, next: 81 }, // 80
        Op::Const { dst: 0, value: 10, next: 82 }, // 81
        Op::Const { dst: 1, value: 2, next: 83 }, // 82
        Op::Write { address: 0, value: 1, next: 84 }, // 83
        Op::Read { dst: 1, address: 0, next: 85 }, // 84
        Op::Branch { test: 1, nonzero: 84, zero: 86 }, // 85
        Op::Const { dst: 0, value: 11, next: 87 }, // 86
        Op::Read { dst: 1, address: 0, next: 88 }, // 87
        Op::Branch { test: 1, nonzero: 89, zero: 52 }, // 88
        Op::Const { dst: 0, value: 12, next: 90 }, // 89
        Op::Read { dst: 1, address: 0, next: 91 }, // 90
        Op::Const { dst: 0, value: 13, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 1, value: 1, next: 94 }, // 93
        Op::Const { dst: 0, value: 14, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 19, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Branch { test: 1, nonzero: 41, zero: 52 }, // 98
    ],
    "table_off"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 12, next: 47 }, // 46
        Op::Write { address: 0, value: 1, next: 48 }, // 47
        Op::Const { dst: 1, value: 1, next: 49 }, // 48
        Op::Const { dst: 0, value: 19, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Const { dst: 3, value: 0, next: 77 }, // 51
        Op::Const { dst: 0, value: 51, next: 53 }, // 52
        Op::Read { dst: 1, address: 0, next: 54 }, // 53
        Op::Const { dst: 0, value: 16, next: 55 }, // 54
        Op::Write { address: 0, value: 1, next: 56 }, // 55
        Op::Const { dst: 0, value: 10, next: 57 }, // 56
        Op::Const { dst: 1, value: 1, next: 58 }, // 57
        Op::Const { dst: 2, value: 2, next: 59 }, // 58
        Op::Const { dst: 3, value: price, next: 60 }, // 59
        Op::TransferCompute { recipient: 2, amount: 3, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Branch { test: 1, nonzero: 62, zero: 64 }, // 63
        Op::Const { dst: 0, value: 11, next: 65 }, // 64
        Op::Read { dst: 1, address: 0, next: 66 }, // 65
        Op::Const { dst: 0, value: 51, next: 67 }, // 66
        Op::Read { dst: 2, address: 0, next: 68 }, // 67
        Op::Const { dst: 0, value: 100, next: 69 }, // 68
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 70 }, // 69
        Op::Read { dst: 2, address: 0, next: 71 }, // 70
        Op::Write { address: 0, value: 2, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 1, value: 1, next: 75 }, // 74
        Op::Const { dst: 0, value: 19, next: 76 }, // 75
        Op::Write { address: 0, value: 1, next: 77 }, // 76
        Op::Const { dst: 0, value: 51, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 16, next: 80 }, // 79
        Op::Write { address: 0, value: 1, next: 81 }, // 80
        Op::Const { dst: 0, value: 10, next: 82 }, // 81
        Op::Const { dst: 1, value: 2, next: 83 }, // 82
        Op::Write { address: 0, value: 1, next: 84 }, // 83
        Op::Read { dst: 1, address: 0, next: 85 }, // 84
        Op::Branch { test: 1, nonzero: 84, zero: 86 }, // 85
        Op::Const { dst: 0, value: 11, next: 87 }, // 86
        Op::Read { dst: 1, address: 0, next: 88 }, // 87
        Op::Branch { test: 1, nonzero: 89, zero: 52 }, // 88
        Op::Const { dst: 0, value: 12, next: 90 }, // 89
        Op::Read { dst: 1, address: 0, next: 91 }, // 90
        Op::Const { dst: 0, value: 13, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 1, value: 1, next: 94 }, // 93
        Op::Const { dst: 0, value: 14, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 19, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Branch { test: 1, nonzero: 41, zero: 52 }, // 98
    ],
    "lazy"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 0, value: 51, next: 34 }, // 33
        Op::Read { dst: 2, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 200, next: 36 }, // 35
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 37 }, // 36
        Op::Read { dst: 1, address: 0, next: 38 }, // 37
        Op::Branch { test: 1, nonzero: 39, zero: 45 }, // 38
        Op::Const { dst: 0, value: 51, next: 40 }, // 39
        Op::Read { dst: 2, address: 0, next: 41 }, // 40
        Op::Const { dst: 0, value: 100, next: 42 }, // 41
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 43 }, // 42
        Op::Read { dst: 1, address: 0, next: 44 }, // 43
        Op::Const { dst: 3, value: 0, next: 70 }, // 44
        Op::Const { dst: 0, value: 51, next: 46 }, // 45
        Op::Read { dst: 2, address: 0, next: 47 }, // 46
        Op::Const { dst: 0, value: 15, next: 48 }, // 47
        Op::Read { dst: 1, address: 0, next: 49 }, // 48
        Op::Const { dst: 0, value: 17, next: 50 }, // 49
        Op::Read { dst: 3, address: 0, next: 51 }, // 50
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 52 }, // 51
        Op::Const { dst: 0, value: 1, next: 53 }, // 52
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 54 }, // 53
        Op::Branch { test: 2, nonzero: 51, zero: 55 }, // 54
        Op::Const { dst: 0, value: 51, next: 56 }, // 55
        Op::Read { dst: 2, address: 0, next: 57 }, // 56
        Op::Const { dst: 0, value: 100, next: 58 }, // 57
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 59 }, // 58
        Op::Write { address: 0, value: 1, next: 60 }, // 59
        Op::Const { dst: 0, value: 12, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 51, next: 63 }, // 62
        Op::Read { dst: 2, address: 0, next: 64 }, // 63
        Op::Const { dst: 0, value: 200, next: 65 }, // 64
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 66 }, // 65
        Op::Const { dst: 1, value: 1, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Const { dst: 0, value: 12, next: 69 }, // 68
        Op::Read { dst: 1, address: 0, next: 70 }, // 69
        Op::Const { dst: 0, value: 12, next: 71 }, // 70
        Op::Write { address: 0, value: 1, next: 72 }, // 71
        Op::Const { dst: 3, value: 0, next: 95 }, // 72
        Op::Const { dst: 0, value: 51, next: 74 }, // 73
        Op::Read { dst: 1, address: 0, next: 75 }, // 74
        Op::Const { dst: 0, value: 16, next: 76 }, // 75
        Op::Write { address: 0, value: 1, next: 77 }, // 76
        Op::Const { dst: 0, value: 10, next: 78 }, // 77
        Op::Const { dst: 1, value: 1, next: 79 }, // 78
        Op::Const { dst: 2, value: 2, next: 80 }, // 79
        Op::Const { dst: 3, value: price, next: 81 }, // 80
        Op::TransferCompute { recipient: 2, amount: 3, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Read { dst: 1, address: 0, next: 84 }, // 83
        Op::Branch { test: 1, nonzero: 83, zero: 85 }, // 84
        Op::Const { dst: 0, value: 11, next: 86 }, // 85
        Op::Read { dst: 1, address: 0, next: 87 }, // 86
        Op::Const { dst: 0, value: 51, next: 88 }, // 87
        Op::Read { dst: 2, address: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 100, next: 90 }, // 89
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 91 }, // 90
        Op::Read { dst: 2, address: 0, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 0, value: 12, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 0, value: 51, next: 96 }, // 95
        Op::Read { dst: 1, address: 0, next: 97 }, // 96
        Op::Const { dst: 0, value: 16, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 10, next: 100 }, // 99
        Op::Const { dst: 1, value: 2, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Read { dst: 1, address: 0, next: 103 }, // 102
        Op::Branch { test: 1, nonzero: 102, zero: 104 }, // 103
        Op::Const { dst: 0, value: 11, next: 105 }, // 104
        Op::Read { dst: 1, address: 0, next: 106 }, // 105
        Op::Branch { test: 1, nonzero: 107, zero: 73 }, // 106
        Op::Const { dst: 0, value: 12, next: 108 }, // 107
        Op::Read { dst: 1, address: 0, next: 109 }, // 108
        Op::Const { dst: 0, value: 13, next: 110 }, // 109
        Op::Write { address: 0, value: 1, next: 111 }, // 110
        Op::Const { dst: 1, value: 1, next: 112 }, // 111
        Op::Const { dst: 0, value: 14, next: 113 }, // 112
        Op::Write { address: 0, value: 1, next: 114 }, // 113
        Op::Const { dst: 3, value: 0, next: 33 }, // 114
    ],
    "lazy_off"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 0, value: 51, next: 34 }, // 33
        Op::Read { dst: 2, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 200, next: 36 }, // 35
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 37 }, // 36
        Op::Read { dst: 1, address: 0, next: 38 }, // 37
        Op::Branch { test: 1, nonzero: 39, zero: 45 }, // 38
        Op::Const { dst: 0, value: 51, next: 40 }, // 39
        Op::Read { dst: 2, address: 0, next: 41 }, // 40
        Op::Const { dst: 0, value: 100, next: 42 }, // 41
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 43 }, // 42
        Op::Read { dst: 1, address: 0, next: 44 }, // 43
        Op::Const { dst: 3, value: 0, next: 70 }, // 44
        Op::Const { dst: 0, value: 51, next: 46 }, // 45
        Op::Read { dst: 2, address: 0, next: 47 }, // 46
        Op::Const { dst: 0, value: 15, next: 48 }, // 47
        Op::Read { dst: 1, address: 0, next: 49 }, // 48
        Op::Const { dst: 0, value: 17, next: 50 }, // 49
        Op::Read { dst: 3, address: 0, next: 51 }, // 50
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 52 }, // 51
        Op::Const { dst: 0, value: 1, next: 53 }, // 52
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 54 }, // 53
        Op::Branch { test: 2, nonzero: 51, zero: 55 }, // 54
        Op::Const { dst: 0, value: 51, next: 56 }, // 55
        Op::Read { dst: 2, address: 0, next: 57 }, // 56
        Op::Const { dst: 0, value: 100, next: 58 }, // 57
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 59 }, // 58
        Op::Write { address: 0, value: 1, next: 60 }, // 59
        Op::Const { dst: 0, value: 12, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 51, next: 63 }, // 62
        Op::Read { dst: 2, address: 0, next: 64 }, // 63
        Op::Const { dst: 0, value: 200, next: 65 }, // 64
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 66 }, // 65
        Op::Const { dst: 1, value: 1, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Const { dst: 0, value: 12, next: 69 }, // 68
        Op::Read { dst: 1, address: 0, next: 70 }, // 69
        Op::Const { dst: 0, value: 12, next: 71 }, // 70
        Op::Write { address: 0, value: 1, next: 72 }, // 71
        Op::Const { dst: 3, value: 0, next: 95 }, // 72
        Op::Const { dst: 0, value: 51, next: 74 }, // 73
        Op::Read { dst: 1, address: 0, next: 75 }, // 74
        Op::Const { dst: 0, value: 16, next: 76 }, // 75
        Op::Write { address: 0, value: 1, next: 77 }, // 76
        Op::Const { dst: 0, value: 10, next: 78 }, // 77
        Op::Const { dst: 1, value: 1, next: 79 }, // 78
        Op::Const { dst: 2, value: 2, next: 80 }, // 79
        Op::Const { dst: 3, value: price, next: 81 }, // 80
        Op::TransferCompute { recipient: 2, amount: 3, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Read { dst: 1, address: 0, next: 84 }, // 83
        Op::Branch { test: 1, nonzero: 83, zero: 85 }, // 84
        Op::Const { dst: 0, value: 11, next: 86 }, // 85
        Op::Read { dst: 1, address: 0, next: 87 }, // 86
        Op::Const { dst: 0, value: 51, next: 88 }, // 87
        Op::Read { dst: 2, address: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 100, next: 90 }, // 89
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 91 }, // 90
        Op::Read { dst: 2, address: 0, next: 92 }, // 91
        Op::Write { address: 0, value: 2, next: 93 }, // 92
        Op::Const { dst: 0, value: 12, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 0, value: 51, next: 96 }, // 95
        Op::Read { dst: 1, address: 0, next: 97 }, // 96
        Op::Const { dst: 0, value: 16, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 10, next: 100 }, // 99
        Op::Const { dst: 1, value: 2, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Read { dst: 1, address: 0, next: 103 }, // 102
        Op::Branch { test: 1, nonzero: 102, zero: 104 }, // 103
        Op::Const { dst: 0, value: 11, next: 105 }, // 104
        Op::Read { dst: 1, address: 0, next: 106 }, // 105
        Op::Branch { test: 1, nonzero: 107, zero: 73 }, // 106
        Op::Const { dst: 0, value: 12, next: 108 }, // 107
        Op::Read { dst: 1, address: 0, next: 109 }, // 108
        Op::Const { dst: 0, value: 13, next: 110 }, // 109
        Op::Write { address: 0, value: 1, next: 111 }, // 110
        Op::Const { dst: 1, value: 1, next: 112 }, // 111
        Op::Const { dst: 0, value: 14, next: 113 }, // 112
        Op::Write { address: 0, value: 1, next: 114 }, // 113
        Op::Const { dst: 3, value: 0, next: 33 }, // 114
    ],
    "memo"=>vec![
        Op::Const { dst: 0, value: 51, next: 1 }, // 0
        Op::Read { dst: 2, address: 0, next: 2 }, // 1
        Op::Const { dst: 0, value: 200, next: 3 }, // 2
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 4 }, // 3
        Op::Read { dst: 1, address: 0, next: 5 }, // 4
        Op::Branch { test: 1, nonzero: 6, zero: 12 }, // 5
        Op::Const { dst: 0, value: 51, next: 7 }, // 6
        Op::Read { dst: 2, address: 0, next: 8 }, // 7
        Op::Const { dst: 0, value: 100, next: 9 }, // 8
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 10 }, // 9
        Op::Read { dst: 1, address: 0, next: 11 }, // 10
        Op::Const { dst: 3, value: 0, next: 42 }, // 11
        Op::Const { dst: 0, value: 51, next: 13 }, // 12
        Op::Read { dst: 1, address: 0, next: 14 }, // 13
        Op::Const { dst: 0, value: 16, next: 15 }, // 14
        Op::Write { address: 0, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 10, next: 17 }, // 16
        Op::Const { dst: 1, value: 1, next: 18 }, // 17
        Op::Const { dst: 2, value: 2, next: 19 }, // 18
        Op::Const { dst: 3, value: price, next: 20 }, // 19
        Op::TransferCompute { recipient: 2, amount: 3, next: 21 }, // 20
        Op::Write { address: 0, value: 1, next: 22 }, // 21
        Op::Read { dst: 1, address: 0, next: 23 }, // 22
        Op::Branch { test: 1, nonzero: 22, zero: 24 }, // 23
        Op::Const { dst: 0, value: 11, next: 25 }, // 24
        Op::Read { dst: 1, address: 0, next: 26 }, // 25
        Op::Const { dst: 3, value: 0, next: 27 }, // 26
        Op::Const { dst: 0, value: 51, next: 28 }, // 27
        Op::Read { dst: 2, address: 0, next: 29 }, // 28
        Op::Const { dst: 0, value: 100, next: 30 }, // 29
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 31 }, // 30
        Op::Write { address: 0, value: 1, next: 32 }, // 31
        Op::Const { dst: 0, value: 12, next: 33 }, // 32
        Op::Write { address: 0, value: 1, next: 34 }, // 33
        Op::Const { dst: 0, value: 51, next: 35 }, // 34
        Op::Read { dst: 2, address: 0, next: 36 }, // 35
        Op::Const { dst: 0, value: 200, next: 37 }, // 36
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 38 }, // 37
        Op::Const { dst: 1, value: 1, next: 39 }, // 38
        Op::Write { address: 0, value: 1, next: 40 }, // 39
        Op::Const { dst: 0, value: 12, next: 41 }, // 40
        Op::Read { dst: 1, address: 0, next: 42 }, // 41
        Op::Const { dst: 0, value: 12, next: 43 }, // 42
        Op::Write { address: 0, value: 1, next: 44 }, // 43
        Op::Const { dst: 3, value: 0, next: 67 }, // 44
        Op::Const { dst: 0, value: 51, next: 46 }, // 45
        Op::Read { dst: 1, address: 0, next: 47 }, // 46
        Op::Const { dst: 0, value: 16, next: 48 }, // 47
        Op::Write { address: 0, value: 1, next: 49 }, // 48
        Op::Const { dst: 0, value: 10, next: 50 }, // 49
        Op::Const { dst: 1, value: 1, next: 51 }, // 50
        Op::Const { dst: 2, value: 2, next: 52 }, // 51
        Op::Const { dst: 3, value: price, next: 53 }, // 52
        Op::TransferCompute { recipient: 2, amount: 3, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Read { dst: 1, address: 0, next: 56 }, // 55
        Op::Branch { test: 1, nonzero: 55, zero: 57 }, // 56
        Op::Const { dst: 0, value: 11, next: 58 }, // 57
        Op::Read { dst: 1, address: 0, next: 59 }, // 58
        Op::Const { dst: 0, value: 51, next: 60 }, // 59
        Op::Read { dst: 2, address: 0, next: 61 }, // 60
        Op::Const { dst: 0, value: 100, next: 62 }, // 61
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 63 }, // 62
        Op::Read { dst: 2, address: 0, next: 64 }, // 63
        Op::Write { address: 0, value: 1, next: 65 }, // 64
        Op::Const { dst: 0, value: 12, next: 66 }, // 65
        Op::Write { address: 0, value: 1, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 16, next: 70 }, // 69
        Op::Write { address: 0, value: 1, next: 71 }, // 70
        Op::Const { dst: 0, value: 10, next: 72 }, // 71
        Op::Const { dst: 1, value: 2, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Read { dst: 1, address: 0, next: 75 }, // 74
        Op::Branch { test: 1, nonzero: 74, zero: 76 }, // 75
        Op::Const { dst: 0, value: 11, next: 77 }, // 76
        Op::Read { dst: 1, address: 0, next: 78 }, // 77
        Op::Branch { test: 1, nonzero: 79, zero: 45 }, // 78
        Op::Const { dst: 0, value: 12, next: 80 }, // 79
        Op::Read { dst: 1, address: 0, next: 81 }, // 80
        Op::Const { dst: 0, value: 13, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Const { dst: 1, value: 1, next: 84 }, // 83
        Op::Const { dst: 0, value: 14, next: 85 }, // 84
        Op::Write { address: 0, value: 1, next: 86 }, // 85
        Op::Const { dst: 3, value: 0, next: 0 }, // 86
    ],
    "bank2"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 1, value: 100, next: 34 }, // 33
        Op::Const { dst: 0, value: 20, next: 35 }, // 34
        Op::Write { address: 0, value: 1, next: 36 }, // 35
        Op::Const { dst: 0, value: 51, next: 37 }, // 36
        Op::Read { dst: 2, address: 0, next: 38 }, // 37
        Op::Const { dst: 0, value: 100, next: 39 }, // 38
        Op::Read { dst: 1, address: 0, next: 40 }, // 39
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 41 }, // 40
        Op::Branch { test: 3, nonzero: 42, zero: 46 }, // 41
        Op::Const { dst: 0, value: 102, next: 43 }, // 42
        Op::Read { dst: 1, address: 0, next: 44 }, // 43
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 45 }, // 44
        Op::Branch { test: 3, nonzero: 57, zero: 46 }, // 45
        Op::Add { dst: 1, lhs: 0, rhs: 0, next: 47 }, // 46
        Op::Const { dst: 3, value: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 0, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 19, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Const { dst: 0, value: 19, next: 52 }, // 51
        Op::Read { dst: 0, address: 0, next: 53 }, // 52
        Op::Const { dst: 3, value: 1, next: 54 }, // 53
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 55 }, // 54
        Op::Read { dst: 1, address: 0, next: 56 }, // 55
        Op::Const { dst: 3, value: 0, next: 91 }, // 56
        Op::Const { dst: 0, value: 20, next: 58 }, // 57
        Op::Read { dst: 1, address: 0, next: 59 }, // 58
        Op::Const { dst: 0, value: 19, next: 60 }, // 59
        Op::Write { address: 0, value: 1, next: 61 }, // 60
        Op::Const { dst: 0, value: 51, next: 62 }, // 61
        Op::Read { dst: 2, address: 0, next: 63 }, // 62
        Op::Const { dst: 0, value: 19, next: 64 }, // 63
        Op::Read { dst: 0, address: 0, next: 65 }, // 64
        Op::Write { address: 0, value: 2, next: 66 }, // 65
        Op::Const { dst: 0, value: 19, next: 67 }, // 66
        Op::Read { dst: 1, address: 0, next: 68 }, // 67
        Op::Const { dst: 3, value: 2, next: 69 }, // 68
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 70 }, // 69
        Op::Const { dst: 3, value: 104, next: 71 }, // 70
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 72 }, // 71
        Op::Branch { test: 3, nonzero: 74, zero: 73 }, // 72
        Op::Const { dst: 1, value: 100, next: 74 }, // 73
        Op::Const { dst: 0, value: 20, next: 75 }, // 74
        Op::Write { address: 0, value: 1, next: 76 }, // 75
        Op::Const { dst: 0, value: 51, next: 77 }, // 76
        Op::Read { dst: 2, address: 0, next: 78 }, // 77
        Op::Const { dst: 0, value: 15, next: 79 }, // 78
        Op::Read { dst: 1, address: 0, next: 80 }, // 79
        Op::Const { dst: 0, value: 17, next: 81 }, // 80
        Op::Read { dst: 3, address: 0, next: 82 }, // 81
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 83 }, // 82
        Op::Const { dst: 0, value: 1, next: 84 }, // 83
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 85 }, // 84
        Op::Branch { test: 2, nonzero: 82, zero: 86 }, // 85
        Op::Const { dst: 0, value: 19, next: 87 }, // 86
        Op::Read { dst: 0, address: 0, next: 88 }, // 87
        Op::Const { dst: 3, value: 1, next: 89 }, // 88
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 0, value: 12, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 3, value: 0, next: 116 }, // 93
        Op::Const { dst: 0, value: 51, next: 95 }, // 94
        Op::Read { dst: 1, address: 0, next: 96 }, // 95
        Op::Const { dst: 0, value: 16, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 10, next: 99 }, // 98
        Op::Const { dst: 1, value: 1, next: 100 }, // 99
        Op::Const { dst: 2, value: 2, next: 101 }, // 100
        Op::Const { dst: 3, value: price, next: 102 }, // 101
        Op::TransferCompute { recipient: 2, amount: 3, next: 103 }, // 102
        Op::Write { address: 0, value: 1, next: 104 }, // 103
        Op::Read { dst: 1, address: 0, next: 105 }, // 104
        Op::Branch { test: 1, nonzero: 104, zero: 106 }, // 105
        Op::Const { dst: 0, value: 11, next: 107 }, // 106
        Op::Read { dst: 1, address: 0, next: 108 }, // 107
        Op::Const { dst: 0, value: 19, next: 109 }, // 108
        Op::Read { dst: 0, address: 0, next: 110 }, // 109
        Op::Const { dst: 3, value: 1, next: 111 }, // 110
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 112 }, // 111
        Op::Read { dst: 2, address: 0, next: 113 }, // 112
        Op::Write { address: 0, value: 1, next: 114 }, // 113
        Op::Const { dst: 0, value: 12, next: 115 }, // 114
        Op::Write { address: 0, value: 1, next: 116 }, // 115
        Op::Const { dst: 0, value: 51, next: 117 }, // 116
        Op::Read { dst: 1, address: 0, next: 118 }, // 117
        Op::Const { dst: 0, value: 16, next: 119 }, // 118
        Op::Write { address: 0, value: 1, next: 120 }, // 119
        Op::Const { dst: 0, value: 10, next: 121 }, // 120
        Op::Const { dst: 1, value: 2, next: 122 }, // 121
        Op::Write { address: 0, value: 1, next: 123 }, // 122
        Op::Read { dst: 1, address: 0, next: 124 }, // 123
        Op::Branch { test: 1, nonzero: 123, zero: 125 }, // 124
        Op::Const { dst: 0, value: 11, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Branch { test: 1, nonzero: 128, zero: 94 }, // 127
        Op::Const { dst: 0, value: 12, next: 129 }, // 128
        Op::Read { dst: 1, address: 0, next: 130 }, // 129
        Op::Const { dst: 0, value: 13, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 1, value: 1, next: 133 }, // 132
        Op::Const { dst: 0, value: 14, next: 134 }, // 133
        Op::Write { address: 0, value: 1, next: 135 }, // 134
        Op::Const { dst: 3, value: 0, next: 36 }, // 135
    ],
    "bank4"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 1, value: 100, next: 34 }, // 33
        Op::Const { dst: 0, value: 20, next: 35 }, // 34
        Op::Write { address: 0, value: 1, next: 36 }, // 35
        Op::Const { dst: 0, value: 51, next: 37 }, // 36
        Op::Read { dst: 2, address: 0, next: 38 }, // 37
        Op::Const { dst: 0, value: 100, next: 39 }, // 38
        Op::Read { dst: 1, address: 0, next: 40 }, // 39
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 41 }, // 40
        Op::Branch { test: 3, nonzero: 42, zero: 54 }, // 41
        Op::Const { dst: 0, value: 102, next: 43 }, // 42
        Op::Read { dst: 1, address: 0, next: 44 }, // 43
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 45 }, // 44
        Op::Branch { test: 3, nonzero: 46, zero: 54 }, // 45
        Op::Const { dst: 0, value: 104, next: 47 }, // 46
        Op::Read { dst: 1, address: 0, next: 48 }, // 47
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 49 }, // 48
        Op::Branch { test: 3, nonzero: 50, zero: 54 }, // 49
        Op::Const { dst: 0, value: 106, next: 51 }, // 50
        Op::Read { dst: 1, address: 0, next: 52 }, // 51
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 53 }, // 52
        Op::Branch { test: 3, nonzero: 65, zero: 54 }, // 53
        Op::Add { dst: 1, lhs: 0, rhs: 0, next: 55 }, // 54
        Op::Const { dst: 3, value: 0, next: 56 }, // 55
        Op::Add { dst: 1, lhs: 0, rhs: 3, next: 57 }, // 56
        Op::Const { dst: 0, value: 19, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Const { dst: 0, value: 19, next: 60 }, // 59
        Op::Read { dst: 0, address: 0, next: 61 }, // 60
        Op::Const { dst: 3, value: 1, next: 62 }, // 61
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 63 }, // 62
        Op::Read { dst: 1, address: 0, next: 64 }, // 63
        Op::Const { dst: 3, value: 0, next: 99 }, // 64
        Op::Const { dst: 0, value: 20, next: 66 }, // 65
        Op::Read { dst: 1, address: 0, next: 67 }, // 66
        Op::Const { dst: 0, value: 19, next: 68 }, // 67
        Op::Write { address: 0, value: 1, next: 69 }, // 68
        Op::Const { dst: 0, value: 51, next: 70 }, // 69
        Op::Read { dst: 2, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 19, next: 72 }, // 71
        Op::Read { dst: 0, address: 0, next: 73 }, // 72
        Op::Write { address: 0, value: 2, next: 74 }, // 73
        Op::Const { dst: 0, value: 19, next: 75 }, // 74
        Op::Read { dst: 1, address: 0, next: 76 }, // 75
        Op::Const { dst: 3, value: 2, next: 77 }, // 76
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 78 }, // 77
        Op::Const { dst: 3, value: 108, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 82, zero: 81 }, // 80
        Op::Const { dst: 1, value: 100, next: 82 }, // 81
        Op::Const { dst: 0, value: 20, next: 83 }, // 82
        Op::Write { address: 0, value: 1, next: 84 }, // 83
        Op::Const { dst: 0, value: 51, next: 85 }, // 84
        Op::Read { dst: 2, address: 0, next: 86 }, // 85
        Op::Const { dst: 0, value: 15, next: 87 }, // 86
        Op::Read { dst: 1, address: 0, next: 88 }, // 87
        Op::Const { dst: 0, value: 17, next: 89 }, // 88
        Op::Read { dst: 3, address: 0, next: 90 }, // 89
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 91 }, // 90
        Op::Const { dst: 0, value: 1, next: 92 }, // 91
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 93 }, // 92
        Op::Branch { test: 2, nonzero: 90, zero: 94 }, // 93
        Op::Const { dst: 0, value: 19, next: 95 }, // 94
        Op::Read { dst: 0, address: 0, next: 96 }, // 95
        Op::Const { dst: 3, value: 1, next: 97 }, // 96
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 12, next: 100 }, // 99
        Op::Write { address: 0, value: 1, next: 101 }, // 100
        Op::Const { dst: 3, value: 0, next: 124 }, // 101
        Op::Const { dst: 0, value: 51, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 16, next: 105 }, // 104
        Op::Write { address: 0, value: 1, next: 106 }, // 105
        Op::Const { dst: 0, value: 10, next: 107 }, // 106
        Op::Const { dst: 1, value: 1, next: 108 }, // 107
        Op::Const { dst: 2, value: 2, next: 109 }, // 108
        Op::Const { dst: 3, value: price, next: 110 }, // 109
        Op::TransferCompute { recipient: 2, amount: 3, next: 111 }, // 110
        Op::Write { address: 0, value: 1, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Branch { test: 1, nonzero: 112, zero: 114 }, // 113
        Op::Const { dst: 0, value: 11, next: 115 }, // 114
        Op::Read { dst: 1, address: 0, next: 116 }, // 115
        Op::Const { dst: 0, value: 19, next: 117 }, // 116
        Op::Read { dst: 0, address: 0, next: 118 }, // 117
        Op::Const { dst: 3, value: 1, next: 119 }, // 118
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Read { dst: 2, address: 0, next: 121 }, // 120
        Op::Write { address: 0, value: 1, next: 122 }, // 121
        Op::Const { dst: 0, value: 12, next: 123 }, // 122
        Op::Write { address: 0, value: 1, next: 124 }, // 123
        Op::Const { dst: 0, value: 51, next: 125 }, // 124
        Op::Read { dst: 1, address: 0, next: 126 }, // 125
        Op::Const { dst: 0, value: 16, next: 127 }, // 126
        Op::Write { address: 0, value: 1, next: 128 }, // 127
        Op::Const { dst: 0, value: 10, next: 129 }, // 128
        Op::Const { dst: 1, value: 2, next: 130 }, // 129
        Op::Write { address: 0, value: 1, next: 131 }, // 130
        Op::Read { dst: 1, address: 0, next: 132 }, // 131
        Op::Branch { test: 1, nonzero: 131, zero: 133 }, // 132
        Op::Const { dst: 0, value: 11, next: 134 }, // 133
        Op::Read { dst: 1, address: 0, next: 135 }, // 134
        Op::Branch { test: 1, nonzero: 136, zero: 102 }, // 135
        Op::Const { dst: 0, value: 12, next: 137 }, // 136
        Op::Read { dst: 1, address: 0, next: 138 }, // 137
        Op::Const { dst: 0, value: 13, next: 139 }, // 138
        Op::Write { address: 0, value: 1, next: 140 }, // 139
        Op::Const { dst: 1, value: 1, next: 141 }, // 140
        Op::Const { dst: 0, value: 14, next: 142 }, // 141
        Op::Write { address: 0, value: 1, next: 143 }, // 142
        Op::Const { dst: 3, value: 0, next: 36 }, // 143
    ],
    "diagnose"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 2, next: 33 }, // 32
        Op::Const { dst: 0, value: 15, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 3, value: 110, next: 38 }, // 37
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 39 }, // 38
        Op::Branch { test: 3, nonzero: 40, zero: 43 }, // 39
        Op::Const { dst: 3, value: 1, next: 41 }, // 40
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 42 }, // 41
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 36 }, // 42
        Op::Const { dst: 0, value: 51, next: 44 }, // 43
        Op::Read { dst: 2, address: 0, next: 45 }, // 44
        Op::Const { dst: 0, value: 100, next: 46 }, // 45
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 47 }, // 46
        Op::Read { dst: 1, address: 0, next: 48 }, // 47
        Op::Const { dst: 0, value: 12, next: 49 }, // 48
        Op::Write { address: 0, value: 1, next: 50 }, // 49
        Op::Const { dst: 3, value: 0, next: 164 }, // 50
        Op::Const { dst: 0, value: 51, next: 52 }, // 51
        Op::Read { dst: 1, address: 0, next: 53 }, // 52
        Op::Const { dst: 0, value: 16, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Const { dst: 0, value: 10, next: 56 }, // 55
        Op::Const { dst: 1, value: 1, next: 57 }, // 56
        Op::Const { dst: 2, value: 2, next: 58 }, // 57
        Op::Const { dst: 3, value: price, next: 59 }, // 58
        Op::TransferCompute { recipient: 2, amount: 3, next: 60 }, // 59
        Op::Write { address: 0, value: 1, next: 61 }, // 60
        Op::Read { dst: 1, address: 0, next: 62 }, // 61
        Op::Branch { test: 1, nonzero: 61, zero: 63 }, // 62
        Op::Const { dst: 0, value: 11, next: 64 }, // 63
        Op::Read { dst: 1, address: 0, next: 65 }, // 64
        Op::Const { dst: 0, value: 12, next: 66 }, // 65
        Op::Write { address: 0, value: 1, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 100, next: 70 }, // 69
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 71 }, // 70
        Op::Read { dst: 2, address: 0, next: 72 }, // 71
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 73 }, // 72
        Op::Const { dst: 0, value: 22, next: 74 }, // 73
        Op::Write { address: 0, value: 3, next: 75 }, // 74
        Op::Const { dst: 0, value: 21, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 51, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 81, zero: 87 }, // 80
        Op::Const { dst: 0, value: 20, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 22, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 96 }, // 86
        Op::Const { dst: 0, value: 51, next: 88 }, // 87
        Op::Read { dst: 1, address: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 0, value: 22, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 20, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 3, value: 0, next: 156 }, // 95
        Op::Const { dst: 1, value: 0, next: 97 }, // 96
        Op::Const { dst: 0, value: 21, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 20, next: 100 }, // 99
        Op::Write { address: 0, value: 1, next: 101 }, // 100
        Op::Const { dst: 1, value: 0, next: 102 }, // 101
        Op::Const { dst: 0, value: 16, next: 103 }, // 102
        Op::Write { address: 0, value: 1, next: 104 }, // 103
        Op::Const { dst: 0, value: 10, next: 105 }, // 104
        Op::Const { dst: 1, value: 1, next: 106 }, // 105
        Op::Const { dst: 2, value: 2, next: 107 }, // 106
        Op::Const { dst: 3, value: price, next: 108 }, // 107
        Op::TransferCompute { recipient: 2, amount: 3, next: 109 }, // 108
        Op::Write { address: 0, value: 1, next: 110 }, // 109
        Op::Read { dst: 1, address: 0, next: 111 }, // 110
        Op::Branch { test: 1, nonzero: 110, zero: 112 }, // 111
        Op::Const { dst: 0, value: 11, next: 113 }, // 112
        Op::Read { dst: 1, address: 0, next: 114 }, // 113
        Op::Const { dst: 0, value: 23, next: 115 }, // 114
        Op::Write { address: 0, value: 1, next: 116 }, // 115
        Op::Const { dst: 0, value: 100, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 119 }, // 118
        Op::Const { dst: 0, value: 22, next: 120 }, // 119
        Op::Read { dst: 2, address: 0, next: 121 }, // 120
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Branch { test: 3, nonzero: 156, zero: 123 }, // 122
        Op::Const { dst: 1, value: 1, next: 124 }, // 123
        Op::Const { dst: 0, value: 16, next: 125 }, // 124
        Op::Write { address: 0, value: 1, next: 126 }, // 125
        Op::Const { dst: 0, value: 10, next: 127 }, // 126
        Op::Const { dst: 1, value: 1, next: 128 }, // 127
        Op::Const { dst: 2, value: 2, next: 129 }, // 128
        Op::Const { dst: 3, value: price, next: 130 }, // 129
        Op::TransferCompute { recipient: 2, amount: 3, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Read { dst: 1, address: 0, next: 133 }, // 132
        Op::Branch { test: 1, nonzero: 132, zero: 134 }, // 133
        Op::Const { dst: 0, value: 11, next: 135 }, // 134
        Op::Read { dst: 1, address: 0, next: 136 }, // 135
        Op::Const { dst: 0, value: 101, next: 137 }, // 136
        Op::Read { dst: 2, address: 0, next: 138 }, // 137
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 139 }, // 138
        Op::Const { dst: 0, value: 22, next: 140 }, // 139
        Op::Read { dst: 2, address: 0, next: 141 }, // 140
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 142 }, // 141
        Op::Branch { test: 3, nonzero: 156, zero: 143 }, // 142
        Op::Const { dst: 0, value: 23, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 17, next: 146 }, // 145
        Op::Read { dst: 2, address: 0, next: 147 }, // 146
        Op::Const { dst: 0, value: 100, next: 148 }, // 147
        Op::Read { dst: 3, address: 0, next: 149 }, // 148
        Op::Write { address: 0, value: 1, next: 150 }, // 149
        Op::Const { dst: 3, value: 110, next: 151 }, // 150
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 152 }, // 151
        Op::Branch { test: 3, nonzero: 153, zero: 156 }, // 152
        Op::Const { dst: 3, value: 1, next: 154 }, // 153
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 155 }, // 154
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 148 }, // 155
        Op::Const { dst: 0, value: 12, next: 157 }, // 156
        Op::Read { dst: 1, address: 0, next: 158 }, // 157
        Op::Const { dst: 0, value: 51, next: 159 }, // 158
        Op::Read { dst: 2, address: 0, next: 160 }, // 159
        Op::Const { dst: 0, value: 100, next: 161 }, // 160
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 162 }, // 161
        Op::Write { address: 0, value: 1, next: 163 }, // 162
        Op::Const { dst: 3, value: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 51, next: 165 }, // 164
        Op::Read { dst: 1, address: 0, next: 166 }, // 165
        Op::Const { dst: 0, value: 16, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 0, value: 10, next: 169 }, // 168
        Op::Const { dst: 1, value: 2, next: 170 }, // 169
        Op::Write { address: 0, value: 1, next: 171 }, // 170
        Op::Read { dst: 1, address: 0, next: 172 }, // 171
        Op::Branch { test: 1, nonzero: 171, zero: 173 }, // 172
        Op::Const { dst: 0, value: 11, next: 174 }, // 173
        Op::Read { dst: 1, address: 0, next: 175 }, // 174
        Op::Branch { test: 1, nonzero: 176, zero: 51 }, // 175
        Op::Const { dst: 0, value: 12, next: 177 }, // 176
        Op::Read { dst: 1, address: 0, next: 178 }, // 177
        Op::Const { dst: 0, value: 13, next: 179 }, // 178
        Op::Write { address: 0, value: 1, next: 180 }, // 179
        Op::Const { dst: 1, value: 1, next: 181 }, // 180
        Op::Const { dst: 0, value: 14, next: 182 }, // 181
        Op::Write { address: 0, value: 1, next: 183 }, // 182
        Op::Const { dst: 3, value: 0, next: 43 }, // 183
    ],
    "diagnose_off"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 2, next: 33 }, // 32
        Op::Const { dst: 0, value: 15, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 3, value: 110, next: 38 }, // 37
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 39 }, // 38
        Op::Branch { test: 3, nonzero: 40, zero: 43 }, // 39
        Op::Const { dst: 3, value: 1, next: 41 }, // 40
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 42 }, // 41
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 36 }, // 42
        Op::Const { dst: 0, value: 51, next: 44 }, // 43
        Op::Read { dst: 2, address: 0, next: 45 }, // 44
        Op::Const { dst: 0, value: 100, next: 46 }, // 45
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 47 }, // 46
        Op::Read { dst: 1, address: 0, next: 48 }, // 47
        Op::Const { dst: 0, value: 12, next: 49 }, // 48
        Op::Write { address: 0, value: 1, next: 50 }, // 49
        Op::Const { dst: 3, value: 0, next: 164 }, // 50
        Op::Const { dst: 0, value: 51, next: 52 }, // 51
        Op::Read { dst: 1, address: 0, next: 53 }, // 52
        Op::Const { dst: 0, value: 16, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Const { dst: 0, value: 10, next: 56 }, // 55
        Op::Const { dst: 1, value: 1, next: 57 }, // 56
        Op::Const { dst: 2, value: 2, next: 58 }, // 57
        Op::Const { dst: 3, value: price, next: 59 }, // 58
        Op::TransferCompute { recipient: 2, amount: 3, next: 60 }, // 59
        Op::Write { address: 0, value: 1, next: 61 }, // 60
        Op::Read { dst: 1, address: 0, next: 62 }, // 61
        Op::Branch { test: 1, nonzero: 61, zero: 63 }, // 62
        Op::Const { dst: 0, value: 11, next: 64 }, // 63
        Op::Read { dst: 1, address: 0, next: 65 }, // 64
        Op::Const { dst: 0, value: 12, next: 66 }, // 65
        Op::Write { address: 0, value: 1, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 100, next: 70 }, // 69
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 71 }, // 70
        Op::Read { dst: 2, address: 0, next: 72 }, // 71
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 73 }, // 72
        Op::Const { dst: 0, value: 22, next: 74 }, // 73
        Op::Write { address: 0, value: 3, next: 75 }, // 74
        Op::Const { dst: 0, value: 21, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 51, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 81, zero: 87 }, // 80
        Op::Const { dst: 0, value: 20, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 22, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 96 }, // 86
        Op::Const { dst: 0, value: 51, next: 88 }, // 87
        Op::Read { dst: 1, address: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 0, value: 22, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 20, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 3, value: 0, next: 156 }, // 95
        Op::Const { dst: 1, value: 0, next: 97 }, // 96
        Op::Const { dst: 0, value: 21, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 20, next: 100 }, // 99
        Op::Write { address: 0, value: 1, next: 101 }, // 100
        Op::Const { dst: 1, value: 0, next: 102 }, // 101
        Op::Const { dst: 0, value: 16, next: 103 }, // 102
        Op::Write { address: 0, value: 1, next: 104 }, // 103
        Op::Const { dst: 0, value: 10, next: 105 }, // 104
        Op::Const { dst: 1, value: 1, next: 106 }, // 105
        Op::Const { dst: 2, value: 2, next: 107 }, // 106
        Op::Const { dst: 3, value: price, next: 108 }, // 107
        Op::TransferCompute { recipient: 2, amount: 3, next: 109 }, // 108
        Op::Write { address: 0, value: 1, next: 110 }, // 109
        Op::Read { dst: 1, address: 0, next: 111 }, // 110
        Op::Branch { test: 1, nonzero: 110, zero: 112 }, // 111
        Op::Const { dst: 0, value: 11, next: 113 }, // 112
        Op::Read { dst: 1, address: 0, next: 114 }, // 113
        Op::Const { dst: 0, value: 23, next: 115 }, // 114
        Op::Write { address: 0, value: 1, next: 116 }, // 115
        Op::Const { dst: 0, value: 100, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 119 }, // 118
        Op::Const { dst: 0, value: 22, next: 120 }, // 119
        Op::Read { dst: 2, address: 0, next: 121 }, // 120
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Branch { test: 3, nonzero: 156, zero: 123 }, // 122
        Op::Const { dst: 1, value: 1, next: 124 }, // 123
        Op::Const { dst: 0, value: 16, next: 125 }, // 124
        Op::Write { address: 0, value: 1, next: 126 }, // 125
        Op::Const { dst: 0, value: 10, next: 127 }, // 126
        Op::Const { dst: 1, value: 1, next: 128 }, // 127
        Op::Const { dst: 2, value: 2, next: 129 }, // 128
        Op::Const { dst: 3, value: price, next: 130 }, // 129
        Op::TransferCompute { recipient: 2, amount: 3, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Read { dst: 1, address: 0, next: 133 }, // 132
        Op::Branch { test: 1, nonzero: 132, zero: 134 }, // 133
        Op::Const { dst: 0, value: 11, next: 135 }, // 134
        Op::Read { dst: 1, address: 0, next: 136 }, // 135
        Op::Const { dst: 0, value: 101, next: 137 }, // 136
        Op::Read { dst: 2, address: 0, next: 138 }, // 137
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 139 }, // 138
        Op::Const { dst: 0, value: 22, next: 140 }, // 139
        Op::Read { dst: 2, address: 0, next: 141 }, // 140
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 142 }, // 141
        Op::Branch { test: 3, nonzero: 156, zero: 143 }, // 142
        Op::Const { dst: 0, value: 23, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 17, next: 146 }, // 145
        Op::Read { dst: 2, address: 0, next: 147 }, // 146
        Op::Const { dst: 0, value: 100, next: 148 }, // 147
        Op::Read { dst: 3, address: 0, next: 149 }, // 148
        Op::Write { address: 0, value: 3, next: 150 }, // 149
        Op::Const { dst: 3, value: 110, next: 151 }, // 150
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 152 }, // 151
        Op::Branch { test: 3, nonzero: 153, zero: 156 }, // 152
        Op::Const { dst: 3, value: 1, next: 154 }, // 153
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 155 }, // 154
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 148 }, // 155
        Op::Const { dst: 0, value: 12, next: 157 }, // 156
        Op::Read { dst: 1, address: 0, next: 158 }, // 157
        Op::Const { dst: 0, value: 51, next: 159 }, // 158
        Op::Read { dst: 2, address: 0, next: 160 }, // 159
        Op::Const { dst: 0, value: 100, next: 161 }, // 160
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 162 }, // 161
        Op::Write { address: 0, value: 1, next: 163 }, // 162
        Op::Const { dst: 3, value: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 51, next: 165 }, // 164
        Op::Read { dst: 1, address: 0, next: 166 }, // 165
        Op::Const { dst: 0, value: 16, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 0, value: 10, next: 169 }, // 168
        Op::Const { dst: 1, value: 2, next: 170 }, // 169
        Op::Write { address: 0, value: 1, next: 171 }, // 170
        Op::Read { dst: 1, address: 0, next: 172 }, // 171
        Op::Branch { test: 1, nonzero: 171, zero: 173 }, // 172
        Op::Const { dst: 0, value: 11, next: 174 }, // 173
        Op::Read { dst: 1, address: 0, next: 175 }, // 174
        Op::Branch { test: 1, nonzero: 176, zero: 51 }, // 175
        Op::Const { dst: 0, value: 12, next: 177 }, // 176
        Op::Read { dst: 1, address: 0, next: 178 }, // 177
        Op::Const { dst: 0, value: 13, next: 179 }, // 178
        Op::Write { address: 0, value: 1, next: 180 }, // 179
        Op::Const { dst: 1, value: 1, next: 181 }, // 180
        Op::Const { dst: 0, value: 14, next: 182 }, // 181
        Op::Write { address: 0, value: 1, next: 183 }, // 182
        Op::Const { dst: 3, value: 0, next: 43 }, // 183
    ],
    "diagnose_each"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 2, next: 33 }, // 32
        Op::Const { dst: 0, value: 15, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 3, value: 110, next: 38 }, // 37
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 39 }, // 38
        Op::Branch { test: 3, nonzero: 40, zero: 43 }, // 39
        Op::Const { dst: 3, value: 1, next: 41 }, // 40
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 42 }, // 41
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 36 }, // 42
        Op::Const { dst: 0, value: 51, next: 44 }, // 43
        Op::Read { dst: 2, address: 0, next: 45 }, // 44
        Op::Const { dst: 0, value: 100, next: 46 }, // 45
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 47 }, // 46
        Op::Read { dst: 1, address: 0, next: 48 }, // 47
        Op::Const { dst: 0, value: 12, next: 49 }, // 48
        Op::Write { address: 0, value: 1, next: 50 }, // 49
        Op::Const { dst: 3, value: 0, next: 143 }, // 50
        Op::Const { dst: 0, value: 51, next: 52 }, // 51
        Op::Read { dst: 1, address: 0, next: 53 }, // 52
        Op::Const { dst: 0, value: 16, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Const { dst: 0, value: 10, next: 56 }, // 55
        Op::Const { dst: 1, value: 1, next: 57 }, // 56
        Op::Const { dst: 2, value: 2, next: 58 }, // 57
        Op::Const { dst: 3, value: price, next: 59 }, // 58
        Op::TransferCompute { recipient: 2, amount: 3, next: 60 }, // 59
        Op::Write { address: 0, value: 1, next: 61 }, // 60
        Op::Read { dst: 1, address: 0, next: 62 }, // 61
        Op::Branch { test: 1, nonzero: 61, zero: 63 }, // 62
        Op::Const { dst: 0, value: 11, next: 64 }, // 63
        Op::Read { dst: 1, address: 0, next: 65 }, // 64
        Op::Const { dst: 0, value: 12, next: 66 }, // 65
        Op::Write { address: 0, value: 1, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 100, next: 70 }, // 69
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 71 }, // 70
        Op::Read { dst: 2, address: 0, next: 72 }, // 71
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 73 }, // 72
        Op::Const { dst: 0, value: 22, next: 74 }, // 73
        Op::Write { address: 0, value: 3, next: 75 }, // 74
        Op::Const { dst: 1, value: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 21, next: 77 }, // 76
        Op::Write { address: 0, value: 1, next: 78 }, // 77
        Op::Const { dst: 0, value: 20, next: 79 }, // 78
        Op::Write { address: 0, value: 1, next: 80 }, // 79
        Op::Const { dst: 1, value: 0, next: 81 }, // 80
        Op::Const { dst: 0, value: 16, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Const { dst: 0, value: 10, next: 84 }, // 83
        Op::Const { dst: 1, value: 1, next: 85 }, // 84
        Op::Const { dst: 2, value: 2, next: 86 }, // 85
        Op::Const { dst: 3, value: price, next: 87 }, // 86
        Op::TransferCompute { recipient: 2, amount: 3, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Read { dst: 1, address: 0, next: 90 }, // 89
        Op::Branch { test: 1, nonzero: 89, zero: 91 }, // 90
        Op::Const { dst: 0, value: 11, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 23, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 0, value: 100, next: 96 }, // 95
        Op::Read { dst: 2, address: 0, next: 97 }, // 96
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 98 }, // 97
        Op::Const { dst: 0, value: 22, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 101 }, // 100
        Op::Branch { test: 3, nonzero: 135, zero: 102 }, // 101
        Op::Const { dst: 1, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 16, next: 104 }, // 103
        Op::Write { address: 0, value: 1, next: 105 }, // 104
        Op::Const { dst: 0, value: 10, next: 106 }, // 105
        Op::Const { dst: 1, value: 1, next: 107 }, // 106
        Op::Const { dst: 2, value: 2, next: 108 }, // 107
        Op::Const { dst: 3, value: price, next: 109 }, // 108
        Op::TransferCompute { recipient: 2, amount: 3, next: 110 }, // 109
        Op::Write { address: 0, value: 1, next: 111 }, // 110
        Op::Read { dst: 1, address: 0, next: 112 }, // 111
        Op::Branch { test: 1, nonzero: 111, zero: 113 }, // 112
        Op::Const { dst: 0, value: 11, next: 114 }, // 113
        Op::Read { dst: 1, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 101, next: 116 }, // 115
        Op::Read { dst: 2, address: 0, next: 117 }, // 116
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 118 }, // 117
        Op::Const { dst: 0, value: 22, next: 119 }, // 118
        Op::Read { dst: 2, address: 0, next: 120 }, // 119
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 121 }, // 120
        Op::Branch { test: 3, nonzero: 135, zero: 122 }, // 121
        Op::Const { dst: 0, value: 23, next: 123 }, // 122
        Op::Read { dst: 1, address: 0, next: 124 }, // 123
        Op::Const { dst: 0, value: 17, next: 125 }, // 124
        Op::Read { dst: 2, address: 0, next: 126 }, // 125
        Op::Const { dst: 0, value: 100, next: 127 }, // 126
        Op::Read { dst: 3, address: 0, next: 128 }, // 127
        Op::Write { address: 0, value: 1, next: 129 }, // 128
        Op::Const { dst: 3, value: 110, next: 130 }, // 129
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 131 }, // 130
        Op::Branch { test: 3, nonzero: 132, zero: 135 }, // 131
        Op::Const { dst: 3, value: 1, next: 133 }, // 132
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 127 }, // 134
        Op::Const { dst: 0, value: 12, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 0, value: 51, next: 138 }, // 137
        Op::Read { dst: 2, address: 0, next: 139 }, // 138
        Op::Const { dst: 0, value: 100, next: 140 }, // 139
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 141 }, // 140
        Op::Write { address: 0, value: 1, next: 142 }, // 141
        Op::Const { dst: 3, value: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 16, next: 146 }, // 145
        Op::Write { address: 0, value: 1, next: 147 }, // 146
        Op::Const { dst: 0, value: 10, next: 148 }, // 147
        Op::Const { dst: 1, value: 2, next: 149 }, // 148
        Op::Write { address: 0, value: 1, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Branch { test: 1, nonzero: 150, zero: 152 }, // 151
        Op::Const { dst: 0, value: 11, next: 153 }, // 152
        Op::Read { dst: 1, address: 0, next: 154 }, // 153
        Op::Branch { test: 1, nonzero: 155, zero: 51 }, // 154
        Op::Const { dst: 0, value: 12, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 13, next: 158 }, // 157
        Op::Write { address: 0, value: 1, next: 159 }, // 158
        Op::Const { dst: 1, value: 1, next: 160 }, // 159
        Op::Const { dst: 0, value: 14, next: 161 }, // 160
        Op::Write { address: 0, value: 1, next: 162 }, // 161
        Op::Const { dst: 3, value: 0, next: 43 }, // 162
    ],
    "layer_fixed"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 24, next: 47 }, // 46
        Op::Read { dst: 3, address: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Read { dst: 2, address: 0, next: 54 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 57 }, // 56
        Op::Const { dst: 3, value: 0, next: 179 }, // 57
        Op::Const { dst: 0, value: 51, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 16, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 10, next: 63 }, // 62
        Op::Const { dst: 1, value: 1, next: 64 }, // 63
        Op::Const { dst: 2, value: 2, next: 65 }, // 64
        Op::Const { dst: 3, value: price, next: 66 }, // 65
        Op::TransferCompute { recipient: 2, amount: 3, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 68, zero: 70 }, // 69
        Op::Const { dst: 0, value: 11, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 24, next: 80 }, // 79
        Op::Read { dst: 3, address: 0, next: 81 }, // 80
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 82 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 2, address: 0, next: 84 }, // 83
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 22, next: 86 }, // 85
        Op::Write { address: 0, value: 3, next: 87 }, // 86
        Op::Branch { test: 3, nonzero: 88, zero: 162 }, // 87
        Op::Const { dst: 1, value: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 1, value: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 26, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Const { dst: 1, value: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 27, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 28, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 26, next: 100 }, // 99
        Op::Read { dst: 1, address: 0, next: 101 }, // 100
        Op::Const { dst: 0, value: 16, next: 102 }, // 101
        Op::Write { address: 0, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 10, next: 104 }, // 103
        Op::Const { dst: 1, value: 1, next: 105 }, // 104
        Op::Const { dst: 2, value: 2, next: 106 }, // 105
        Op::Const { dst: 3, value: price, next: 107 }, // 106
        Op::TransferCompute { recipient: 2, amount: 3, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Branch { test: 1, nonzero: 109, zero: 111 }, // 110
        Op::Const { dst: 0, value: 11, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 26, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Const { dst: 0, value: 24, next: 119 }, // 118
        Op::Read { dst: 3, address: 0, next: 120 }, // 119
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 121 }, // 120
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Const { dst: 0, value: 22, next: 123 }, // 122
        Op::Read { dst: 2, address: 0, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 125 }, // 124
        Op::Branch { test: 3, nonzero: 162, zero: 126 }, // 125
        Op::Const { dst: 0, value: 27, next: 127 }, // 126
        Op::Read { dst: 1, address: 0, next: 128 }, // 127
        Op::Const { dst: 3, value: 1, next: 129 }, // 128
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 130 }, // 129
        Op::Const { dst: 0, value: 27, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 2, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 155 }, // 134
        Op::Const { dst: 0, value: 28, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 3, value: 1, next: 138 }, // 137
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 139 }, // 138
        Op::Const { dst: 0, value: 28, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 3, value: 2, next: 142 }, // 141
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Branch { test: 3, nonzero: 144, zero: 162 }, // 143
        Op::Const { dst: 0, value: 26, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 3, value: 1, next: 147 }, // 146
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 148 }, // 147
        Op::Const { dst: 3, value: 3, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 152, zero: 151 }, // 150
        Op::Const { dst: 1, value: 0, next: 152 }, // 151
        Op::Const { dst: 0, value: 26, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 3, value: 0, next: 99 }, // 154
        Op::Const { dst: 0, value: 24, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 22, next: 158 }, // 157
        Op::Read { dst: 2, address: 0, next: 159 }, // 158
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 160 }, // 159
        Op::Const { dst: 0, value: 24, next: 161 }, // 160
        Op::Write { address: 0, value: 3, next: 162 }, // 161
        Op::Const { dst: 0, value: 51, next: 163 }, // 162
        Op::Read { dst: 2, address: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 100, next: 165 }, // 164
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 24, next: 168 }, // 167
        Op::Read { dst: 3, address: 0, next: 169 }, // 168
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 170 }, // 169
        Op::Const { dst: 0, value: 12, next: 171 }, // 170
        Op::Read { dst: 2, address: 0, next: 172 }, // 171
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 173 }, // 172
        Op::Const { dst: 0, value: 51, next: 174 }, // 173
        Op::Read { dst: 2, address: 0, next: 175 }, // 174
        Op::Const { dst: 0, value: 200, next: 176 }, // 175
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 177 }, // 176
        Op::Write { address: 0, value: 3, next: 178 }, // 177
        Op::Const { dst: 3, value: 0, next: 179 }, // 178
        Op::Const { dst: 0, value: 51, next: 180 }, // 179
        Op::Read { dst: 1, address: 0, next: 181 }, // 180
        Op::Const { dst: 0, value: 16, next: 182 }, // 181
        Op::Write { address: 0, value: 1, next: 183 }, // 182
        Op::Const { dst: 0, value: 10, next: 184 }, // 183
        Op::Const { dst: 1, value: 2, next: 185 }, // 184
        Op::Write { address: 0, value: 1, next: 186 }, // 185
        Op::Read { dst: 1, address: 0, next: 187 }, // 186
        Op::Branch { test: 1, nonzero: 186, zero: 188 }, // 187
        Op::Const { dst: 0, value: 11, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Branch { test: 1, nonzero: 191, zero: 58 }, // 190
        Op::Const { dst: 0, value: 12, next: 192 }, // 191
        Op::Read { dst: 1, address: 0, next: 193 }, // 192
        Op::Const { dst: 0, value: 13, next: 194 }, // 193
        Op::Write { address: 0, value: 1, next: 195 }, // 194
        Op::Const { dst: 1, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 14, next: 197 }, // 196
        Op::Write { address: 0, value: 1, next: 198 }, // 197
        Op::Const { dst: 3, value: 0, next: 41 }, // 198
    ],
    "layer_majority"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 24, next: 47 }, // 46
        Op::Read { dst: 3, address: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Read { dst: 2, address: 0, next: 54 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 57 }, // 56
        Op::Const { dst: 3, value: 0, next: 179 }, // 57
        Op::Const { dst: 0, value: 51, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 16, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 10, next: 63 }, // 62
        Op::Const { dst: 1, value: 1, next: 64 }, // 63
        Op::Const { dst: 2, value: 2, next: 65 }, // 64
        Op::Const { dst: 3, value: price, next: 66 }, // 65
        Op::TransferCompute { recipient: 2, amount: 3, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 68, zero: 70 }, // 69
        Op::Const { dst: 0, value: 11, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 24, next: 80 }, // 79
        Op::Read { dst: 3, address: 0, next: 81 }, // 80
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 82 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 2, address: 0, next: 84 }, // 83
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 22, next: 86 }, // 85
        Op::Write { address: 0, value: 3, next: 87 }, // 86
        Op::Branch { test: 3, nonzero: 88, zero: 162 }, // 87
        Op::Const { dst: 1, value: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 1, value: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 26, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Const { dst: 1, value: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 27, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 28, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 26, next: 100 }, // 99
        Op::Read { dst: 1, address: 0, next: 101 }, // 100
        Op::Const { dst: 0, value: 16, next: 102 }, // 101
        Op::Write { address: 0, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 10, next: 104 }, // 103
        Op::Const { dst: 1, value: 1, next: 105 }, // 104
        Op::Const { dst: 2, value: 2, next: 106 }, // 105
        Op::Const { dst: 3, value: price, next: 107 }, // 106
        Op::TransferCompute { recipient: 2, amount: 3, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Branch { test: 1, nonzero: 109, zero: 111 }, // 110
        Op::Const { dst: 0, value: 11, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 26, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Const { dst: 0, value: 24, next: 119 }, // 118
        Op::Read { dst: 3, address: 0, next: 120 }, // 119
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 121 }, // 120
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Const { dst: 0, value: 22, next: 123 }, // 122
        Op::Read { dst: 2, address: 0, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 125 }, // 124
        Op::Branch { test: 3, nonzero: 135, zero: 126 }, // 125
        Op::Const { dst: 0, value: 27, next: 127 }, // 126
        Op::Read { dst: 1, address: 0, next: 128 }, // 127
        Op::Const { dst: 3, value: 1, next: 129 }, // 128
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 130 }, // 129
        Op::Const { dst: 0, value: 27, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 2, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 155 }, // 134
        Op::Const { dst: 0, value: 28, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 3, value: 1, next: 138 }, // 137
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 139 }, // 138
        Op::Const { dst: 0, value: 28, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 3, value: 3, next: 142 }, // 141
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Branch { test: 3, nonzero: 144, zero: 162 }, // 143
        Op::Const { dst: 0, value: 26, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 3, value: 1, next: 147 }, // 146
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 148 }, // 147
        Op::Const { dst: 3, value: 3, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 152, zero: 151 }, // 150
        Op::Const { dst: 1, value: 0, next: 152 }, // 151
        Op::Const { dst: 0, value: 26, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 3, value: 0, next: 99 }, // 154
        Op::Const { dst: 0, value: 24, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 22, next: 158 }, // 157
        Op::Read { dst: 2, address: 0, next: 159 }, // 158
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 160 }, // 159
        Op::Const { dst: 0, value: 24, next: 161 }, // 160
        Op::Write { address: 0, value: 3, next: 162 }, // 161
        Op::Const { dst: 0, value: 51, next: 163 }, // 162
        Op::Read { dst: 2, address: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 100, next: 165 }, // 164
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 24, next: 168 }, // 167
        Op::Read { dst: 3, address: 0, next: 169 }, // 168
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 170 }, // 169
        Op::Const { dst: 0, value: 12, next: 171 }, // 170
        Op::Read { dst: 2, address: 0, next: 172 }, // 171
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 173 }, // 172
        Op::Const { dst: 0, value: 51, next: 174 }, // 173
        Op::Read { dst: 2, address: 0, next: 175 }, // 174
        Op::Const { dst: 0, value: 200, next: 176 }, // 175
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 177 }, // 176
        Op::Write { address: 0, value: 3, next: 178 }, // 177
        Op::Const { dst: 3, value: 0, next: 179 }, // 178
        Op::Const { dst: 0, value: 51, next: 180 }, // 179
        Op::Read { dst: 1, address: 0, next: 181 }, // 180
        Op::Const { dst: 0, value: 16, next: 182 }, // 181
        Op::Write { address: 0, value: 1, next: 183 }, // 182
        Op::Const { dst: 0, value: 10, next: 184 }, // 183
        Op::Const { dst: 1, value: 2, next: 185 }, // 184
        Op::Write { address: 0, value: 1, next: 186 }, // 185
        Op::Read { dst: 1, address: 0, next: 187 }, // 186
        Op::Branch { test: 1, nonzero: 186, zero: 188 }, // 187
        Op::Const { dst: 0, value: 11, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Branch { test: 1, nonzero: 191, zero: 58 }, // 190
        Op::Const { dst: 0, value: 12, next: 192 }, // 191
        Op::Read { dst: 1, address: 0, next: 193 }, // 192
        Op::Const { dst: 0, value: 13, next: 194 }, // 193
        Op::Write { address: 0, value: 1, next: 195 }, // 194
        Op::Const { dst: 1, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 14, next: 197 }, // 196
        Op::Write { address: 0, value: 1, next: 198 }, // 197
        Op::Const { dst: 3, value: 0, next: 41 }, // 198
    ],
    "layer_rotate"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 24, next: 47 }, // 46
        Op::Read { dst: 3, address: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Read { dst: 2, address: 0, next: 54 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 57 }, // 56
        Op::Const { dst: 3, value: 0, next: 190 }, // 57
        Op::Const { dst: 0, value: 51, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 16, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 10, next: 63 }, // 62
        Op::Const { dst: 1, value: 1, next: 64 }, // 63
        Op::Const { dst: 2, value: 2, next: 65 }, // 64
        Op::Const { dst: 3, value: price, next: 66 }, // 65
        Op::TransferCompute { recipient: 2, amount: 3, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 68, zero: 70 }, // 69
        Op::Const { dst: 0, value: 11, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 24, next: 80 }, // 79
        Op::Read { dst: 3, address: 0, next: 81 }, // 80
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 82 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 2, address: 0, next: 84 }, // 83
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 22, next: 86 }, // 85
        Op::Write { address: 0, value: 3, next: 87 }, // 86
        Op::Branch { test: 3, nonzero: 88, zero: 163 }, // 87
        Op::Const { dst: 1, value: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 0, value: 25, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 26, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 1, value: 0, next: 96 }, // 95
        Op::Const { dst: 0, value: 27, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 28, next: 99 }, // 98
        Op::Write { address: 0, value: 1, next: 100 }, // 99
        Op::Const { dst: 0, value: 26, next: 101 }, // 100
        Op::Read { dst: 1, address: 0, next: 102 }, // 101
        Op::Const { dst: 0, value: 16, next: 103 }, // 102
        Op::Write { address: 0, value: 1, next: 104 }, // 103
        Op::Const { dst: 0, value: 10, next: 105 }, // 104
        Op::Const { dst: 1, value: 1, next: 106 }, // 105
        Op::Const { dst: 2, value: 2, next: 107 }, // 106
        Op::Const { dst: 3, value: price, next: 108 }, // 107
        Op::TransferCompute { recipient: 2, amount: 3, next: 109 }, // 108
        Op::Write { address: 0, value: 1, next: 110 }, // 109
        Op::Read { dst: 1, address: 0, next: 111 }, // 110
        Op::Branch { test: 1, nonzero: 110, zero: 112 }, // 111
        Op::Const { dst: 0, value: 11, next: 113 }, // 112
        Op::Read { dst: 1, address: 0, next: 114 }, // 113
        Op::Const { dst: 0, value: 26, next: 115 }, // 114
        Op::Read { dst: 2, address: 0, next: 116 }, // 115
        Op::Const { dst: 0, value: 100, next: 117 }, // 116
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 118 }, // 117
        Op::Read { dst: 2, address: 0, next: 119 }, // 118
        Op::Const { dst: 0, value: 24, next: 120 }, // 119
        Op::Read { dst: 3, address: 0, next: 121 }, // 120
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 122 }, // 121
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 123 }, // 122
        Op::Const { dst: 0, value: 22, next: 124 }, // 123
        Op::Read { dst: 2, address: 0, next: 125 }, // 124
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 126 }, // 125
        Op::Branch { test: 3, nonzero: 136, zero: 127 }, // 126
        Op::Const { dst: 0, value: 27, next: 128 }, // 127
        Op::Read { dst: 1, address: 0, next: 129 }, // 128
        Op::Const { dst: 3, value: 1, next: 130 }, // 129
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 131 }, // 130
        Op::Const { dst: 0, value: 27, next: 132 }, // 131
        Op::Write { address: 0, value: 1, next: 133 }, // 132
        Op::Const { dst: 3, value: 2, next: 134 }, // 133
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 135 }, // 134
        Op::Branch { test: 3, nonzero: 136, zero: 156 }, // 135
        Op::Const { dst: 0, value: 28, next: 137 }, // 136
        Op::Read { dst: 1, address: 0, next: 138 }, // 137
        Op::Const { dst: 3, value: 1, next: 139 }, // 138
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 140 }, // 139
        Op::Const { dst: 0, value: 28, next: 141 }, // 140
        Op::Write { address: 0, value: 1, next: 142 }, // 141
        Op::Const { dst: 3, value: 3, next: 143 }, // 142
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 144 }, // 143
        Op::Branch { test: 3, nonzero: 145, zero: 163 }, // 144
        Op::Const { dst: 0, value: 26, next: 146 }, // 145
        Op::Read { dst: 1, address: 0, next: 147 }, // 146
        Op::Const { dst: 3, value: 1, next: 148 }, // 147
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 149 }, // 148
        Op::Const { dst: 3, value: 3, next: 150 }, // 149
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 151 }, // 150
        Op::Branch { test: 3, nonzero: 153, zero: 152 }, // 151
        Op::Const { dst: 1, value: 0, next: 153 }, // 152
        Op::Const { dst: 0, value: 26, next: 154 }, // 153
        Op::Write { address: 0, value: 1, next: 155 }, // 154
        Op::Const { dst: 3, value: 0, next: 100 }, // 155
        Op::Const { dst: 0, value: 24, next: 157 }, // 156
        Op::Read { dst: 1, address: 0, next: 158 }, // 157
        Op::Const { dst: 0, value: 22, next: 159 }, // 158
        Op::Read { dst: 2, address: 0, next: 160 }, // 159
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 161 }, // 160
        Op::Const { dst: 0, value: 24, next: 162 }, // 161
        Op::Write { address: 0, value: 3, next: 163 }, // 162
        Op::Const { dst: 0, value: 25, next: 164 }, // 163
        Op::Read { dst: 1, address: 0, next: 165 }, // 164
        Op::Const { dst: 3, value: 1, next: 166 }, // 165
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 167 }, // 166
        Op::Const { dst: 3, value: 3, next: 168 }, // 167
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 169 }, // 168
        Op::Branch { test: 3, nonzero: 171, zero: 170 }, // 169
        Op::Const { dst: 1, value: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 25, next: 172 }, // 171
        Op::Write { address: 0, value: 1, next: 173 }, // 172
        Op::Const { dst: 0, value: 51, next: 174 }, // 173
        Op::Read { dst: 2, address: 0, next: 175 }, // 174
        Op::Const { dst: 0, value: 100, next: 176 }, // 175
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 177 }, // 176
        Op::Read { dst: 1, address: 0, next: 178 }, // 177
        Op::Const { dst: 0, value: 24, next: 179 }, // 178
        Op::Read { dst: 3, address: 0, next: 180 }, // 179
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 181 }, // 180
        Op::Const { dst: 0, value: 12, next: 182 }, // 181
        Op::Read { dst: 2, address: 0, next: 183 }, // 182
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 184 }, // 183
        Op::Const { dst: 0, value: 51, next: 185 }, // 184
        Op::Read { dst: 2, address: 0, next: 186 }, // 185
        Op::Const { dst: 0, value: 200, next: 187 }, // 186
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 188 }, // 187
        Op::Write { address: 0, value: 3, next: 189 }, // 188
        Op::Const { dst: 3, value: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 51, next: 191 }, // 190
        Op::Read { dst: 1, address: 0, next: 192 }, // 191
        Op::Const { dst: 0, value: 16, next: 193 }, // 192
        Op::Write { address: 0, value: 1, next: 194 }, // 193
        Op::Const { dst: 0, value: 10, next: 195 }, // 194
        Op::Const { dst: 1, value: 2, next: 196 }, // 195
        Op::Write { address: 0, value: 1, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Branch { test: 1, nonzero: 197, zero: 199 }, // 198
        Op::Const { dst: 0, value: 11, next: 200 }, // 199
        Op::Read { dst: 1, address: 0, next: 201 }, // 200
        Op::Branch { test: 1, nonzero: 202, zero: 58 }, // 201
        Op::Const { dst: 0, value: 12, next: 203 }, // 202
        Op::Read { dst: 1, address: 0, next: 204 }, // 203
        Op::Const { dst: 0, value: 13, next: 205 }, // 204
        Op::Write { address: 0, value: 1, next: 206 }, // 205
        Op::Const { dst: 1, value: 1, next: 207 }, // 206
        Op::Const { dst: 0, value: 14, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 3, value: 0, next: 41 }, // 209
    ],
    "layer_off"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 24, next: 47 }, // 46
        Op::Read { dst: 3, address: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Read { dst: 2, address: 0, next: 54 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 57 }, // 56
        Op::Const { dst: 3, value: 0, next: 179 }, // 57
        Op::Const { dst: 0, value: 51, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 16, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 10, next: 63 }, // 62
        Op::Const { dst: 1, value: 1, next: 64 }, // 63
        Op::Const { dst: 2, value: 2, next: 65 }, // 64
        Op::Const { dst: 3, value: price, next: 66 }, // 65
        Op::TransferCompute { recipient: 2, amount: 3, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 68, zero: 70 }, // 69
        Op::Const { dst: 0, value: 11, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 24, next: 80 }, // 79
        Op::Read { dst: 3, address: 0, next: 81 }, // 80
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 82 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 2, address: 0, next: 84 }, // 83
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 22, next: 86 }, // 85
        Op::Write { address: 0, value: 3, next: 87 }, // 86
        Op::Branch { test: 3, nonzero: 88, zero: 162 }, // 87
        Op::Const { dst: 1, value: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 1, value: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 26, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Const { dst: 1, value: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 27, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 28, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 26, next: 100 }, // 99
        Op::Read { dst: 1, address: 0, next: 101 }, // 100
        Op::Const { dst: 0, value: 16, next: 102 }, // 101
        Op::Write { address: 0, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 10, next: 104 }, // 103
        Op::Const { dst: 1, value: 1, next: 105 }, // 104
        Op::Const { dst: 2, value: 2, next: 106 }, // 105
        Op::Const { dst: 3, value: price, next: 107 }, // 106
        Op::TransferCompute { recipient: 2, amount: 3, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Branch { test: 1, nonzero: 109, zero: 111 }, // 110
        Op::Const { dst: 0, value: 11, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 26, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Const { dst: 0, value: 24, next: 119 }, // 118
        Op::Read { dst: 3, address: 0, next: 120 }, // 119
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 121 }, // 120
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Const { dst: 0, value: 22, next: 123 }, // 122
        Op::Read { dst: 2, address: 0, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 125 }, // 124
        Op::Branch { test: 3, nonzero: 135, zero: 126 }, // 125
        Op::Const { dst: 0, value: 27, next: 127 }, // 126
        Op::Read { dst: 1, address: 0, next: 128 }, // 127
        Op::Const { dst: 3, value: 1, next: 129 }, // 128
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 130 }, // 129
        Op::Const { dst: 0, value: 27, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 2, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 155 }, // 134
        Op::Const { dst: 0, value: 28, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 3, value: 1, next: 138 }, // 137
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 139 }, // 138
        Op::Const { dst: 0, value: 28, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 3, value: 3, next: 142 }, // 141
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Branch { test: 3, nonzero: 144, zero: 162 }, // 143
        Op::Const { dst: 0, value: 26, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 3, value: 1, next: 147 }, // 146
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 148 }, // 147
        Op::Const { dst: 3, value: 3, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 152, zero: 151 }, // 150
        Op::Const { dst: 1, value: 0, next: 152 }, // 151
        Op::Const { dst: 0, value: 26, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 3, value: 0, next: 99 }, // 154
        Op::Const { dst: 0, value: 24, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 22, next: 158 }, // 157
        Op::Read { dst: 2, address: 0, next: 159 }, // 158
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 160 }, // 159
        Op::Const { dst: 0, value: 24, next: 161 }, // 160
        Op::Write { address: 0, value: 1, next: 162 }, // 161
        Op::Const { dst: 0, value: 51, next: 163 }, // 162
        Op::Read { dst: 2, address: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 100, next: 165 }, // 164
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 24, next: 168 }, // 167
        Op::Read { dst: 3, address: 0, next: 169 }, // 168
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 170 }, // 169
        Op::Const { dst: 0, value: 12, next: 171 }, // 170
        Op::Read { dst: 2, address: 0, next: 172 }, // 171
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 173 }, // 172
        Op::Const { dst: 0, value: 51, next: 174 }, // 173
        Op::Read { dst: 2, address: 0, next: 175 }, // 174
        Op::Const { dst: 0, value: 200, next: 176 }, // 175
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 177 }, // 176
        Op::Write { address: 0, value: 3, next: 178 }, // 177
        Op::Const { dst: 3, value: 0, next: 179 }, // 178
        Op::Const { dst: 0, value: 51, next: 180 }, // 179
        Op::Read { dst: 1, address: 0, next: 181 }, // 180
        Op::Const { dst: 0, value: 16, next: 182 }, // 181
        Op::Write { address: 0, value: 1, next: 183 }, // 182
        Op::Const { dst: 0, value: 10, next: 184 }, // 183
        Op::Const { dst: 1, value: 2, next: 185 }, // 184
        Op::Write { address: 0, value: 1, next: 186 }, // 185
        Op::Read { dst: 1, address: 0, next: 187 }, // 186
        Op::Branch { test: 1, nonzero: 186, zero: 188 }, // 187
        Op::Const { dst: 0, value: 11, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Branch { test: 1, nonzero: 191, zero: 58 }, // 190
        Op::Const { dst: 0, value: 12, next: 192 }, // 191
        Op::Read { dst: 1, address: 0, next: 193 }, // 192
        Op::Const { dst: 0, value: 13, next: 194 }, // 193
        Op::Write { address: 0, value: 1, next: 195 }, // 194
        Op::Const { dst: 1, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 14, next: 197 }, // 196
        Op::Write { address: 0, value: 1, next: 198 }, // 197
        Op::Const { dst: 3, value: 0, next: 41 }, // 198
    ],
    "layer_clear"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 9 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 11 }, // 10
        Op::Const { dst: 0, value: 11, next: 12 }, // 11
        Op::Read { dst: 1, address: 0, next: 13 }, // 12
        Op::Const { dst: 0, value: 15, next: 14 }, // 13
        Op::Write { address: 0, value: 1, next: 15 }, // 14
        Op::Const { dst: 1, value: 1, next: 16 }, // 15
        Op::Const { dst: 0, value: 16, next: 17 }, // 16
        Op::Write { address: 0, value: 1, next: 18 }, // 17
        Op::Const { dst: 0, value: 10, next: 19 }, // 18
        Op::Const { dst: 1, value: 1, next: 20 }, // 19
        Op::Const { dst: 2, value: 2, next: 21 }, // 20
        Op::Const { dst: 3, value: price, next: 22 }, // 21
        Op::TransferCompute { recipient: 2, amount: 3, next: 23 }, // 22
        Op::Write { address: 0, value: 1, next: 24 }, // 23
        Op::Read { dst: 1, address: 0, next: 25 }, // 24
        Op::Branch { test: 1, nonzero: 24, zero: 26 }, // 25
        Op::Const { dst: 0, value: 11, next: 27 }, // 26
        Op::Read { dst: 1, address: 0, next: 28 }, // 27
        Op::Const { dst: 0, value: 15, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 15, next: 32 }, // 31
        Op::Read { dst: 1, address: 0, next: 33 }, // 32
        Op::Const { dst: 0, value: 100, next: 34 }, // 33
        Op::Write { address: 0, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 110, next: 36 }, // 35
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 37 }, // 36
        Op::Branch { test: 3, nonzero: 38, zero: 41 }, // 37
        Op::Const { dst: 3, value: 1, next: 39 }, // 38
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 40 }, // 39
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 34 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 2, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 100, next: 44 }, // 43
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 45 }, // 44
        Op::Read { dst: 1, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 24, next: 47 }, // 46
        Op::Read { dst: 3, address: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Read { dst: 2, address: 0, next: 54 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 57 }, // 56
        Op::Const { dst: 3, value: 0, next: 186 }, // 57
        Op::Const { dst: 0, value: 51, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 16, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 10, next: 63 }, // 62
        Op::Const { dst: 1, value: 1, next: 64 }, // 63
        Op::Const { dst: 2, value: 2, next: 65 }, // 64
        Op::Const { dst: 3, value: price, next: 66 }, // 65
        Op::TransferCompute { recipient: 2, amount: 3, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 68, zero: 70 }, // 69
        Op::Const { dst: 0, value: 11, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 24, next: 80 }, // 79
        Op::Read { dst: 3, address: 0, next: 81 }, // 80
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 82 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 2, address: 0, next: 84 }, // 83
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 22, next: 86 }, // 85
        Op::Write { address: 0, value: 3, next: 87 }, // 86
        Op::Branch { test: 3, nonzero: 88, zero: 169 }, // 87
        Op::Const { dst: 1, value: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 1, value: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 26, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Const { dst: 1, value: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 27, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 28, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 26, next: 100 }, // 99
        Op::Read { dst: 1, address: 0, next: 101 }, // 100
        Op::Const { dst: 0, value: 16, next: 102 }, // 101
        Op::Write { address: 0, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 10, next: 104 }, // 103
        Op::Const { dst: 1, value: 1, next: 105 }, // 104
        Op::Const { dst: 2, value: 2, next: 106 }, // 105
        Op::Const { dst: 3, value: price, next: 107 }, // 106
        Op::TransferCompute { recipient: 2, amount: 3, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Branch { test: 1, nonzero: 109, zero: 111 }, // 110
        Op::Const { dst: 0, value: 11, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 26, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Const { dst: 0, value: 24, next: 119 }, // 118
        Op::Read { dst: 3, address: 0, next: 120 }, // 119
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 121 }, // 120
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Const { dst: 0, value: 22, next: 123 }, // 122
        Op::Read { dst: 2, address: 0, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 125 }, // 124
        Op::Branch { test: 3, nonzero: 135, zero: 126 }, // 125
        Op::Const { dst: 0, value: 27, next: 127 }, // 126
        Op::Read { dst: 1, address: 0, next: 128 }, // 127
        Op::Const { dst: 3, value: 1, next: 129 }, // 128
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 130 }, // 129
        Op::Const { dst: 0, value: 27, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 2, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 155 }, // 134
        Op::Const { dst: 0, value: 28, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 3, value: 1, next: 138 }, // 137
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 139 }, // 138
        Op::Const { dst: 0, value: 28, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 3, value: 3, next: 142 }, // 141
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Branch { test: 3, nonzero: 144, zero: 169 }, // 143
        Op::Const { dst: 0, value: 26, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 3, value: 1, next: 147 }, // 146
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 148 }, // 147
        Op::Const { dst: 3, value: 3, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 152, zero: 151 }, // 150
        Op::Const { dst: 1, value: 0, next: 152 }, // 151
        Op::Const { dst: 0, value: 26, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 3, value: 0, next: 99 }, // 154
        Op::Const { dst: 0, value: 24, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 22, next: 158 }, // 157
        Op::Read { dst: 2, address: 0, next: 159 }, // 158
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 160 }, // 159
        Op::Const { dst: 0, value: 24, next: 161 }, // 160
        Op::Write { address: 0, value: 3, next: 162 }, // 161
        Op::Const { dst: 0, value: 203, next: 163 }, // 162
        Op::Delete { address: 0, next: 164 }, // 163
        Op::Const { dst: 3, value: 210, next: 165 }, // 164
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 166 }, // 165
        Op::Branch { test: 3, nonzero: 167, zero: 169 }, // 166
        Op::Const { dst: 3, value: 1, next: 168 }, // 167
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 163 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 2, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 100, next: 172 }, // 171
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 173 }, // 172
        Op::Read { dst: 1, address: 0, next: 174 }, // 173
        Op::Const { dst: 0, value: 24, next: 175 }, // 174
        Op::Read { dst: 3, address: 0, next: 176 }, // 175
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 177 }, // 176
        Op::Const { dst: 0, value: 12, next: 178 }, // 177
        Op::Read { dst: 2, address: 0, next: 179 }, // 178
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 180 }, // 179
        Op::Const { dst: 0, value: 51, next: 181 }, // 180
        Op::Read { dst: 2, address: 0, next: 182 }, // 181
        Op::Const { dst: 0, value: 200, next: 183 }, // 182
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 184 }, // 183
        Op::Write { address: 0, value: 3, next: 185 }, // 184
        Op::Const { dst: 3, value: 0, next: 186 }, // 185
        Op::Const { dst: 0, value: 51, next: 187 }, // 186
        Op::Read { dst: 1, address: 0, next: 188 }, // 187
        Op::Const { dst: 0, value: 16, next: 189 }, // 188
        Op::Write { address: 0, value: 1, next: 190 }, // 189
        Op::Const { dst: 0, value: 10, next: 191 }, // 190
        Op::Const { dst: 1, value: 2, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Branch { test: 1, nonzero: 193, zero: 195 }, // 194
        Op::Const { dst: 0, value: 11, next: 196 }, // 195
        Op::Read { dst: 1, address: 0, next: 197 }, // 196
        Op::Branch { test: 1, nonzero: 198, zero: 58 }, // 197
        Op::Const { dst: 0, value: 12, next: 199 }, // 198
        Op::Read { dst: 1, address: 0, next: 200 }, // 199
        Op::Const { dst: 0, value: 13, next: 201 }, // 200
        Op::Write { address: 0, value: 1, next: 202 }, // 201
        Op::Const { dst: 1, value: 1, next: 203 }, // 202
        Op::Const { dst: 0, value: 14, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 3, value: 0, next: 41 }, // 205
    ],
    _=>unreachable!()
}
fn buyer(slope:i64,intercept:i64,reward:i64)->Vec<Op>{
    vec![
        Op::Const { dst: 0, value: 10, next: 1 }, // 0
        Op::Read { dst: 1, address: 0, next: 2 }, // 1
        Op::Branch { test: 1, nonzero: 3, zero: 1 }, // 2
        Op::Const { dst: 0, value: 16, next: 4 }, // 3
        Op::Read { dst: 2, address: 0, next: 5 }, // 4
        Op::Const { dst: 1, value: intercept, next: 6 }, // 5
        Op::Const { dst: 3, value: slope, next: 7 }, // 6
        Op::Branch { test: 2, nonzero: 8, zero: 12 }, // 7
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 9 }, // 8
        Op::Const { dst: 0, value: 1, next: 10 }, // 9
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 11 }, // 10
        Op::Branch { test: 2, nonzero: 8, zero: 12 }, // 11
        Op::Const { dst: 0, value: 16, next: 13 }, // 12
        Op::Read { dst: 2, address: 0, next: 14 }, // 13
        Op::Const { dst: 0, value: 50, next: 42 }, // 14
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 16 }, // 15
        Op::Branch { test: 2, nonzero: 43, zero: 17 }, // 16
        Op::Const { dst: 3, value: 7, next: 18 }, // 17
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 43 }, // 18
        Op::Const { dst: 0, value: 10, next: 20 }, // 19
        Op::Read { dst: 2, address: 0, next: 21 }, // 20
        Op::Const { dst: 3, value: 1, next: 22 }, // 21
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 23 }, // 22
        Op::Branch { test: 2, nonzero: 27, zero: 24 }, // 23
        Op::Const { dst: 0, value: 11, next: 25 }, // 24
        Op::Write { address: 0, value: 1, next: 26 }, // 25
        Op::Const { dst: 3, value: 0, next: 39 }, // 26
        Op::Const { dst: 0, value: 12, next: 28 }, // 27
        Op::Read { dst: 2, address: 0, next: 29 }, // 28
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 30 }, // 29
        Op::Branch { test: 2, nonzero: 36, zero: 31 }, // 30
        Op::Const { dst: 2, value: 1, next: 32 }, // 31
        Op::Const { dst: 3, value: reward, next: 33 }, // 32
        Op::TransferCompute { recipient: 2, amount: 3, next: 34 }, // 33
        Op::Const { dst: 1, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 0, next: 37 }, // 35
        Op::Const { dst: 1, value: 0, next: 37 }, // 36
        Op::Const { dst: 0, value: 11, next: 38 }, // 37
        Op::Write { address: 0, value: 1, next: 39 }, // 38
        Op::Const { dst: 0, value: 10, next: 40 }, // 39
        Op::Const { dst: 1, value: 0, next: 41 }, // 40
        Op::Write { address: 0, value: 1, next: 1 }, // 41
        Op::Read { dst: 3, address: 0, next: 15 }, // 42
        Op::Const { dst: 0, value: 52, next: 44 }, // 43
        Op::Read { dst: 3, address: 0, next: 45 }, // 44
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 19 }, // 45
    ]
}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize)->(i64,i64){
    match reg{"clean"=>(-1,0),"fixed"=>(4,0),"transient"=>(if i<8{4}else{-1},0),
        "moving"=>(if i<8{4}else if i<16{9}else{-1},0),"global"=>(-1,if i<8{0}else if i<16{5}else{-3}),
        "global_local"=>(4,if i<8{0}else if i<16{5}else{-3}),
        "anchor_trap"=>(if i<8{-1}else{0},if i<8{0}else if i<16{5}else{-3}),
        "anchor_move"=>(if i<8{-1}else if i<16{1}else{2},if i<8{0}else if i<16{5}else{-3}),_=>unreachable!()}
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d)=state(reg,i);a*x+b+d+if x==e{7}else{0}}
#[derive(Debug)]
struct Row{steps:u64,probes:u64,sales:u64,rejected:u64,correct:usize,peak:usize,producer:u64,buyer:u64,liquidity_stop:bool,trap:bool,repairs:u64,data_peak:usize,diagnostics:u64,rebuilds:u64,false_rebuilds:u64}
fn trial(mode:&str,a:i64,b:i64,reg:&str,schedule:&str,price:i64,reward:i64,initial:u64)->Row{
    let mut w=World::with_strict_capacity(48,512,500);
    let code=producer(mode,price);
    let p0=code.clone();
    w.load(Process::new(1,code,initial)).unwrap();
    w.load(Process::new(2,buyer(a,b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..24).map(|i|if schedule=="cycle"{3+(i*5)%8}else{3+((i/3)*5)%8}).collect();
    let(e,d)=state(reg,0);set(&mut w,50,e);set(&mut w,52,d);
    set(&mut w,51,xs[0]);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    let(mut trap,mut repairs)=(false,0_u64);
    let(mut diagnostics,mut rebuilds,mut false_rebuilds)=(0_u64,0_u64,0_u64);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();
        let (pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<40000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();
        assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=500);
        assert_eq!(w.available_compute_pool(),0);
        let ev=w.events().last().unwrap();
        if (mode.starts_with("diagnose")||mode.starts_with("layer"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("diagnose")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:100,..})&&probes>2{
            rebuilds+=1;
            // Observer audit broad candidate from measured anchor and retained slope; not policy input.
            if (0..=10).any(|x| w.cell(23).unwrap_or(0)+w.cell(17).unwrap_or(0)*x!=target(x,a,b,reg,correct)){false_rebuilds+=1;}
        }
        if mode.starts_with("layer")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:24,..}){
            rebuilds+=1;
            // Audit proposed global correction against broad environment shift, excluding local exception.
            let (_,d)=state(reg,correct);let actual=w.cell(24).unwrap_or(0);
            let proposed=if mode=="layer_off"{actual+w.cell(22).unwrap_or(0)}else{actual};
            if proposed!=d{false_rebuilds+=1;}
        }
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key,..} if (103..=110).contains(key))&&probes>2{repairs+=1;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){
            probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);
        }
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){
            sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);
        }
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){
            assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){
            correct+=1;
            if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d)=state(reg,correct);set(&mut w,50,e);set(&mut w,52,d);}
        }
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,liquidity_stop:correct<24,trap,repairs,data_peak,diagnostics,rebuilds,false_rebuilds}
}




#[test]
fn c38_r11_native_layered_knowledge(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","transient","moving","global","global_local","anchor_trap","anchor_move"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","memo","table_repair","diagnose_each","layer_fixed","layer_majority","layer_rotate","layer_off","layer_clear"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if reg=="clean"&&mode.starts_with("layer"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if reg=="global"&&mode=="layer_majority"{assert_eq!(r.rebuilds,2);assert_eq!(r.false_rebuilds,0);}
                                    if reg=="anchor_trap"&&mode=="layer_majority"{assert_eq!(r.rebuilds,2);assert_eq!(r.false_rebuilds,0);}
                                }
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
