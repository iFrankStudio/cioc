//! C38-R20 native knowledge reuse scale and lazy materialization. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B:u64=300000;
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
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
        Op::Const { dst: 3, value: 103+width, next: 36 }, // 35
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
        Op::Const { dst: 3, value: 103+width, next: 38 }, // 37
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
        Op::Const { dst: 3, value: 103+width, next: 222 }, // 221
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
        Op::Const { dst: 3, value: 103+width, next: 236 }, // 235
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
    "lazy_refit"=>vec![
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
        Op::Write { address: 0, value: 2, next: 230 }, // 32
        Op::Const { dst: 0, value: 51, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 16, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 0, value: 10, next: 38 }, // 37
        Op::Const { dst: 1, value: 1, next: 39 }, // 38
        Op::Const { dst: 2, value: 2, next: 40 }, // 39
        Op::Const { dst: 3, value: price, next: 41 }, // 40
        Op::TransferCompute { recipient: 2, amount: 3, next: 42 }, // 41
        Op::Write { address: 0, value: 1, next: 43 }, // 42
        Op::Read { dst: 1, address: 0, next: 44 }, // 43
        Op::Branch { test: 1, nonzero: 43, zero: 45 }, // 44
        Op::Const { dst: 0, value: 11, next: 46 }, // 45
        Op::Read { dst: 1, address: 0, next: 47 }, // 46
        Op::Const { dst: 0, value: 12, next: 48 }, // 47
        Op::Write { address: 0, value: 1, next: 49 }, // 48
        Op::Const { dst: 0, value: 40, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Branch { test: 1, nonzero: 52, zero: 57 }, // 51
        Op::Const { dst: 3, value: 1, next: 53 }, // 52
        Op::Sub { dst: 1, lhs: 1, rhs: 3, next: 54 }, // 53
        Op::Const { dst: 0, value: 40, next: 55 }, // 54
        Op::Write { address: 0, value: 1, next: 56 }, // 55
        Op::Const { dst: 3, value: 0, next: 202 }, // 56
        Op::Const { dst: 0, value: 21, next: 58 }, // 57
        Op::Read { dst: 1, address: 0, next: 59 }, // 58
        Op::Const { dst: 0, value: 51, next: 60 }, // 59
        Op::Read { dst: 2, address: 0, next: 61 }, // 60
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 62 }, // 61
        Op::Branch { test: 3, nonzero: 63, zero: 202 }, // 62
        Op::Branch { test: 1, nonzero: 67, zero: 64 }, // 63
        Op::Const { dst: 0, value: 21, next: 65 }, // 64
        Op::Write { address: 0, value: 2, next: 66 }, // 65
        Op::Const { dst: 3, value: 0, next: 202 }, // 66
        Op::SenseOwnCredits { dst: 1, next: 68 }, // 67
        Op::Const { dst: 2, value: 300+4*price, next: 69 }, // 68
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 70 }, // 69
        Op::Branch { test: 3, nonzero: 202, zero: 71 }, // 70
        Op::Const { dst: 1, value: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 21, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 1, value: 0, next: 75 }, // 74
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
        Op::Const { dst: 0, value: 32, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Const { dst: 1, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 16, next: 91 }, // 90
        Op::Write { address: 0, value: 1, next: 92 }, // 91
        Op::Const { dst: 0, value: 10, next: 93 }, // 92
        Op::Const { dst: 1, value: 1, next: 94 }, // 93
        Op::Const { dst: 2, value: 2, next: 95 }, // 94
        Op::Const { dst: 3, value: price, next: 96 }, // 95
        Op::TransferCompute { recipient: 2, amount: 3, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Read { dst: 1, address: 0, next: 99 }, // 98
        Op::Branch { test: 1, nonzero: 98, zero: 100 }, // 99
        Op::Const { dst: 0, value: 11, next: 101 }, // 100
        Op::Read { dst: 1, address: 0, next: 102 }, // 101
        Op::Const { dst: 0, value: 32, next: 103 }, // 102
        Op::Read { dst: 2, address: 0, next: 104 }, // 103
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 105 }, // 104
        Op::Const { dst: 0, value: 33, next: 106 }, // 105
        Op::Write { address: 0, value: 3, next: 107 }, // 106
        Op::Const { dst: 0, value: 35, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Const { dst: 1, value: 2, next: 110 }, // 109
        Op::Const { dst: 0, value: 16, next: 111 }, // 110
        Op::Write { address: 0, value: 1, next: 112 }, // 111
        Op::Const { dst: 0, value: 10, next: 113 }, // 112
        Op::Const { dst: 1, value: 1, next: 114 }, // 113
        Op::Const { dst: 2, value: 2, next: 115 }, // 114
        Op::Const { dst: 3, value: price, next: 116 }, // 115
        Op::TransferCompute { recipient: 2, amount: 3, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Read { dst: 1, address: 0, next: 119 }, // 118
        Op::Branch { test: 1, nonzero: 118, zero: 120 }, // 119
        Op::Const { dst: 0, value: 11, next: 121 }, // 120
        Op::Read { dst: 1, address: 0, next: 122 }, // 121
        Op::Const { dst: 0, value: 35, next: 123 }, // 122
        Op::Read { dst: 2, address: 0, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 125 }, // 124
        Op::Const { dst: 0, value: 33, next: 126 }, // 125
        Op::Read { dst: 2, address: 0, next: 127 }, // 126
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 128 }, // 127
        Op::Const { dst: 0, value: 34, next: 129 }, // 128
        Op::Write { address: 0, value: 3, next: 130 }, // 129
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 131 }, // 130
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 132 }, // 131
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 133 }, // 132
        Op::Const { dst: 0, value: 35, next: 134 }, // 133
        Op::Write { address: 0, value: 1, next: 135 }, // 134
        Op::Const { dst: 1, value: 3, next: 136 }, // 135
        Op::Const { dst: 0, value: 16, next: 137 }, // 136
        Op::Write { address: 0, value: 1, next: 138 }, // 137
        Op::Const { dst: 0, value: 10, next: 139 }, // 138
        Op::Const { dst: 1, value: 1, next: 140 }, // 139
        Op::Const { dst: 2, value: 2, next: 141 }, // 140
        Op::Const { dst: 3, value: price, next: 142 }, // 141
        Op::TransferCompute { recipient: 2, amount: 3, next: 143 }, // 142
        Op::Write { address: 0, value: 1, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Branch { test: 1, nonzero: 144, zero: 146 }, // 145
        Op::Const { dst: 0, value: 11, next: 147 }, // 146
        Op::Read { dst: 1, address: 0, next: 148 }, // 147
        Op::Const { dst: 0, value: 35, next: 149 }, // 148
        Op::Read { dst: 2, address: 0, next: 150 }, // 149
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 151 }, // 150
        Op::Branch { test: 3, nonzero: 195, zero: 152 }, // 151
        Op::Const { dst: 3, value: 0, next: 153 }, // 152
        Op::Const { dst: 0, value: 32, next: 154 }, // 153
        Op::Read { dst: 1, address: 0, next: 155 }, // 154
        Op::Const { dst: 0, value: 36, next: 156 }, // 155
        Op::Read { dst: 2, address: 0, next: 157 }, // 156
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 158 }, // 157
        Op::Branch { test: 3, nonzero: 171, zero: 159 }, // 158
        Op::Const { dst: 0, value: 33, next: 160 }, // 159
        Op::Read { dst: 1, address: 0, next: 161 }, // 160
        Op::Const { dst: 0, value: 37, next: 162 }, // 161
        Op::Read { dst: 2, address: 0, next: 163 }, // 162
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 164 }, // 163
        Op::Branch { test: 3, nonzero: 171, zero: 165 }, // 164
        Op::Const { dst: 0, value: 34, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 38, next: 168 }, // 167
        Op::Read { dst: 2, address: 0, next: 169 }, // 168
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 170 }, // 169
        Op::Branch { test: 3, nonzero: 171, zero: 202 }, // 170
        Op::Const { dst: 1, value: 1, next: 172 }, // 171
        Op::Const { dst: 0, value: 30, next: 173 }, // 172
        Op::Write { address: 0, value: 1, next: 174 }, // 173
        Op::Const { dst: 0, value: 32, next: 175 }, // 174
        Op::Read { dst: 1, address: 0, next: 176 }, // 175
        Op::Const { dst: 0, value: 36, next: 177 }, // 176
        Op::Read { dst: 2, address: 0, next: 178 }, // 177
        Op::Const { dst: 0, value: 36, next: 179 }, // 178
        Op::Write { address: 0, value: 1, next: 180 }, // 179
        Op::Const { dst: 0, value: 33, next: 181 }, // 180
        Op::Read { dst: 1, address: 0, next: 182 }, // 181
        Op::Const { dst: 0, value: 37, next: 183 }, // 182
        Op::Read { dst: 2, address: 0, next: 184 }, // 183
        Op::Const { dst: 0, value: 37, next: 185 }, // 184
        Op::Write { address: 0, value: 1, next: 186 }, // 185
        Op::Const { dst: 0, value: 34, next: 187 }, // 186
        Op::Read { dst: 1, address: 0, next: 188 }, // 187
        Op::Const { dst: 0, value: 38, next: 189 }, // 188
        Op::Read { dst: 2, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 38, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 34, next: 193 }, // 192
        Op::Read { dst: 3, address: 0, next: 194 }, // 193
        Op::Branch { test: 3, nonzero: 234, zero: 234 }, // 194
        Op::Const { dst: 1, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 41, next: 197 }, // 196
        Op::Write { address: 0, value: 1, next: 198 }, // 197
        Op::Const { dst: 1, value: 3, next: 199 }, // 198
        Op::Const { dst: 0, value: 40, next: 200 }, // 199
        Op::Write { address: 0, value: 1, next: 201 }, // 200
        Op::Const { dst: 3, value: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 12, next: 203 }, // 202
        Op::Read { dst: 1, address: 0, next: 204 }, // 203
        Op::Const { dst: 0, value: 51, next: 205 }, // 204
        Op::Read { dst: 2, address: 0, next: 206 }, // 205
        Op::Const { dst: 0, value: 100, next: 207 }, // 206
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 272 }, // 208
        Op::Const { dst: 3, value: 0, next: 210 }, // 209
        Op::Const { dst: 0, value: 51, next: 211 }, // 210
        Op::Read { dst: 1, address: 0, next: 212 }, // 211
        Op::Const { dst: 0, value: 16, next: 213 }, // 212
        Op::Write { address: 0, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 10, next: 215 }, // 214
        Op::Const { dst: 1, value: 2, next: 216 }, // 215
        Op::Write { address: 0, value: 1, next: 217 }, // 216
        Op::Read { dst: 1, address: 0, next: 218 }, // 217
        Op::Branch { test: 1, nonzero: 217, zero: 219 }, // 218
        Op::Const { dst: 0, value: 11, next: 220 }, // 219
        Op::Read { dst: 1, address: 0, next: 221 }, // 220
        Op::Branch { test: 1, nonzero: 222, zero: 33 }, // 221
        Op::Const { dst: 0, value: 12, next: 223 }, // 222
        Op::Read { dst: 1, address: 0, next: 224 }, // 223
        Op::Const { dst: 0, value: 13, next: 225 }, // 224
        Op::Write { address: 0, value: 1, next: 226 }, // 225
        Op::Const { dst: 1, value: 1, next: 227 }, // 226
        Op::Const { dst: 0, value: 14, next: 228 }, // 227
        Op::Write { address: 0, value: 1, next: 229 }, // 228
        Op::Const { dst: 3, value: 0, next: 241 }, // 229
        Op::Const { dst: 1, value: 1, next: 231 }, // 230
        Op::Const { dst: 0, value: 39, next: 232 }, // 231
        Op::Write { address: 0, value: 1, next: 233 }, // 232
        Op::Const { dst: 3, value: 0, next: 241 }, // 233
        Op::Const { dst: 0, value: 39, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 3, value: 1, next: 237 }, // 236
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 238 }, // 237
        Op::Const { dst: 0, value: 39, next: 239 }, // 238
        Op::Write { address: 0, value: 1, next: 240 }, // 239
        Op::Const { dst: 3, value: 0, next: 202 }, // 240
        Op::Const { dst: 0, value: 51, next: 242 }, // 241
        Op::Read { dst: 2, address: 0, next: 243 }, // 242
        Op::Const { dst: 0, value: 200, next: 244 }, // 243
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 39, next: 247 }, // 246
        Op::Read { dst: 3, address: 0, next: 248 }, // 247
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 249 }, // 248
        Op::Branch { test: 3, nonzero: 256, zero: 250 }, // 249
        Op::Const { dst: 0, value: 100, next: 251 }, // 250
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 252 }, // 251
        Op::Read { dst: 1, address: 0, next: 253 }, // 252
        Op::Const { dst: 0, value: 12, next: 254 }, // 253
        Op::Write { address: 0, value: 1, next: 255 }, // 254
        Op::Const { dst: 3, value: 0, next: 210 }, // 255
        Op::Const { dst: 0, value: 36, next: 257 }, // 256
        Op::Read { dst: 1, address: 0, next: 258 }, // 257
        Op::Const { dst: 0, value: 37, next: 259 }, // 258
        Op::Read { dst: 2, address: 0, next: 260 }, // 259
        Op::Const { dst: 0, value: 51, next: 261 }, // 260
        Op::Read { dst: 3, address: 0, next: 262 }, // 261
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 263 }, // 262
        Op::Const { dst: 0, value: 38, next: 264 }, // 263
        Op::Read { dst: 0, address: 0, next: 265 }, // 264
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 266 }, // 265
        Op::Const { dst: 0, value: 1, next: 267 }, // 266
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 268 }, // 267
        Op::Branch { test: 3, nonzero: 262, zero: 269 }, // 268
        Op::Const { dst: 0, value: 12, next: 270 }, // 269
        Op::Write { address: 0, value: 1, next: 271 }, // 270
        Op::Const { dst: 3, value: 0, next: 202 }, // 271
        Op::Const { dst: 0, value: 51, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Const { dst: 0, value: 200, next: 275 }, // 274
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 276 }, // 275
        Op::Const { dst: 3, value: 39, next: 277 }, // 276
        Op::Read { dst: 3, address: 3, next: 278 }, // 277
        Op::Write { address: 0, value: 3, next: 279 }, // 278
        Op::Const { dst: 3, value: 0, next: 210 }, // 279
    ],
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
    let phase=match reg{"slow"=>(i/48)%3,"fast"=>(i/8)%3,_=>0};
    match reg{
        "affine"=>(-1,0,a,0),"quadratic"=>(-1,0,a,2),
        "slow"|"fast"=>(-1,[0,5,-3][phase],[a,-a,a+1][phase],[0,2,-2][phase]),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(_,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2}

#[derive(Debug)]
struct Row{steps:u64,probes:u64,sales:u64,rejected:u64,correct:usize,peak:usize,producer:u64,buyer:u64,trap:bool,data_peak:usize,diagnostics:u64,rebuilds:u64,bad:u64}
fn trial(mode:&str,a:i64,b:i64,reg:&str,price:i64,reward:i64,initial:u64,width:i64,horizon:usize)->Row{
    let mut w=World::with_strict_capacity(128,512,640);
    let p0=producer(mode,price,width);
    w.load(Process::new(1,p0.clone(),initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..horizon).map(|i|4+(i as i64*5)%width).collect();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,51,xs[0]);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    let(mut diagnostics,mut rebuilds,mut bad)=(0_u64,0_u64,0_u64);let mut trap=false;
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();let(pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<600000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));assert_eq!(w.available_compute_pool(),0);
        peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=640);
        let ev=w.events().last().unwrap();
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);}
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);}
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if (mode=="cheap_cool"||mode=="lazy_refit")&&ev.process==1{
            if matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{bad+=1;}}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){correct+=1;if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);}}
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,trap,data_peak,diagnostics,rebuilds,bad}
}
#[test]
fn c38_r20_native_reuse_scale(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","quadratic","slow","fast"]{
            for width in [7,14,28]{for horizon in [48,144]{for price in [6,100]{
                for initial in [800,30000]{let reward=360;
                    for mode in ["direct","memo","table_repair","cheap_cool","lazy_refit"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon);
                        if initial==30000{assert_eq!(r.correct,horizon);}
                        if reg=="affine"&&initial==30000&&["table_repair","cheap_cool","lazy_refit"].contains(&mode){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                        assert_eq!(r.bad,0);
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} reward={reward} initial={initial} mode={mode} {r:?}");
                    }
                }
            }}}
        }
    }
}
