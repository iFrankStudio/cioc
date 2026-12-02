//! C38-R19 native shadow local-repair comparator and tariff payback. All actor operations are ordinary CIL.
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
    "cheap_cool"=>vec![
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
        Op::Const { dst: 0, value: 36, next: 14 }, // 13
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
        Op::Const { dst: 0, value: 36, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 37, next: 32 }, // 31
        Op::Write { address: 0, value: 2, next: 33 }, // 32
        Op::Const { dst: 0, value: 36, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 3, value: 110, next: 38 }, // 37
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 39 }, // 38
        Op::Branch { test: 3, nonzero: 40, zero: 44 }, // 39
        Op::Const { dst: 3, value: 1, next: 41 }, // 40
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 42 }, // 41
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 43 }, // 42
        Op::Const { dst: 3, value: 0, next: 36 }, // 43
        Op::Const { dst: 0, value: 51, next: 45 }, // 44
        Op::Read { dst: 2, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 100, next: 47 }, // 46
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 48 }, // 47
        Op::Read { dst: 1, address: 0, next: 49 }, // 48
        Op::Const { dst: 0, value: 12, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Const { dst: 3, value: 0, next: 259 }, // 51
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
        Op::Const { dst: 0, value: 40, next: 69 }, // 68
        Op::Read { dst: 1, address: 0, next: 70 }, // 69
        Op::Branch { test: 1, nonzero: 71, zero: 76 }, // 70
        Op::Const { dst: 3, value: 1, next: 72 }, // 71
        Op::Sub { dst: 1, lhs: 1, rhs: 3, next: 73 }, // 72
        Op::Const { dst: 0, value: 40, next: 74 }, // 73
        Op::Write { address: 0, value: 1, next: 75 }, // 74
        Op::Const { dst: 3, value: 0, next: 251 }, // 75
        Op::Const { dst: 0, value: 21, next: 77 }, // 76
        Op::Read { dst: 1, address: 0, next: 78 }, // 77
        Op::Const { dst: 0, value: 51, next: 79 }, // 78
        Op::Read { dst: 2, address: 0, next: 80 }, // 79
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 81 }, // 80
        Op::Branch { test: 3, nonzero: 82, zero: 251 }, // 81
        Op::Branch { test: 1, nonzero: 86, zero: 83 }, // 82
        Op::Const { dst: 0, value: 21, next: 84 }, // 83
        Op::Write { address: 0, value: 2, next: 85 }, // 84
        Op::Const { dst: 3, value: 0, next: 251 }, // 85
        Op::SenseOwnCredits { dst: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 300+4*price, next: 88 }, // 87
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 89 }, // 88
        Op::Branch { test: 3, nonzero: 251, zero: 90 }, // 89
        Op::Const { dst: 1, value: 0, next: 91 }, // 90
        Op::Const { dst: 0, value: 21, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 1, value: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 16, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 10, next: 97 }, // 96
        Op::Const { dst: 1, value: 1, next: 98 }, // 97
        Op::Const { dst: 2, value: 2, next: 99 }, // 98
        Op::Const { dst: 3, value: price, next: 100 }, // 99
        Op::TransferCompute { recipient: 2, amount: 3, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Read { dst: 1, address: 0, next: 103 }, // 102
        Op::Branch { test: 1, nonzero: 102, zero: 104 }, // 103
        Op::Const { dst: 0, value: 11, next: 105 }, // 104
        Op::Read { dst: 1, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 32, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 1, value: 1, next: 109 }, // 108
        Op::Const { dst: 0, value: 16, next: 110 }, // 109
        Op::Write { address: 0, value: 1, next: 111 }, // 110
        Op::Const { dst: 0, value: 10, next: 112 }, // 111
        Op::Const { dst: 1, value: 1, next: 113 }, // 112
        Op::Const { dst: 2, value: 2, next: 114 }, // 113
        Op::Const { dst: 3, value: price, next: 115 }, // 114
        Op::TransferCompute { recipient: 2, amount: 3, next: 116 }, // 115
        Op::Write { address: 0, value: 1, next: 117 }, // 116
        Op::Read { dst: 1, address: 0, next: 118 }, // 117
        Op::Branch { test: 1, nonzero: 117, zero: 119 }, // 118
        Op::Const { dst: 0, value: 11, next: 120 }, // 119
        Op::Read { dst: 1, address: 0, next: 121 }, // 120
        Op::Const { dst: 0, value: 32, next: 122 }, // 121
        Op::Read { dst: 2, address: 0, next: 123 }, // 122
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 0, value: 33, next: 125 }, // 124
        Op::Write { address: 0, value: 3, next: 126 }, // 125
        Op::Const { dst: 0, value: 35, next: 127 }, // 126
        Op::Write { address: 0, value: 1, next: 128 }, // 127
        Op::Const { dst: 1, value: 2, next: 129 }, // 128
        Op::Const { dst: 0, value: 16, next: 130 }, // 129
        Op::Write { address: 0, value: 1, next: 131 }, // 130
        Op::Const { dst: 0, value: 10, next: 132 }, // 131
        Op::Const { dst: 1, value: 1, next: 133 }, // 132
        Op::Const { dst: 2, value: 2, next: 134 }, // 133
        Op::Const { dst: 3, value: price, next: 135 }, // 134
        Op::TransferCompute { recipient: 2, amount: 3, next: 136 }, // 135
        Op::Write { address: 0, value: 1, next: 137 }, // 136
        Op::Read { dst: 1, address: 0, next: 138 }, // 137
        Op::Branch { test: 1, nonzero: 137, zero: 139 }, // 138
        Op::Const { dst: 0, value: 11, next: 140 }, // 139
        Op::Read { dst: 1, address: 0, next: 141 }, // 140
        Op::Const { dst: 0, value: 35, next: 142 }, // 141
        Op::Read { dst: 2, address: 0, next: 143 }, // 142
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 144 }, // 143
        Op::Const { dst: 0, value: 33, next: 145 }, // 144
        Op::Read { dst: 2, address: 0, next: 146 }, // 145
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 147 }, // 146
        Op::Const { dst: 0, value: 34, next: 148 }, // 147
        Op::Write { address: 0, value: 3, next: 149 }, // 148
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 150 }, // 149
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 151 }, // 150
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 152 }, // 151
        Op::Const { dst: 0, value: 35, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 1, value: 3, next: 155 }, // 154
        Op::Const { dst: 0, value: 16, next: 156 }, // 155
        Op::Write { address: 0, value: 1, next: 157 }, // 156
        Op::Const { dst: 0, value: 10, next: 158 }, // 157
        Op::Const { dst: 1, value: 1, next: 159 }, // 158
        Op::Const { dst: 2, value: 2, next: 160 }, // 159
        Op::Const { dst: 3, value: price, next: 161 }, // 160
        Op::TransferCompute { recipient: 2, amount: 3, next: 162 }, // 161
        Op::Write { address: 0, value: 1, next: 163 }, // 162
        Op::Read { dst: 1, address: 0, next: 164 }, // 163
        Op::Branch { test: 1, nonzero: 163, zero: 165 }, // 164
        Op::Const { dst: 0, value: 11, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 35, next: 168 }, // 167
        Op::Read { dst: 2, address: 0, next: 169 }, // 168
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 170 }, // 169
        Op::Branch { test: 3, nonzero: 244, zero: 171 }, // 170
        Op::Const { dst: 3, value: 0, next: 172 }, // 171
        Op::Const { dst: 0, value: 32, next: 173 }, // 172
        Op::Read { dst: 1, address: 0, next: 174 }, // 173
        Op::Const { dst: 0, value: 36, next: 175 }, // 174
        Op::Read { dst: 2, address: 0, next: 176 }, // 175
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 177 }, // 176
        Op::Branch { test: 3, nonzero: 190, zero: 178 }, // 177
        Op::Const { dst: 0, value: 33, next: 179 }, // 178
        Op::Read { dst: 1, address: 0, next: 180 }, // 179
        Op::Const { dst: 0, value: 37, next: 181 }, // 180
        Op::Read { dst: 2, address: 0, next: 182 }, // 181
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 190, zero: 184 }, // 183
        Op::Const { dst: 0, value: 34, next: 185 }, // 184
        Op::Read { dst: 1, address: 0, next: 186 }, // 185
        Op::Const { dst: 0, value: 38, next: 187 }, // 186
        Op::Read { dst: 2, address: 0, next: 188 }, // 187
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 189 }, // 188
        Op::Branch { test: 3, nonzero: 190, zero: 251 }, // 189
        Op::Const { dst: 1, value: 1, next: 191 }, // 190
        Op::Const { dst: 0, value: 30, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Const { dst: 0, value: 32, next: 194 }, // 193
        Op::Read { dst: 1, address: 0, next: 195 }, // 194
        Op::Const { dst: 0, value: 36, next: 196 }, // 195
        Op::Read { dst: 2, address: 0, next: 197 }, // 196
        Op::Const { dst: 0, value: 36, next: 198 }, // 197
        Op::Write { address: 0, value: 1, next: 199 }, // 198
        Op::Const { dst: 0, value: 33, next: 200 }, // 199
        Op::Read { dst: 1, address: 0, next: 201 }, // 200
        Op::Const { dst: 0, value: 37, next: 202 }, // 201
        Op::Read { dst: 2, address: 0, next: 203 }, // 202
        Op::Const { dst: 0, value: 37, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 0, value: 34, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 38, next: 208 }, // 207
        Op::Read { dst: 2, address: 0, next: 209 }, // 208
        Op::Const { dst: 0, value: 38, next: 210 }, // 209
        Op::Write { address: 0, value: 1, next: 211 }, // 210
        Op::Const { dst: 0, value: 34, next: 212 }, // 211
        Op::Read { dst: 3, address: 0, next: 213 }, // 212
        Op::Branch { test: 3, nonzero: 228, zero: 214 }, // 213
        Op::Const { dst: 0, value: 32, next: 215 }, // 214
        Op::Read { dst: 1, address: 0, next: 216 }, // 215
        Op::Const { dst: 0, value: 33, next: 217 }, // 216
        Op::Read { dst: 2, address: 0, next: 218 }, // 217
        Op::Const { dst: 0, value: 100, next: 219 }, // 218
        Op::Read { dst: 3, address: 0, next: 220 }, // 219
        Op::Write { address: 0, value: 1, next: 221 }, // 220
        Op::Const { dst: 3, value: 110, next: 222 }, // 221
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 223 }, // 222
        Op::Branch { test: 3, nonzero: 224, zero: 251 }, // 223
        Op::Const { dst: 3, value: 1, next: 225 }, // 224
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 226 }, // 225
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 227 }, // 226
        Op::Const { dst: 3, value: 0, next: 219 }, // 227
        Op::Const { dst: 0, value: 32, next: 229 }, // 228
        Op::Read { dst: 1, address: 0, next: 230 }, // 229
        Op::Const { dst: 0, value: 33, next: 231 }, // 230
        Op::Read { dst: 2, address: 0, next: 232 }, // 231
        Op::Const { dst: 0, value: 100, next: 233 }, // 232
        Op::Read { dst: 3, address: 0, next: 234 }, // 233
        Op::Write { address: 0, value: 1, next: 235 }, // 234
        Op::Const { dst: 3, value: 110, next: 236 }, // 235
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 237 }, // 236
        Op::Branch { test: 3, nonzero: 238, zero: 251 }, // 237
        Op::Const { dst: 3, value: 1, next: 239 }, // 238
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 240 }, // 239
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 241 }, // 240
        Op::Const { dst: 3, value: 34, next: 242 }, // 241
        Op::Read { dst: 3, address: 3, next: 243 }, // 242
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 233 }, // 243
        Op::Const { dst: 1, value: 1, next: 245 }, // 244
        Op::Const { dst: 0, value: 41, next: 246 }, // 245
        Op::Write { address: 0, value: 1, next: 247 }, // 246
        Op::Const { dst: 1, value: 3, next: 248 }, // 247
        Op::Const { dst: 0, value: 40, next: 249 }, // 248
        Op::Write { address: 0, value: 1, next: 250 }, // 249
        Op::Const { dst: 3, value: 0, next: 251 }, // 250
        Op::Const { dst: 0, value: 12, next: 252 }, // 251
        Op::Read { dst: 1, address: 0, next: 253 }, // 252
        Op::Const { dst: 0, value: 51, next: 254 }, // 253
        Op::Read { dst: 2, address: 0, next: 255 }, // 254
        Op::Const { dst: 0, value: 100, next: 256 }, // 255
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 257 }, // 256
        Op::Write { address: 0, value: 1, next: 258 }, // 257
        Op::Const { dst: 3, value: 0, next: 259 }, // 258
        Op::Const { dst: 0, value: 51, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 16, next: 262 }, // 261
        Op::Write { address: 0, value: 1, next: 263 }, // 262
        Op::Const { dst: 0, value: 10, next: 264 }, // 263
        Op::Const { dst: 1, value: 2, next: 265 }, // 264
        Op::Write { address: 0, value: 1, next: 266 }, // 265
        Op::Read { dst: 1, address: 0, next: 267 }, // 266
        Op::Branch { test: 1, nonzero: 266, zero: 268 }, // 267
        Op::Const { dst: 0, value: 11, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Branch { test: 1, nonzero: 271, zero: 52 }, // 270
        Op::Const { dst: 0, value: 12, next: 272 }, // 271
        Op::Read { dst: 1, address: 0, next: 273 }, // 272
        Op::Const { dst: 0, value: 13, next: 274 }, // 273
        Op::Write { address: 0, value: 1, next: 275 }, // 274
        Op::Const { dst: 1, value: 1, next: 276 }, // 275
        Op::Const { dst: 0, value: 14, next: 277 }, // 276
        Op::Write { address: 0, value: 1, next: 278 }, // 277
        Op::Const { dst: 3, value: 0, next: 44 }, // 278
    ],
    "shadow_adapt"|"shadow_force"|"shadow_credit_off"=>{
      let mut v=vec![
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
        Op::Const { dst: 0, value: 36, next: 14 }, // 13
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
        Op::Const { dst: 0, value: 36, next: 29 }, // 28
        Op::Read { dst: 2, address: 0, next: 30 }, // 29
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 37, next: 32 }, // 31
        Op::Write { address: 0, value: 2, next: 33 }, // 32
        Op::Const { dst: 0, value: 36, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 3, value: 110, next: 38 }, // 37
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 39 }, // 38
        Op::Branch { test: 3, nonzero: 40, zero: 44 }, // 39
        Op::Const { dst: 3, value: 1, next: 41 }, // 40
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 42 }, // 41
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 43 }, // 42
        Op::Const { dst: 3, value: 0, next: 36 }, // 43
        Op::Const { dst: 0, value: 51, next: 45 }, // 44
        Op::Read { dst: 2, address: 0, next: 46 }, // 45
        Op::Const { dst: 0, value: 100, next: 47 }, // 46
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 48 }, // 47
        Op::Read { dst: 1, address: 0, next: 49 }, // 48
        Op::Const { dst: 0, value: 12, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Const { dst: 3, value: 0, next: 259 }, // 51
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
        Op::Write { address: 0, value: 1, next: 279 }, // 67
        Op::Const { dst: 0, value: 40, next: 69 }, // 68
        Op::Read { dst: 1, address: 0, next: 70 }, // 69
        Op::Branch { test: 1, nonzero: 71, zero: 76 }, // 70
        Op::Const { dst: 3, value: 1, next: 72 }, // 71
        Op::Sub { dst: 1, lhs: 1, rhs: 3, next: 73 }, // 72
        Op::Const { dst: 0, value: 40, next: 74 }, // 73
        Op::Write { address: 0, value: 1, next: 75 }, // 74
        Op::Const { dst: 3, value: 0, next: 251 }, // 75
        Op::Const { dst: 0, value: 21, next: 77 }, // 76
        Op::Read { dst: 1, address: 0, next: 78 }, // 77
        Op::Const { dst: 0, value: 51, next: 79 }, // 78
        Op::Read { dst: 2, address: 0, next: 80 }, // 79
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 81 }, // 80
        Op::Branch { test: 3, nonzero: 82, zero: 251 }, // 81
        Op::Branch { test: 1, nonzero: 86, zero: 83 }, // 82
        Op::Const { dst: 0, value: 21, next: 84 }, // 83
        Op::Write { address: 0, value: 2, next: 85 }, // 84
        Op::Const { dst: 3, value: 0, next: 251 }, // 85
        Op::SenseOwnCredits { dst: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 300+4*price, next: 88 }, // 87
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 89 }, // 88
        Op::Branch { test: 3, nonzero: 251, zero: 283 }, // 89
        Op::Const { dst: 1, value: 0, next: 91 }, // 90
        Op::Const { dst: 0, value: 21, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 1, value: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 16, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 10, next: 97 }, // 96
        Op::Const { dst: 1, value: 1, next: 98 }, // 97
        Op::Const { dst: 2, value: 2, next: 99 }, // 98
        Op::Const { dst: 3, value: price, next: 100 }, // 99
        Op::TransferCompute { recipient: 2, amount: 3, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Read { dst: 1, address: 0, next: 103 }, // 102
        Op::Branch { test: 1, nonzero: 102, zero: 104 }, // 103
        Op::Const { dst: 0, value: 11, next: 105 }, // 104
        Op::Read { dst: 1, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 32, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 1, value: 1, next: 109 }, // 108
        Op::Const { dst: 0, value: 16, next: 110 }, // 109
        Op::Write { address: 0, value: 1, next: 111 }, // 110
        Op::Const { dst: 0, value: 10, next: 112 }, // 111
        Op::Const { dst: 1, value: 1, next: 113 }, // 112
        Op::Const { dst: 2, value: 2, next: 114 }, // 113
        Op::Const { dst: 3, value: price, next: 115 }, // 114
        Op::TransferCompute { recipient: 2, amount: 3, next: 116 }, // 115
        Op::Write { address: 0, value: 1, next: 117 }, // 116
        Op::Read { dst: 1, address: 0, next: 118 }, // 117
        Op::Branch { test: 1, nonzero: 117, zero: 119 }, // 118
        Op::Const { dst: 0, value: 11, next: 120 }, // 119
        Op::Read { dst: 1, address: 0, next: 121 }, // 120
        Op::Const { dst: 0, value: 32, next: 122 }, // 121
        Op::Read { dst: 2, address: 0, next: 123 }, // 122
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 0, value: 33, next: 125 }, // 124
        Op::Write { address: 0, value: 3, next: 126 }, // 125
        Op::Const { dst: 0, value: 35, next: 127 }, // 126
        Op::Write { address: 0, value: 1, next: 128 }, // 127
        Op::Const { dst: 1, value: 2, next: 129 }, // 128
        Op::Const { dst: 0, value: 16, next: 130 }, // 129
        Op::Write { address: 0, value: 1, next: 131 }, // 130
        Op::Const { dst: 0, value: 10, next: 132 }, // 131
        Op::Const { dst: 1, value: 1, next: 133 }, // 132
        Op::Const { dst: 2, value: 2, next: 134 }, // 133
        Op::Const { dst: 3, value: price, next: 135 }, // 134
        Op::TransferCompute { recipient: 2, amount: 3, next: 136 }, // 135
        Op::Write { address: 0, value: 1, next: 137 }, // 136
        Op::Read { dst: 1, address: 0, next: 138 }, // 137
        Op::Branch { test: 1, nonzero: 137, zero: 139 }, // 138
        Op::Const { dst: 0, value: 11, next: 140 }, // 139
        Op::Read { dst: 1, address: 0, next: 141 }, // 140
        Op::Const { dst: 0, value: 35, next: 142 }, // 141
        Op::Read { dst: 2, address: 0, next: 143 }, // 142
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 144 }, // 143
        Op::Const { dst: 0, value: 33, next: 145 }, // 144
        Op::Read { dst: 2, address: 0, next: 146 }, // 145
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 147 }, // 146
        Op::Const { dst: 0, value: 34, next: 148 }, // 147
        Op::Write { address: 0, value: 3, next: 149 }, // 148
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 150 }, // 149
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 151 }, // 150
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 152 }, // 151
        Op::Const { dst: 0, value: 35, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 1, value: 3, next: 155 }, // 154
        Op::Const { dst: 0, value: 16, next: 156 }, // 155
        Op::Write { address: 0, value: 1, next: 157 }, // 156
        Op::Const { dst: 0, value: 10, next: 158 }, // 157
        Op::Const { dst: 1, value: 1, next: 159 }, // 158
        Op::Const { dst: 2, value: 2, next: 160 }, // 159
        Op::Const { dst: 3, value: price, next: 161 }, // 160
        Op::TransferCompute { recipient: 2, amount: 3, next: 162 }, // 161
        Op::Write { address: 0, value: 1, next: 163 }, // 162
        Op::Read { dst: 1, address: 0, next: 164 }, // 163
        Op::Branch { test: 1, nonzero: 163, zero: 165 }, // 164
        Op::Const { dst: 0, value: 11, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 35, next: 168 }, // 167
        Op::Read { dst: 2, address: 0, next: 169 }, // 168
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 170 }, // 169
        Op::Branch { test: 3, nonzero: 244, zero: 171 }, // 170
        Op::Const { dst: 3, value: 0, next: 172 }, // 171
        Op::Const { dst: 0, value: 32, next: 173 }, // 172
        Op::Read { dst: 1, address: 0, next: 174 }, // 173
        Op::Const { dst: 0, value: 36, next: 175 }, // 174
        Op::Read { dst: 2, address: 0, next: 176 }, // 175
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 177 }, // 176
        Op::Branch { test: 3, nonzero: 190, zero: 178 }, // 177
        Op::Const { dst: 0, value: 33, next: 179 }, // 178
        Op::Read { dst: 1, address: 0, next: 180 }, // 179
        Op::Const { dst: 0, value: 37, next: 181 }, // 180
        Op::Read { dst: 2, address: 0, next: 182 }, // 181
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 190, zero: 184 }, // 183
        Op::Const { dst: 0, value: 34, next: 185 }, // 184
        Op::Read { dst: 1, address: 0, next: 186 }, // 185
        Op::Const { dst: 0, value: 38, next: 187 }, // 186
        Op::Read { dst: 2, address: 0, next: 188 }, // 187
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 189 }, // 188
        Op::Branch { test: 3, nonzero: 190, zero: 325 }, // 189
        Op::Const { dst: 1, value: 1, next: 191 }, // 190
        Op::Const { dst: 0, value: 30, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Const { dst: 0, value: 32, next: 194 }, // 193
        Op::Read { dst: 1, address: 0, next: 195 }, // 194
        Op::Const { dst: 0, value: 36, next: 196 }, // 195
        Op::Read { dst: 2, address: 0, next: 197 }, // 196
        Op::Const { dst: 0, value: 36, next: 198 }, // 197
        Op::Write { address: 0, value: 1, next: 199 }, // 198
        Op::Const { dst: 0, value: 33, next: 200 }, // 199
        Op::Read { dst: 1, address: 0, next: 201 }, // 200
        Op::Const { dst: 0, value: 37, next: 202 }, // 201
        Op::Read { dst: 2, address: 0, next: 203 }, // 202
        Op::Const { dst: 0, value: 37, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 0, value: 34, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 38, next: 208 }, // 207
        Op::Read { dst: 2, address: 0, next: 209 }, // 208
        Op::Const { dst: 0, value: 38, next: 210 }, // 209
        Op::Write { address: 0, value: 1, next: 211 }, // 210
        Op::Const { dst: 0, value: 34, next: 212 }, // 211
        Op::Read { dst: 3, address: 0, next: 213 }, // 212
        Op::Branch { test: 3, nonzero: 228, zero: 214 }, // 213
        Op::Const { dst: 0, value: 32, next: 215 }, // 214
        Op::Read { dst: 1, address: 0, next: 216 }, // 215
        Op::Const { dst: 0, value: 33, next: 217 }, // 216
        Op::Read { dst: 2, address: 0, next: 218 }, // 217
        Op::Const { dst: 0, value: 100, next: 219 }, // 218
        Op::Read { dst: 3, address: 0, next: 220 }, // 219
        Op::Write { address: 0, value: 1, next: 221 }, // 220
        Op::Const { dst: 3, value: 110, next: 222 }, // 221
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 223 }, // 222
        Op::Branch { test: 3, nonzero: 224, zero: 325 }, // 223
        Op::Const { dst: 3, value: 1, next: 225 }, // 224
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 226 }, // 225
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 227 }, // 226
        Op::Const { dst: 3, value: 0, next: 219 }, // 227
        Op::Const { dst: 0, value: 32, next: 229 }, // 228
        Op::Read { dst: 1, address: 0, next: 230 }, // 229
        Op::Const { dst: 0, value: 33, next: 231 }, // 230
        Op::Read { dst: 2, address: 0, next: 232 }, // 231
        Op::Const { dst: 0, value: 100, next: 233 }, // 232
        Op::Read { dst: 3, address: 0, next: 234 }, // 233
        Op::Write { address: 0, value: 1, next: 235 }, // 234
        Op::Const { dst: 3, value: 110, next: 236 }, // 235
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 237 }, // 236
        Op::Branch { test: 3, nonzero: 238, zero: 325 }, // 237
        Op::Const { dst: 3, value: 1, next: 239 }, // 238
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 240 }, // 239
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 241 }, // 240
        Op::Const { dst: 3, value: 34, next: 242 }, // 241
        Op::Read { dst: 3, address: 3, next: 243 }, // 242
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 233 }, // 243
        Op::Const { dst: 1, value: 1, next: 245 }, // 244
        Op::Const { dst: 0, value: 41, next: 246 }, // 245
        Op::Write { address: 0, value: 1, next: 247 }, // 246
        Op::Const { dst: 1, value: 3, next: 248 }, // 247
        Op::Const { dst: 0, value: 40, next: 249 }, // 248
        Op::Write { address: 0, value: 1, next: 250 }, // 249
        Op::Const { dst: 3, value: 0, next: 325 }, // 250
        Op::Const { dst: 0, value: 12, next: 252 }, // 251
        Op::Read { dst: 1, address: 0, next: 253 }, // 252
        Op::Const { dst: 0, value: 51, next: 254 }, // 253
        Op::Read { dst: 2, address: 0, next: 255 }, // 254
        Op::Const { dst: 0, value: 100, next: 256 }, // 255
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 257 }, // 256
        Op::Write { address: 0, value: 1, next: 258 }, // 257
        Op::Const { dst: 3, value: 0, next: 259 }, // 258
        Op::Const { dst: 0, value: 51, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 16, next: 262 }, // 261
        Op::Write { address: 0, value: 1, next: 263 }, // 262
        Op::Const { dst: 0, value: 10, next: 264 }, // 263
        Op::Const { dst: 1, value: 2, next: 265 }, // 264
        Op::Write { address: 0, value: 1, next: 266 }, // 265
        Op::Read { dst: 1, address: 0, next: 267 }, // 266
        Op::Branch { test: 1, nonzero: 266, zero: 268 }, // 267
        Op::Const { dst: 0, value: 11, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Branch { test: 1, nonzero: 334, zero: 52 }, // 270
        Op::Const { dst: 0, value: 12, next: 272 }, // 271
        Op::Read { dst: 1, address: 0, next: 273 }, // 272
        Op::Const { dst: 0, value: 13, next: 274 }, // 273
        Op::Write { address: 0, value: 1, next: 275 }, // 274
        Op::Const { dst: 1, value: 1, next: 276 }, // 275
        Op::Const { dst: 0, value: 14, next: 277 }, // 276
        Op::Write { address: 0, value: 1, next: 278 }, // 277
        Op::Const { dst: 3, value: 0, next: 44 }, // 278
        Op::Const { dst: 1, value: 1, next: 280 }, // 279
        Op::Const { dst: 0, value: 74, next: 281 }, // 280
        Op::Write { address: 0, value: 1, next: 282 }, // 281
        Op::Const { dst: 3, value: 0, next: 68 }, // 282
        Op::Const { dst: 0, value: 75, next: 284 }, // 283
        Op::Read { dst: 1, address: 0, next: 285 }, // 284
        Op::Branch { test: 1, nonzero: 286, zero: 304 }, // 285
        Op::Const { dst: 0, value: 73, next: 287 }, // 286
        Op::Read { dst: 1, address: 0, next: 288 }, // 287
        Op::Const { dst: 2, value: 0, next: 289 }, // 288
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 290 }, // 289
        Op::Branch { test: 3, nonzero: 291, zero: 304 }, // 290
        Op::Const { dst: 0, value: 72, next: 292 }, // 291
        Op::Read { dst: 1, address: 0, next: 293 }, // 292
        Op::Const { dst: 3, value: 1, next: 294 }, // 293
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 295 }, // 294
        Op::Const { dst: 0, value: 72, next: 296 }, // 295
        Op::Write { address: 0, value: 1, next: 297 }, // 296
        Op::Const { dst: 3, value: 4, next: 298 }, // 297
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 299 }, // 298
        Op::Branch { test: 3, nonzero: 300, zero: 304 }, // 299
        Op::Const { dst: 1, value: 1, next: 301 }, // 300
        Op::Const { dst: 0, value: 77, next: 302 }, // 301
        Op::Write { address: 0, value: 1, next: 303 }, // 302
        Op::Const { dst: 3, value: 0, next: 251 }, // 303
        Op::SenseOwnCredits { dst: 1, next: 305 }, // 304
        Op::Const { dst: 0, value: 79, next: 306 }, // 305
        Op::Write { address: 0, value: 1, next: 307 }, // 306
        Op::Const { dst: 2, value: 104, next: 308 }, // 307
        Op::Read { dst: 1, address: 2, next: 309 }, // 308
        Op::Const { dst: 0, value: 100, next: 310 }, // 309
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 311 }, // 310
        Op::Write { address: 0, value: 1, next: 312 }, // 311
        Op::Const { dst: 3, value: 110, next: 313 }, // 312
        Op::Sub { dst: 3, lhs: 2, rhs: 3, next: 314 }, // 313
        Op::Branch { test: 3, nonzero: 315, zero: 318 }, // 314
        Op::Const { dst: 3, value: 1, next: 316 }, // 315
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 317 }, // 316
        Op::Const { dst: 3, value: 0, next: 308 }, // 317
        Op::Const { dst: 1, value: 1, next: 319 }, // 318
        Op::Const { dst: 0, value: 75, next: 320 }, // 319
        Op::Write { address: 0, value: 1, next: 321 }, // 320
        Op::Const { dst: 1, value: 0, next: 322 }, // 321
        Op::Const { dst: 0, value: 72, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 3, value: 0, next: 90 }, // 324
        Op::SenseOwnCredits { dst: 2, next: 326 }, // 325
        Op::Const { dst: 0, value: 79, next: 327 }, // 326
        Op::Read { dst: 1, address: 0, next: 328 }, // 327
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 329 }, // 328
        Op::Const { dst: 0, value: 80, next: 330 }, // 329
        Op::Write { address: 0, value: 1, next: 331 }, // 330
        Op::Const { dst: 0, value: 73, next: 332 }, // 331
        Op::Write { address: 0, value: 1, next: 333 }, // 332
        Op::Const { dst: 3, value: 0, next: 251 }, // 333
        Op::Const { dst: 0, value: 75, next: 335 }, // 334
        Op::Read { dst: 1, address: 0, next: 336 }, // 335
        Op::Branch { test: 1, nonzero: 337, zero: 373 }, // 336
        Op::Const { dst: 0, value: 12, next: 338 }, // 337
        Op::Read { dst: 1, address: 0, next: 339 }, // 338
        Op::Const { dst: 0, value: 51, next: 340 }, // 339
        Op::Read { dst: 2, address: 0, next: 341 }, // 340
        Op::Const { dst: 0, value: 200, next: 342 }, // 341
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 343 }, // 342
        Op::Read { dst: 3, address: 0, next: 344 }, // 343
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Branch { test: 3, nonzero: 347, zero: 350 }, // 346
        Op::Const { dst: 0, value: 74, next: 348 }, // 347
        Op::Read { dst: 1, address: 0, next: 349 }, // 348
        Op::Branch { test: 1, nonzero: 373, zero: 353 }, // 349
        Op::Const { dst: 0, value: 74, next: 351 }, // 350
        Op::Read { dst: 1, address: 0, next: 352 }, // 351
        Op::Branch { test: 1, nonzero: 363, zero: 373 }, // 352
        Op::Const { dst: 0, value: 73, next: 354 }, // 353
        Op::Read { dst: 1, address: 0, next: 355 }, // 354
        Op::Const { dst: 2, value: price, next: 356 }, // 355
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 357 }, // 356
        Op::Const { dst: 0, value: 73, next: 358 }, // 357
        Op::Write { address: 0, value: 3, next: 359 }, // 358
        Op::Const { dst: 1, value: 1, next: 360 }, // 359
        Op::Const { dst: 0, value: 78, next: 361 }, // 360
        Op::Write { address: 0, value: 1, next: 362 }, // 361
        Op::Const { dst: 3, value: 0, next: 373 }, // 362
        Op::Const { dst: 0, value: 73, next: 364 }, // 363
        Op::Read { dst: 1, address: 0, next: 365 }, // 364
        Op::Const { dst: 2, value: price, next: 366 }, // 365
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 367 }, // 366
        Op::Const { dst: 0, value: 73, next: 368 }, // 367
        Op::Write { address: 0, value: 3, next: 369 }, // 368
        Op::Const { dst: 1, value: -1, next: 370 }, // 369
        Op::Const { dst: 0, value: 78, next: 371 }, // 370
        Op::Write { address: 0, value: 1, next: 372 }, // 371
        Op::Const { dst: 3, value: 0, next: 373 }, // 372
        Op::Const { dst: 1, value: 0, next: 374 }, // 373
        Op::Const { dst: 0, value: 74, next: 375 }, // 374
        Op::Write { address: 0, value: 1, next: 376 }, // 375
        Op::Const { dst: 3, value: 0, next: 271 }, // 376
      ];
      if mode=="shadow_force"{if let Op::Branch{nonzero,zero,..}=&mut v[290]{*nonzero=*zero;}}
      if mode=="shadow_credit_off"{v[358]=Op::Write{address:0,value:1,next:359};}
      v
    },
    _=>unreachable!()
    }
}
fn buyer(intercept:i64,reward:i64)->Vec<Op>{
    vec![
        Op::Const { dst: 0, value: 10, next: 1 }, // 0
        Op::Read { dst: 1, address: 0, next: 2 }, // 1
        Op::Branch { test: 1, nonzero: 3, zero: 1 }, // 2
        Op::Const { dst: 0, value: 16, next: 4 }, // 3
        Op::Read { dst: 2, address: 0, next: 5 }, // 4
        Op::Const { dst: 1, value: intercept, next: 6 }, // 5
        Op::Const { dst: 0, value: 53, next: 46 }, // 6
        Op::Branch { test: 2, nonzero: 8, zero: 12 }, // 7
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 47 }, // 8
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
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 50 }, // 45
        Op::Read { dst: 3, address: 0, next: 7 }, // 46
        Op::Const { dst: 0, value: 54, next: 48 }, // 47
        Op::Read { dst: 0, address: 0, next: 49 }, // 48
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 9 }, // 49
        Op::Const { dst: 0, value: 55, next: 51 },
        Op::Read { dst: 3, address: 0, next: 52 },
        Op::Branch { test: 3, nonzero: 53, zero: 19 },
        Op::Const { dst: 0, value: 16, next: 54 },
        Op::Read { dst: 2, address: 0, next: 55 },
        Op::Const { dst: 3, value: 9, next: 56 },
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 57 },
        Op::Branch { test: 0, nonzero: 19, zero: 58 },
        Op::Const { dst: 3, value: 11, next: 59 },
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 19 },
    ]
}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64,i64){
    let phase=i/16;
    let shift=[0,5,-3][phase];let slope=[a,-a,a+1][phase];
    match reg{
        "clean"=>(-1,0,a,0),"fixed"=>(7,0,a,0),"affine_shift"=>(-1,shift,slope,0),
        "quad_static"=>(-1,0,a,2),"quad_grow"=>(-1,0,a,[0,2,-2][phase]),
        "simplify"=>(-1,shift,slope,[2,0,0][phase]),
        "mixed"=>(-1,shift,slope,[0,-2,2][phase]),
        "quad_local"=>(7,shift,slope,[0,2,-2][phase]),
        "holdout_trap"=>(if phase==0{-1}else{3},shift,slope,[0,2,-2][phase]),
        "train_trap"=>(if phase==0{-1}else{1},shift,slope,[0,2,-2][phase]),
        "shared_trap"=>(if phase==0{-1}else{8},shift,slope,[0,2,-2][phase]),
        "alias"=>(-1,shift,slope,[0,2,-2][phase]),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2+(if x==e{7}else{0})+(if reg=="alias"&&i>=16&&x>=9{11}else{0})}
#[derive(Debug)]
struct Row{steps:u64,probes:u64,sales:u64,rejected:u64,correct:usize,peak:usize,producer:u64,buyer:u64,liquidity_stop:bool,trap:bool,repairs:u64,data_peak:usize,diagnostics:u64,rebuilds:u64,false_rebuilds:u64,upgraded:bool,upgrade_at:usize,upgrade_credit:u64,senses:u64,low_checks:u64,linear:u64,quadratic:u64,down:u64,failed:u64,alternate:u64,alias_bad:u64,evidence_checks:u64,provisional:u64,trials:u64,confirmations:u64,blocks:u64,learn_blocks:u64,switches:u64,measured:u64,diag_cost:i64,local_score:i64,learn_score:i64,saved:u64,extra:u64,skips:u64,shadow_checks:u64,debt:i64}
fn trial(mode:&str,a:i64,b:i64,reg:&str,schedule:&str,price:i64,reward:i64,initial:u64)->Row{
    let mut w=World::with_strict_capacity(64,512,640);
    let code=producer(mode,price);
    let p0=code.clone();
    w.load(Process::new(1,code,initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..48).map(|i|if schedule=="cycle"{4+(i*5)%7}else{4+((i/3)*5)%7}).collect();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,0);
    set(&mut w,51,xs[0]);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    let(mut trap,mut repairs)=(false,0_u64);
    let(mut diagnostics,mut rebuilds,mut false_rebuilds)=(0_u64,0_u64,0_u64);
    let(mut upgraded,mut upgrade_at,mut upgrade_credit,mut senses,mut low_checks)=(false,0_usize,0_u64,0_u64,0_u64);
    let(mut linear,mut quadratic,mut down)=(0_u64,0_u64,0_u64);
    let(mut failed,mut alternate,mut alias_bad)=(0_u64,0_u64,0_u64);
    let mut evidence_checks=0_u64;
    let(mut provisional,mut trials,mut confirmations)=(0_u64,0_u64,0_u64);
    let(mut blocks,mut learn_blocks,mut switches,mut measured)=(0_u64,0_u64,0_u64,0_u64);let mut diag_cost=0_i64;let mut last_policy=None;
    let(mut saved,mut extra,mut skips,mut shadow_checks)=(0_u64,0_u64,0_u64,0_u64);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();
        let (pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<90000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();
        assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=640);
        assert_eq!(w.available_compute_pool(),0);
        let ev=w.events().last().unwrap();
        if ev.process==1&&matches!(p0[pc0],Op::SenseOwnCredits{..}){senses+=1;}
        if mode.starts_with("boot")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:15,..})&&!upgraded{upgraded=true;upgrade_at=correct;upgrade_credit=pc;}
        if ev.process==1&&matches!(p0[pc0],Op::LessThan{..})&&p.registers[3]==1{low_checks+=1;}
        if (mode.starts_with("diagnose")||(mode.starts_with("layer")||mode.starts_with("boot")))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("diagnose")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:100,..})&&probes>2{
            rebuilds+=1;
            // Observer audit broad candidate from measured anchor and retained slope; not policy input.
            if (0..=10).any(|x| w.cell(23).unwrap_or(0)+w.cell(17).unwrap_or(0)*x!=target(x,a,b,reg,correct)){false_rebuilds+=1;}
        }
        if (mode.starts_with("layer")||mode.starts_with("boot"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:24,..}){
            rebuilds+=1;
            // Audit proposed global correction against broad environment shift, excluding local exception.
            let (_,d,_,_)=state(reg,correct,a);let actual=w.cell(24).unwrap_or(0);
            let proposed=if mode=="layer_off"{actual+w.cell(22).unwrap_or(0)}else{actual};
            if proposed!=d{false_rebuilds+=1;}
        }
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){
            rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);
            if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||c!=0{false_rebuilds+=1;}
        }
        if (mode.starts_with("degree")||mode.starts_with("robust")||mode=="cheap_cool"||mode.starts_with("compact")||mode.starts_with("prov")||mode.starts_with("econ")||mode.starts_with("shadow"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if (mode.starts_with("degree")||mode.starts_with("robust")||mode=="cheap_cool"||mode.starts_with("compact")||mode.starts_with("prov")||mode.starts_with("econ")||mode.starts_with("shadow"))&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){
            rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);
            if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{false_rebuilds+=1;}
            if w.cell(34).unwrap_or(0)==0{linear+=1;if w.cell(38).unwrap_or(0)!=0{down+=1;}}else{quadratic+=1;}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:41,value:1}){failed+=1;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:39,value:1}){alternate+=1;}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1})&&reg=="alias"&&correct>=16{
            // Observer audits nonlinear alias outside both validation windows, never policy input.
            let (b0,d0,c0)=(w.cell(32).unwrap(),w.cell(33).unwrap(),w.cell(34).unwrap_or(0));
            if (0..=10).any(|x|b0+d0*x+c0*x*(x-1)/2!=target(x,a,b,reg,correct)){alias_bad+=1;}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:47,value:1}){evidence_checks+=1;}
        if mode.starts_with("prov")&&ev.process==1{
            if matches!(&ev.kind,EventKind::CellWritten{key:44,value:1}){provisional+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:46,value:1}){trials+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:47,value} if *value>0){confirmations+=1;}
        }
        if mode.starts_with("econ")&&ev.process==1{
            if let EventKind::CellWritten{key:75,value}=&ev.kind{blocks+=1;assert!(*value==0||*value==1);if *value==1{learn_blocks+=1;}if last_policy.is_some()&&last_policy!=Some(*value){switches+=1;}last_policy=Some(*value);}
            if matches!(&ev.kind,EventKind::CellWritten{key:72|73,..}){measured+=1;}
            if let EventKind::CellWritten{key:80,value}=&ev.kind{assert!(*value>0);diag_cost+=*value;}
        }
        if mode.starts_with("shadow")&&ev.process==1{
            if let EventKind::CellWritten{key:80,value}=&ev.kind{assert!(*value>0);diag_cost+=*value;}
            if matches!(&ev.kind,EventKind::CellWritten{key:77,value:1}){skips+=1;}
            if let EventKind::CellWritten{key:78,value}=&ev.kind{if *value==1{saved+=1;}else{assert_eq!(*value,-1);extra+=1;}}
            if matches!(&ev.kind,EventKind::CellWritten{key,..} if (204..=210).contains(key))&&w.cell(75)==Some(1)&&pc0==345{shadow_checks+=1;}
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
            if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,i64::from(reg=="alias"&&correct>=16));}
        }
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,liquidity_stop:correct<48,trap,repairs,data_peak,diagnostics,rebuilds,false_rebuilds,upgraded,upgrade_at,upgrade_credit,senses,low_checks,linear,quadratic,down,failed,alternate,alias_bad,evidence_checks,provisional,trials,confirmations,blocks,learn_blocks,switches,measured,diag_cost,local_score:w.cell(72).unwrap_or(0),learn_score:w.cell(73).unwrap_or(0),saved,extra,skips,shadow_checks,debt:if mode.starts_with("shadow"){w.cell(73).unwrap_or(0)}else{0}}
}











#[test]
fn c38_r19_native_shadow_return(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","quad_grow","simplify","quad_local","holdout_trap","train_trap","shared_trap","alias"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [800,30000]{
                            for mode in ["direct","memo","table_repair","cheap_cool","shadow_adapt","shadow_force","shadow_credit_off"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,48);
                                    if reg=="clean"&&mode.starts_with("shadow"){assert_eq!(r.probes,2);assert_eq!(r.diag_cost,0);assert_eq!(r.shadow_checks,0);}
                                }
                                if mode.starts_with("shadow"){assert!(r.saved+r.extra<=r.shadow_checks);}
                                if mode=="shadow_force"{assert_eq!(r.skips,0);}
                                println!("a={a} reg={reg} schedule={schedule} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
