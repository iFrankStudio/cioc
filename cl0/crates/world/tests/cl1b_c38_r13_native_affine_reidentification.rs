//! C38-R13 native affine re-identification under slope changes. All actor operations are ordinary CIL.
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
    "layer_budget"=>vec![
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
        Op::Branch { test: 3, nonzero: 38, zero: 199 }, // 37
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
        Op::Branch { test: 3, nonzero: 229, zero: 162 }, // 87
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
        Op::Const { dst: 3, value: 0, next: 225 }, // 178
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
        Op::Const { dst: 3, value: 0, next: 199 }, // 198
        Op::Const { dst: 0, value: 29, next: 200 }, // 199
        Op::Read { dst: 1, address: 0, next: 201 }, // 200
        Op::Branch { test: 1, nonzero: 210, zero: 202 }, // 201
        Op::Const { dst: 0, value: 51, next: 203 }, // 202
        Op::Read { dst: 2, address: 0, next: 204 }, // 203
        Op::Const { dst: 0, value: 100, next: 205 }, // 204
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 12, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 3, value: 0, next: 179 }, // 209
        Op::Const { dst: 0, value: 51, next: 211 }, // 210
        Op::Read { dst: 2, address: 0, next: 212 }, // 211
        Op::Const { dst: 0, value: 100, next: 213 }, // 212
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 214 }, // 213
        Op::Read { dst: 1, address: 0, next: 215 }, // 214
        Op::Const { dst: 0, value: 24, next: 216 }, // 215
        Op::Read { dst: 3, address: 0, next: 217 }, // 216
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 218 }, // 217
        Op::Const { dst: 0, value: 200, next: 219 }, // 218
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 220 }, // 219
        Op::Read { dst: 2, address: 0, next: 221 }, // 220
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 222 }, // 221
        Op::Const { dst: 0, value: 12, next: 223 }, // 222
        Op::Write { address: 0, value: 1, next: 224 }, // 223
        Op::Const { dst: 3, value: 0, next: 179 }, // 224
        Op::Const { dst: 1, value: 1, next: 226 }, // 225
        Op::Const { dst: 0, value: 29, next: 227 }, // 226
        Op::Write { address: 0, value: 1, next: 228 }, // 227
        Op::Const { dst: 3, value: 0, next: 179 }, // 228
        Op::SenseOwnCredits { dst: 1, next: 230 }, // 229
        Op::Const { dst: 2, value: 220+3*price, next: 231 }, // 230
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 232 }, // 231
        Op::Branch { test: 3, nonzero: 162, zero: 88 }, // 232
    ],
    "refit_trigger"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 262 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 16, next: 52 }, // 51
        Op::Write { address: 0, value: 1, next: 53 }, // 52
        Op::Const { dst: 0, value: 10, next: 54 }, // 53
        Op::Const { dst: 1, value: 1, next: 55 }, // 54
        Op::Const { dst: 2, value: 2, next: 56 }, // 55
        Op::Const { dst: 3, value: price, next: 57 }, // 56
        Op::TransferCompute { recipient: 2, amount: 3, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Branch { test: 1, nonzero: 59, zero: 61 }, // 60
        Op::Const { dst: 0, value: 11, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Const { dst: 0, value: 12, next: 64 }, // 63
        Op::Write { address: 0, value: 1, next: 65 }, // 64
        Op::Const { dst: 0, value: 21, next: 66 }, // 65
        Op::Read { dst: 1, address: 0, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 70 }, // 69
        Op::Branch { test: 3, nonzero: 71, zero: 254 }, // 70
        Op::Branch { test: 1, nonzero: 75, zero: 72 }, // 71
        Op::Const { dst: 0, value: 21, next: 73 }, // 72
        Op::Write { address: 0, value: 2, next: 74 }, // 73
        Op::Const { dst: 3, value: 0, next: 254 }, // 74
        Op::SenseOwnCredits { dst: 1, next: 76 }, // 75
        Op::Const { dst: 2, value: 300+6*price, next: 77 }, // 76
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 78 }, // 77
        Op::Branch { test: 3, nonzero: 254, zero: 79 }, // 78
        Op::Const { dst: 1, value: 0, next: 80 }, // 79
        Op::Const { dst: 0, value: 21, next: 81 }, // 80
        Op::Write { address: 0, value: 1, next: 82 }, // 81
        Op::Const { dst: 1, value: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 16, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 10, next: 86 }, // 85
        Op::Const { dst: 1, value: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 2, next: 88 }, // 87
        Op::Const { dst: 3, value: price, next: 89 }, // 88
        Op::TransferCompute { recipient: 2, amount: 3, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Branch { test: 1, nonzero: 91, zero: 93 }, // 92
        Op::Const { dst: 0, value: 11, next: 94 }, // 93
        Op::Read { dst: 1, address: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 35, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 1, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 16, next: 99 }, // 98
        Op::Write { address: 0, value: 1, next: 100 }, // 99
        Op::Const { dst: 0, value: 10, next: 101 }, // 100
        Op::Const { dst: 1, value: 1, next: 102 }, // 101
        Op::Const { dst: 2, value: 2, next: 103 }, // 102
        Op::Const { dst: 3, value: price, next: 104 }, // 103
        Op::TransferCompute { recipient: 2, amount: 3, next: 105 }, // 104
        Op::Write { address: 0, value: 1, next: 106 }, // 105
        Op::Read { dst: 1, address: 0, next: 107 }, // 106
        Op::Branch { test: 1, nonzero: 106, zero: 108 }, // 107
        Op::Const { dst: 0, value: 11, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Const { dst: 0, value: 35, next: 111 }, // 110
        Op::Read { dst: 2, address: 0, next: 112 }, // 111
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Write { address: 0, value: 3, next: 115 }, // 114
        Op::Const { dst: 0, value: 32, next: 116 }, // 115
        Op::Write { address: 0, value: 2, next: 117 }, // 116
        Op::Const { dst: 1, value: 2, next: 118 }, // 117
        Op::Const { dst: 0, value: 16, next: 119 }, // 118
        Op::Write { address: 0, value: 1, next: 120 }, // 119
        Op::Const { dst: 0, value: 10, next: 121 }, // 120
        Op::Const { dst: 1, value: 1, next: 122 }, // 121
        Op::Const { dst: 2, value: 2, next: 123 }, // 122
        Op::Const { dst: 3, value: price, next: 124 }, // 123
        Op::TransferCompute { recipient: 2, amount: 3, next: 125 }, // 124
        Op::Write { address: 0, value: 1, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Branch { test: 1, nonzero: 126, zero: 128 }, // 127
        Op::Const { dst: 0, value: 11, next: 129 }, // 128
        Op::Read { dst: 1, address: 0, next: 130 }, // 129
        Op::Const { dst: 0, value: 35, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 1, value: 3, next: 133 }, // 132
        Op::Const { dst: 0, value: 16, next: 134 }, // 133
        Op::Write { address: 0, value: 1, next: 135 }, // 134
        Op::Const { dst: 0, value: 10, next: 136 }, // 135
        Op::Const { dst: 1, value: 1, next: 137 }, // 136
        Op::Const { dst: 2, value: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: price, next: 139 }, // 138
        Op::TransferCompute { recipient: 2, amount: 3, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Read { dst: 1, address: 0, next: 142 }, // 141
        Op::Branch { test: 1, nonzero: 141, zero: 143 }, // 142
        Op::Const { dst: 0, value: 11, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 35, next: 146 }, // 145
        Op::Read { dst: 2, address: 0, next: 147 }, // 146
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 148 }, // 147
        Op::Const { dst: 0, value: 37, next: 149 }, // 148
        Op::Write { address: 0, value: 3, next: 150 }, // 149
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 151 }, // 150
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 152 }, // 151
        Op::Const { dst: 0, value: 36, next: 153 }, // 152
        Op::Write { address: 0, value: 2, next: 154 }, // 153
        Op::Const { dst: 0, value: 32, next: 155 }, // 154
        Op::Read { dst: 1, address: 0, next: 156 }, // 155
        Op::Const { dst: 0, value: 36, next: 157 }, // 156
        Op::Read { dst: 2, address: 0, next: 158 }, // 157
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 159 }, // 158
        Op::Branch { test: 3, nonzero: 166, zero: 160 }, // 159
        Op::Const { dst: 0, value: 33, next: 161 }, // 160
        Op::Read { dst: 1, address: 0, next: 162 }, // 161
        Op::Const { dst: 0, value: 37, next: 163 }, // 162
        Op::Read { dst: 2, address: 0, next: 164 }, // 163
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 165 }, // 164
        Op::Branch { test: 3, nonzero: 166, zero: 238 }, // 165
        Op::Const { dst: 1, value: 4, next: 167 }, // 166
        Op::Const { dst: 0, value: 16, next: 168 }, // 167
        Op::Write { address: 0, value: 1, next: 169 }, // 168
        Op::Const { dst: 0, value: 10, next: 170 }, // 169
        Op::Const { dst: 1, value: 1, next: 171 }, // 170
        Op::Const { dst: 2, value: 2, next: 172 }, // 171
        Op::Const { dst: 3, value: price, next: 173 }, // 172
        Op::TransferCompute { recipient: 2, amount: 3, next: 174 }, // 173
        Op::Write { address: 0, value: 1, next: 175 }, // 174
        Op::Read { dst: 1, address: 0, next: 176 }, // 175
        Op::Branch { test: 1, nonzero: 175, zero: 177 }, // 176
        Op::Const { dst: 0, value: 11, next: 178 }, // 177
        Op::Read { dst: 1, address: 0, next: 179 }, // 178
        Op::Const { dst: 0, value: 35, next: 180 }, // 179
        Op::Write { address: 0, value: 1, next: 181 }, // 180
        Op::Const { dst: 1, value: 5, next: 182 }, // 181
        Op::Const { dst: 0, value: 16, next: 183 }, // 182
        Op::Write { address: 0, value: 1, next: 184 }, // 183
        Op::Const { dst: 0, value: 10, next: 185 }, // 184
        Op::Const { dst: 1, value: 1, next: 186 }, // 185
        Op::Const { dst: 2, value: 2, next: 187 }, // 186
        Op::Const { dst: 3, value: price, next: 188 }, // 187
        Op::TransferCompute { recipient: 2, amount: 3, next: 189 }, // 188
        Op::Write { address: 0, value: 1, next: 190 }, // 189
        Op::Read { dst: 1, address: 0, next: 191 }, // 190
        Op::Branch { test: 1, nonzero: 190, zero: 192 }, // 191
        Op::Const { dst: 0, value: 11, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 35, next: 195 }, // 194
        Op::Read { dst: 2, address: 0, next: 196 }, // 195
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 197 }, // 196
        Op::Const { dst: 0, value: 39, next: 198 }, // 197
        Op::Write { address: 0, value: 3, next: 199 }, // 198
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 200 }, // 199
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 201 }, // 200
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 202 }, // 201
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 203 }, // 202
        Op::Const { dst: 0, value: 38, next: 204 }, // 203
        Op::Write { address: 0, value: 2, next: 205 }, // 204
        Op::Const { dst: 0, value: 32, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 38, next: 208 }, // 207
        Op::Read { dst: 2, address: 0, next: 209 }, // 208
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 210 }, // 209
        Op::Branch { test: 3, nonzero: 217, zero: 211 }, // 210
        Op::Const { dst: 0, value: 33, next: 212 }, // 211
        Op::Read { dst: 1, address: 0, next: 213 }, // 212
        Op::Const { dst: 0, value: 39, next: 214 }, // 213
        Op::Read { dst: 2, address: 0, next: 215 }, // 214
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 216 }, // 215
        Op::Branch { test: 3, nonzero: 217, zero: 238 }, // 216
        Op::Const { dst: 0, value: 36, next: 218 }, // 217
        Op::Read { dst: 1, address: 0, next: 219 }, // 218
        Op::Const { dst: 0, value: 38, next: 220 }, // 219
        Op::Read { dst: 2, address: 0, next: 221 }, // 220
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 222 }, // 221
        Op::Branch { test: 3, nonzero: 254, zero: 223 }, // 222
        Op::Const { dst: 0, value: 37, next: 224 }, // 223
        Op::Read { dst: 1, address: 0, next: 225 }, // 224
        Op::Const { dst: 0, value: 39, next: 226 }, // 225
        Op::Read { dst: 2, address: 0, next: 227 }, // 226
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 228 }, // 227
        Op::Branch { test: 3, nonzero: 254, zero: 229 }, // 228
        Op::Const { dst: 0, value: 36, next: 230 }, // 229
        Op::Read { dst: 1, address: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 32, next: 232 }, // 231
        Op::Write { address: 0, value: 1, next: 233 }, // 232
        Op::Const { dst: 0, value: 37, next: 234 }, // 233
        Op::Read { dst: 1, address: 0, next: 235 }, // 234
        Op::Const { dst: 0, value: 33, next: 236 }, // 235
        Op::Write { address: 0, value: 1, next: 237 }, // 236
        Op::Const { dst: 3, value: 0, next: 238 }, // 237
        Op::Const { dst: 1, value: 1, next: 239 }, // 238
        Op::Const { dst: 0, value: 30, next: 240 }, // 239
        Op::Write { address: 0, value: 1, next: 241 }, // 240
        Op::Const { dst: 0, value: 32, next: 242 }, // 241
        Op::Read { dst: 1, address: 0, next: 243 }, // 242
        Op::Const { dst: 0, value: 33, next: 244 }, // 243
        Op::Read { dst: 2, address: 0, next: 245 }, // 244
        Op::Const { dst: 0, value: 100, next: 246 }, // 245
        Op::Read { dst: 3, address: 0, next: 247 }, // 246
        Op::Write { address: 0, value: 1, next: 248 }, // 247
        Op::Const { dst: 3, value: 110, next: 249 }, // 248
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 250 }, // 249
        Op::Branch { test: 3, nonzero: 251, zero: 254 }, // 250
        Op::Const { dst: 3, value: 1, next: 252 }, // 251
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 253 }, // 252
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 246 }, // 253
        Op::Const { dst: 0, value: 12, next: 255 }, // 254
        Op::Read { dst: 1, address: 0, next: 256 }, // 255
        Op::Const { dst: 0, value: 51, next: 257 }, // 256
        Op::Read { dst: 2, address: 0, next: 258 }, // 257
        Op::Const { dst: 0, value: 100, next: 259 }, // 258
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 260 }, // 259
        Op::Write { address: 0, value: 1, next: 261 }, // 260
        Op::Const { dst: 3, value: 0, next: 262 }, // 261
        Op::Const { dst: 0, value: 51, next: 263 }, // 262
        Op::Read { dst: 1, address: 0, next: 264 }, // 263
        Op::Const { dst: 0, value: 16, next: 265 }, // 264
        Op::Write { address: 0, value: 1, next: 266 }, // 265
        Op::Const { dst: 0, value: 10, next: 267 }, // 266
        Op::Const { dst: 1, value: 2, next: 268 }, // 267
        Op::Write { address: 0, value: 1, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Branch { test: 1, nonzero: 269, zero: 271 }, // 270
        Op::Const { dst: 0, value: 11, next: 272 }, // 271
        Op::Read { dst: 1, address: 0, next: 273 }, // 272
        Op::Branch { test: 1, nonzero: 274, zero: 49 }, // 273
        Op::Const { dst: 0, value: 12, next: 275 }, // 274
        Op::Read { dst: 1, address: 0, next: 276 }, // 275
        Op::Const { dst: 0, value: 13, next: 277 }, // 276
        Op::Write { address: 0, value: 1, next: 278 }, // 277
        Op::Const { dst: 1, value: 1, next: 279 }, // 278
        Op::Const { dst: 0, value: 14, next: 280 }, // 279
        Op::Write { address: 0, value: 1, next: 281 }, // 280
        Op::Const { dst: 3, value: 0, next: 41 }, // 281
    ],
    "refit_each"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 252 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 16, next: 52 }, // 51
        Op::Write { address: 0, value: 1, next: 53 }, // 52
        Op::Const { dst: 0, value: 10, next: 54 }, // 53
        Op::Const { dst: 1, value: 1, next: 55 }, // 54
        Op::Const { dst: 2, value: 2, next: 56 }, // 55
        Op::Const { dst: 3, value: price, next: 57 }, // 56
        Op::TransferCompute { recipient: 2, amount: 3, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Branch { test: 1, nonzero: 59, zero: 61 }, // 60
        Op::Const { dst: 0, value: 11, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Const { dst: 0, value: 12, next: 64 }, // 63
        Op::Write { address: 0, value: 1, next: 65 }, // 64
        Op::SenseOwnCredits { dst: 1, next: 66 }, // 65
        Op::Const { dst: 2, value: 300+6*price, next: 67 }, // 66
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 68 }, // 67
        Op::Branch { test: 3, nonzero: 244, zero: 69 }, // 68
        Op::Const { dst: 1, value: 0, next: 70 }, // 69
        Op::Const { dst: 0, value: 21, next: 71 }, // 70
        Op::Write { address: 0, value: 1, next: 72 }, // 71
        Op::Const { dst: 1, value: 0, next: 73 }, // 72
        Op::Const { dst: 0, value: 16, next: 74 }, // 73
        Op::Write { address: 0, value: 1, next: 75 }, // 74
        Op::Const { dst: 0, value: 10, next: 76 }, // 75
        Op::Const { dst: 1, value: 1, next: 77 }, // 76
        Op::Const { dst: 2, value: 2, next: 78 }, // 77
        Op::Const { dst: 3, value: price, next: 79 }, // 78
        Op::TransferCompute { recipient: 2, amount: 3, next: 80 }, // 79
        Op::Write { address: 0, value: 1, next: 81 }, // 80
        Op::Read { dst: 1, address: 0, next: 82 }, // 81
        Op::Branch { test: 1, nonzero: 81, zero: 83 }, // 82
        Op::Const { dst: 0, value: 11, next: 84 }, // 83
        Op::Read { dst: 1, address: 0, next: 85 }, // 84
        Op::Const { dst: 0, value: 35, next: 86 }, // 85
        Op::Write { address: 0, value: 1, next: 87 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 16, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 10, next: 91 }, // 90
        Op::Const { dst: 1, value: 1, next: 92 }, // 91
        Op::Const { dst: 2, value: 2, next: 93 }, // 92
        Op::Const { dst: 3, value: price, next: 94 }, // 93
        Op::TransferCompute { recipient: 2, amount: 3, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Read { dst: 1, address: 0, next: 97 }, // 96
        Op::Branch { test: 1, nonzero: 96, zero: 98 }, // 97
        Op::Const { dst: 0, value: 11, next: 99 }, // 98
        Op::Read { dst: 1, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 35, next: 101 }, // 100
        Op::Read { dst: 2, address: 0, next: 102 }, // 101
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 103 }, // 102
        Op::Const { dst: 0, value: 33, next: 104 }, // 103
        Op::Write { address: 0, value: 3, next: 105 }, // 104
        Op::Const { dst: 0, value: 32, next: 106 }, // 105
        Op::Write { address: 0, value: 2, next: 107 }, // 106
        Op::Const { dst: 1, value: 2, next: 108 }, // 107
        Op::Const { dst: 0, value: 16, next: 109 }, // 108
        Op::Write { address: 0, value: 1, next: 110 }, // 109
        Op::Const { dst: 0, value: 10, next: 111 }, // 110
        Op::Const { dst: 1, value: 1, next: 112 }, // 111
        Op::Const { dst: 2, value: 2, next: 113 }, // 112
        Op::Const { dst: 3, value: price, next: 114 }, // 113
        Op::TransferCompute { recipient: 2, amount: 3, next: 115 }, // 114
        Op::Write { address: 0, value: 1, next: 116 }, // 115
        Op::Read { dst: 1, address: 0, next: 117 }, // 116
        Op::Branch { test: 1, nonzero: 116, zero: 118 }, // 117
        Op::Const { dst: 0, value: 11, next: 119 }, // 118
        Op::Read { dst: 1, address: 0, next: 120 }, // 119
        Op::Const { dst: 0, value: 35, next: 121 }, // 120
        Op::Write { address: 0, value: 1, next: 122 }, // 121
        Op::Const { dst: 1, value: 3, next: 123 }, // 122
        Op::Const { dst: 0, value: 16, next: 124 }, // 123
        Op::Write { address: 0, value: 1, next: 125 }, // 124
        Op::Const { dst: 0, value: 10, next: 126 }, // 125
        Op::Const { dst: 1, value: 1, next: 127 }, // 126
        Op::Const { dst: 2, value: 2, next: 128 }, // 127
        Op::Const { dst: 3, value: price, next: 129 }, // 128
        Op::TransferCompute { recipient: 2, amount: 3, next: 130 }, // 129
        Op::Write { address: 0, value: 1, next: 131 }, // 130
        Op::Read { dst: 1, address: 0, next: 132 }, // 131
        Op::Branch { test: 1, nonzero: 131, zero: 133 }, // 132
        Op::Const { dst: 0, value: 11, next: 134 }, // 133
        Op::Read { dst: 1, address: 0, next: 135 }, // 134
        Op::Const { dst: 0, value: 35, next: 136 }, // 135
        Op::Read { dst: 2, address: 0, next: 137 }, // 136
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 0, value: 37, next: 139 }, // 138
        Op::Write { address: 0, value: 3, next: 140 }, // 139
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 141 }, // 140
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 142 }, // 141
        Op::Const { dst: 0, value: 36, next: 143 }, // 142
        Op::Write { address: 0, value: 2, next: 144 }, // 143
        Op::Const { dst: 0, value: 32, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 0, value: 36, next: 147 }, // 146
        Op::Read { dst: 2, address: 0, next: 148 }, // 147
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 149 }, // 148
        Op::Branch { test: 3, nonzero: 156, zero: 150 }, // 149
        Op::Const { dst: 0, value: 33, next: 151 }, // 150
        Op::Read { dst: 1, address: 0, next: 152 }, // 151
        Op::Const { dst: 0, value: 37, next: 153 }, // 152
        Op::Read { dst: 2, address: 0, next: 154 }, // 153
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 155 }, // 154
        Op::Branch { test: 3, nonzero: 156, zero: 228 }, // 155
        Op::Const { dst: 1, value: 4, next: 157 }, // 156
        Op::Const { dst: 0, value: 16, next: 158 }, // 157
        Op::Write { address: 0, value: 1, next: 159 }, // 158
        Op::Const { dst: 0, value: 10, next: 160 }, // 159
        Op::Const { dst: 1, value: 1, next: 161 }, // 160
        Op::Const { dst: 2, value: 2, next: 162 }, // 161
        Op::Const { dst: 3, value: price, next: 163 }, // 162
        Op::TransferCompute { recipient: 2, amount: 3, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Read { dst: 1, address: 0, next: 166 }, // 165
        Op::Branch { test: 1, nonzero: 165, zero: 167 }, // 166
        Op::Const { dst: 0, value: 11, next: 168 }, // 167
        Op::Read { dst: 1, address: 0, next: 169 }, // 168
        Op::Const { dst: 0, value: 35, next: 170 }, // 169
        Op::Write { address: 0, value: 1, next: 171 }, // 170
        Op::Const { dst: 1, value: 5, next: 172 }, // 171
        Op::Const { dst: 0, value: 16, next: 173 }, // 172
        Op::Write { address: 0, value: 1, next: 174 }, // 173
        Op::Const { dst: 0, value: 10, next: 175 }, // 174
        Op::Const { dst: 1, value: 1, next: 176 }, // 175
        Op::Const { dst: 2, value: 2, next: 177 }, // 176
        Op::Const { dst: 3, value: price, next: 178 }, // 177
        Op::TransferCompute { recipient: 2, amount: 3, next: 179 }, // 178
        Op::Write { address: 0, value: 1, next: 180 }, // 179
        Op::Read { dst: 1, address: 0, next: 181 }, // 180
        Op::Branch { test: 1, nonzero: 180, zero: 182 }, // 181
        Op::Const { dst: 0, value: 11, next: 183 }, // 182
        Op::Read { dst: 1, address: 0, next: 184 }, // 183
        Op::Const { dst: 0, value: 35, next: 185 }, // 184
        Op::Read { dst: 2, address: 0, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Const { dst: 0, value: 39, next: 188 }, // 187
        Op::Write { address: 0, value: 3, next: 189 }, // 188
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 190 }, // 189
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 191 }, // 190
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 192 }, // 191
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 193 }, // 192
        Op::Const { dst: 0, value: 38, next: 194 }, // 193
        Op::Write { address: 0, value: 2, next: 195 }, // 194
        Op::Const { dst: 0, value: 32, next: 196 }, // 195
        Op::Read { dst: 1, address: 0, next: 197 }, // 196
        Op::Const { dst: 0, value: 38, next: 198 }, // 197
        Op::Read { dst: 2, address: 0, next: 199 }, // 198
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 200 }, // 199
        Op::Branch { test: 3, nonzero: 207, zero: 201 }, // 200
        Op::Const { dst: 0, value: 33, next: 202 }, // 201
        Op::Read { dst: 1, address: 0, next: 203 }, // 202
        Op::Const { dst: 0, value: 39, next: 204 }, // 203
        Op::Read { dst: 2, address: 0, next: 205 }, // 204
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 206 }, // 205
        Op::Branch { test: 3, nonzero: 207, zero: 228 }, // 206
        Op::Const { dst: 0, value: 36, next: 208 }, // 207
        Op::Read { dst: 1, address: 0, next: 209 }, // 208
        Op::Const { dst: 0, value: 38, next: 210 }, // 209
        Op::Read { dst: 2, address: 0, next: 211 }, // 210
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 212 }, // 211
        Op::Branch { test: 3, nonzero: 244, zero: 213 }, // 212
        Op::Const { dst: 0, value: 37, next: 214 }, // 213
        Op::Read { dst: 1, address: 0, next: 215 }, // 214
        Op::Const { dst: 0, value: 39, next: 216 }, // 215
        Op::Read { dst: 2, address: 0, next: 217 }, // 216
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 218 }, // 217
        Op::Branch { test: 3, nonzero: 244, zero: 219 }, // 218
        Op::Const { dst: 0, value: 36, next: 220 }, // 219
        Op::Read { dst: 1, address: 0, next: 221 }, // 220
        Op::Const { dst: 0, value: 32, next: 222 }, // 221
        Op::Write { address: 0, value: 1, next: 223 }, // 222
        Op::Const { dst: 0, value: 37, next: 224 }, // 223
        Op::Read { dst: 1, address: 0, next: 225 }, // 224
        Op::Const { dst: 0, value: 33, next: 226 }, // 225
        Op::Write { address: 0, value: 1, next: 227 }, // 226
        Op::Const { dst: 3, value: 0, next: 228 }, // 227
        Op::Const { dst: 1, value: 1, next: 229 }, // 228
        Op::Const { dst: 0, value: 30, next: 230 }, // 229
        Op::Write { address: 0, value: 1, next: 231 }, // 230
        Op::Const { dst: 0, value: 32, next: 232 }, // 231
        Op::Read { dst: 1, address: 0, next: 233 }, // 232
        Op::Const { dst: 0, value: 33, next: 234 }, // 233
        Op::Read { dst: 2, address: 0, next: 235 }, // 234
        Op::Const { dst: 0, value: 100, next: 236 }, // 235
        Op::Read { dst: 3, address: 0, next: 237 }, // 236
        Op::Write { address: 0, value: 1, next: 238 }, // 237
        Op::Const { dst: 3, value: 110, next: 239 }, // 238
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 240 }, // 239
        Op::Branch { test: 3, nonzero: 241, zero: 244 }, // 240
        Op::Const { dst: 3, value: 1, next: 242 }, // 241
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 243 }, // 242
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 236 }, // 243
        Op::Const { dst: 0, value: 12, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 51, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 100, next: 249 }, // 248
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 250 }, // 249
        Op::Write { address: 0, value: 1, next: 251 }, // 250
        Op::Const { dst: 3, value: 0, next: 252 }, // 251
        Op::Const { dst: 0, value: 51, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 16, next: 255 }, // 254
        Op::Write { address: 0, value: 1, next: 256 }, // 255
        Op::Const { dst: 0, value: 10, next: 257 }, // 256
        Op::Const { dst: 1, value: 2, next: 258 }, // 257
        Op::Write { address: 0, value: 1, next: 259 }, // 258
        Op::Read { dst: 1, address: 0, next: 260 }, // 259
        Op::Branch { test: 1, nonzero: 259, zero: 261 }, // 260
        Op::Const { dst: 0, value: 11, next: 262 }, // 261
        Op::Read { dst: 1, address: 0, next: 263 }, // 262
        Op::Branch { test: 1, nonzero: 264, zero: 49 }, // 263
        Op::Const { dst: 0, value: 12, next: 265 }, // 264
        Op::Read { dst: 1, address: 0, next: 266 }, // 265
        Op::Const { dst: 0, value: 13, next: 267 }, // 266
        Op::Write { address: 0, value: 1, next: 268 }, // 267
        Op::Const { dst: 1, value: 1, next: 269 }, // 268
        Op::Const { dst: 0, value: 14, next: 270 }, // 269
        Op::Write { address: 0, value: 1, next: 271 }, // 270
        Op::Const { dst: 3, value: 0, next: 41 }, // 271
    ],
    "refit_off"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 262 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 16, next: 52 }, // 51
        Op::Write { address: 0, value: 1, next: 53 }, // 52
        Op::Const { dst: 0, value: 10, next: 54 }, // 53
        Op::Const { dst: 1, value: 1, next: 55 }, // 54
        Op::Const { dst: 2, value: 2, next: 56 }, // 55
        Op::Const { dst: 3, value: price, next: 57 }, // 56
        Op::TransferCompute { recipient: 2, amount: 3, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Branch { test: 1, nonzero: 59, zero: 61 }, // 60
        Op::Const { dst: 0, value: 11, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Const { dst: 0, value: 12, next: 64 }, // 63
        Op::Write { address: 0, value: 1, next: 65 }, // 64
        Op::Const { dst: 0, value: 21, next: 66 }, // 65
        Op::Read { dst: 1, address: 0, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 70 }, // 69
        Op::Branch { test: 3, nonzero: 71, zero: 254 }, // 70
        Op::Branch { test: 1, nonzero: 75, zero: 72 }, // 71
        Op::Const { dst: 0, value: 21, next: 73 }, // 72
        Op::Write { address: 0, value: 2, next: 74 }, // 73
        Op::Const { dst: 3, value: 0, next: 254 }, // 74
        Op::SenseOwnCredits { dst: 1, next: 76 }, // 75
        Op::Const { dst: 2, value: 300+6*price, next: 77 }, // 76
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 78 }, // 77
        Op::Branch { test: 3, nonzero: 254, zero: 79 }, // 78
        Op::Const { dst: 1, value: 0, next: 80 }, // 79
        Op::Const { dst: 0, value: 21, next: 81 }, // 80
        Op::Write { address: 0, value: 1, next: 82 }, // 81
        Op::Const { dst: 1, value: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 16, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 10, next: 86 }, // 85
        Op::Const { dst: 1, value: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 2, next: 88 }, // 87
        Op::Const { dst: 3, value: price, next: 89 }, // 88
        Op::TransferCompute { recipient: 2, amount: 3, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Branch { test: 1, nonzero: 91, zero: 93 }, // 92
        Op::Const { dst: 0, value: 11, next: 94 }, // 93
        Op::Read { dst: 1, address: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 35, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 1, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 16, next: 99 }, // 98
        Op::Write { address: 0, value: 1, next: 100 }, // 99
        Op::Const { dst: 0, value: 10, next: 101 }, // 100
        Op::Const { dst: 1, value: 1, next: 102 }, // 101
        Op::Const { dst: 2, value: 2, next: 103 }, // 102
        Op::Const { dst: 3, value: price, next: 104 }, // 103
        Op::TransferCompute { recipient: 2, amount: 3, next: 105 }, // 104
        Op::Write { address: 0, value: 1, next: 106 }, // 105
        Op::Read { dst: 1, address: 0, next: 107 }, // 106
        Op::Branch { test: 1, nonzero: 106, zero: 108 }, // 107
        Op::Const { dst: 0, value: 11, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Const { dst: 0, value: 35, next: 111 }, // 110
        Op::Read { dst: 2, address: 0, next: 112 }, // 111
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Write { address: 0, value: 3, next: 115 }, // 114
        Op::Const { dst: 0, value: 32, next: 116 }, // 115
        Op::Write { address: 0, value: 2, next: 117 }, // 116
        Op::Const { dst: 1, value: 2, next: 118 }, // 117
        Op::Const { dst: 0, value: 16, next: 119 }, // 118
        Op::Write { address: 0, value: 1, next: 120 }, // 119
        Op::Const { dst: 0, value: 10, next: 121 }, // 120
        Op::Const { dst: 1, value: 1, next: 122 }, // 121
        Op::Const { dst: 2, value: 2, next: 123 }, // 122
        Op::Const { dst: 3, value: price, next: 124 }, // 123
        Op::TransferCompute { recipient: 2, amount: 3, next: 125 }, // 124
        Op::Write { address: 0, value: 1, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Branch { test: 1, nonzero: 126, zero: 128 }, // 127
        Op::Const { dst: 0, value: 11, next: 129 }, // 128
        Op::Read { dst: 1, address: 0, next: 130 }, // 129
        Op::Const { dst: 0, value: 35, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 1, value: 3, next: 133 }, // 132
        Op::Const { dst: 0, value: 16, next: 134 }, // 133
        Op::Write { address: 0, value: 1, next: 135 }, // 134
        Op::Const { dst: 0, value: 10, next: 136 }, // 135
        Op::Const { dst: 1, value: 1, next: 137 }, // 136
        Op::Const { dst: 2, value: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: price, next: 139 }, // 138
        Op::TransferCompute { recipient: 2, amount: 3, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Read { dst: 1, address: 0, next: 142 }, // 141
        Op::Branch { test: 1, nonzero: 141, zero: 143 }, // 142
        Op::Const { dst: 0, value: 11, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 35, next: 146 }, // 145
        Op::Read { dst: 2, address: 0, next: 147 }, // 146
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 148 }, // 147
        Op::Const { dst: 0, value: 37, next: 149 }, // 148
        Op::Write { address: 0, value: 3, next: 150 }, // 149
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 151 }, // 150
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 152 }, // 151
        Op::Const { dst: 0, value: 36, next: 153 }, // 152
        Op::Write { address: 0, value: 2, next: 154 }, // 153
        Op::Const { dst: 0, value: 32, next: 155 }, // 154
        Op::Read { dst: 1, address: 0, next: 156 }, // 155
        Op::Const { dst: 0, value: 36, next: 157 }, // 156
        Op::Read { dst: 2, address: 0, next: 158 }, // 157
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 159 }, // 158
        Op::Branch { test: 3, nonzero: 166, zero: 160 }, // 159
        Op::Const { dst: 0, value: 33, next: 161 }, // 160
        Op::Read { dst: 1, address: 0, next: 162 }, // 161
        Op::Const { dst: 0, value: 37, next: 163 }, // 162
        Op::Read { dst: 2, address: 0, next: 164 }, // 163
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 165 }, // 164
        Op::Branch { test: 3, nonzero: 166, zero: 238 }, // 165
        Op::Const { dst: 1, value: 4, next: 167 }, // 166
        Op::Const { dst: 0, value: 16, next: 168 }, // 167
        Op::Write { address: 0, value: 1, next: 169 }, // 168
        Op::Const { dst: 0, value: 10, next: 170 }, // 169
        Op::Const { dst: 1, value: 1, next: 171 }, // 170
        Op::Const { dst: 2, value: 2, next: 172 }, // 171
        Op::Const { dst: 3, value: price, next: 173 }, // 172
        Op::TransferCompute { recipient: 2, amount: 3, next: 174 }, // 173
        Op::Write { address: 0, value: 1, next: 175 }, // 174
        Op::Read { dst: 1, address: 0, next: 176 }, // 175
        Op::Branch { test: 1, nonzero: 175, zero: 177 }, // 176
        Op::Const { dst: 0, value: 11, next: 178 }, // 177
        Op::Read { dst: 1, address: 0, next: 179 }, // 178
        Op::Const { dst: 0, value: 35, next: 180 }, // 179
        Op::Write { address: 0, value: 1, next: 181 }, // 180
        Op::Const { dst: 1, value: 5, next: 182 }, // 181
        Op::Const { dst: 0, value: 16, next: 183 }, // 182
        Op::Write { address: 0, value: 1, next: 184 }, // 183
        Op::Const { dst: 0, value: 10, next: 185 }, // 184
        Op::Const { dst: 1, value: 1, next: 186 }, // 185
        Op::Const { dst: 2, value: 2, next: 187 }, // 186
        Op::Const { dst: 3, value: price, next: 188 }, // 187
        Op::TransferCompute { recipient: 2, amount: 3, next: 189 }, // 188
        Op::Write { address: 0, value: 1, next: 190 }, // 189
        Op::Read { dst: 1, address: 0, next: 191 }, // 190
        Op::Branch { test: 1, nonzero: 190, zero: 192 }, // 191
        Op::Const { dst: 0, value: 11, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 35, next: 195 }, // 194
        Op::Read { dst: 2, address: 0, next: 196 }, // 195
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 197 }, // 196
        Op::Const { dst: 0, value: 39, next: 198 }, // 197
        Op::Write { address: 0, value: 3, next: 199 }, // 198
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 200 }, // 199
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 201 }, // 200
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 202 }, // 201
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 203 }, // 202
        Op::Const { dst: 0, value: 38, next: 204 }, // 203
        Op::Write { address: 0, value: 2, next: 205 }, // 204
        Op::Const { dst: 0, value: 32, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 38, next: 208 }, // 207
        Op::Read { dst: 2, address: 0, next: 209 }, // 208
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 210 }, // 209
        Op::Branch { test: 3, nonzero: 217, zero: 211 }, // 210
        Op::Const { dst: 0, value: 33, next: 212 }, // 211
        Op::Read { dst: 1, address: 0, next: 213 }, // 212
        Op::Const { dst: 0, value: 39, next: 214 }, // 213
        Op::Read { dst: 2, address: 0, next: 215 }, // 214
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 216 }, // 215
        Op::Branch { test: 3, nonzero: 217, zero: 238 }, // 216
        Op::Const { dst: 0, value: 36, next: 218 }, // 217
        Op::Read { dst: 1, address: 0, next: 219 }, // 218
        Op::Const { dst: 0, value: 38, next: 220 }, // 219
        Op::Read { dst: 2, address: 0, next: 221 }, // 220
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 222 }, // 221
        Op::Branch { test: 3, nonzero: 254, zero: 223 }, // 222
        Op::Const { dst: 0, value: 37, next: 224 }, // 223
        Op::Read { dst: 1, address: 0, next: 225 }, // 224
        Op::Const { dst: 0, value: 39, next: 226 }, // 225
        Op::Read { dst: 2, address: 0, next: 227 }, // 226
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 228 }, // 227
        Op::Branch { test: 3, nonzero: 254, zero: 229 }, // 228
        Op::Const { dst: 0, value: 36, next: 230 }, // 229
        Op::Read { dst: 1, address: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 32, next: 232 }, // 231
        Op::Write { address: 0, value: 1, next: 233 }, // 232
        Op::Const { dst: 0, value: 37, next: 234 }, // 233
        Op::Read { dst: 1, address: 0, next: 235 }, // 234
        Op::Const { dst: 0, value: 33, next: 236 }, // 235
        Op::Write { address: 0, value: 1, next: 237 }, // 236
        Op::Const { dst: 3, value: 0, next: 238 }, // 237
        Op::Const { dst: 1, value: 1, next: 239 }, // 238
        Op::Const { dst: 0, value: 30, next: 240 }, // 239
        Op::Write { address: 0, value: 1, next: 241 }, // 240
        Op::Const { dst: 0, value: 32, next: 242 }, // 241
        Op::Read { dst: 1, address: 0, next: 243 }, // 242
        Op::Const { dst: 0, value: 33, next: 244 }, // 243
        Op::Read { dst: 2, address: 0, next: 245 }, // 244
        Op::Const { dst: 0, value: 100, next: 246 }, // 245
        Op::Read { dst: 3, address: 0, next: 247 }, // 246
        Op::Write { address: 0, value: 3, next: 248 }, // 247
        Op::Const { dst: 3, value: 110, next: 249 }, // 248
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 250 }, // 249
        Op::Branch { test: 3, nonzero: 251, zero: 254 }, // 250
        Op::Const { dst: 3, value: 1, next: 252 }, // 251
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 253 }, // 252
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 246 }, // 253
        Op::Const { dst: 0, value: 12, next: 255 }, // 254
        Op::Read { dst: 1, address: 0, next: 256 }, // 255
        Op::Const { dst: 0, value: 51, next: 257 }, // 256
        Op::Read { dst: 2, address: 0, next: 258 }, // 257
        Op::Const { dst: 0, value: 100, next: 259 }, // 258
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 260 }, // 259
        Op::Write { address: 0, value: 1, next: 261 }, // 260
        Op::Const { dst: 3, value: 0, next: 262 }, // 261
        Op::Const { dst: 0, value: 51, next: 263 }, // 262
        Op::Read { dst: 1, address: 0, next: 264 }, // 263
        Op::Const { dst: 0, value: 16, next: 265 }, // 264
        Op::Write { address: 0, value: 1, next: 266 }, // 265
        Op::Const { dst: 0, value: 10, next: 267 }, // 266
        Op::Const { dst: 1, value: 2, next: 268 }, // 267
        Op::Write { address: 0, value: 1, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Branch { test: 1, nonzero: 269, zero: 271 }, // 270
        Op::Const { dst: 0, value: 11, next: 272 }, // 271
        Op::Read { dst: 1, address: 0, next: 273 }, // 272
        Op::Branch { test: 1, nonzero: 274, zero: 49 }, // 273
        Op::Const { dst: 0, value: 12, next: 275 }, // 274
        Op::Read { dst: 1, address: 0, next: 276 }, // 275
        Op::Const { dst: 0, value: 13, next: 277 }, // 276
        Op::Write { address: 0, value: 1, next: 278 }, // 277
        Op::Const { dst: 1, value: 1, next: 279 }, // 278
        Op::Const { dst: 0, value: 14, next: 280 }, // 279
        Op::Write { address: 0, value: 1, next: 281 }, // 280
        Op::Const { dst: 3, value: 0, next: 41 }, // 281
    ],
    "refit_cheap"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 162 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 16, next: 52 }, // 51
        Op::Write { address: 0, value: 1, next: 53 }, // 52
        Op::Const { dst: 0, value: 10, next: 54 }, // 53
        Op::Const { dst: 1, value: 1, next: 55 }, // 54
        Op::Const { dst: 2, value: 2, next: 56 }, // 55
        Op::Const { dst: 3, value: price, next: 57 }, // 56
        Op::TransferCompute { recipient: 2, amount: 3, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Branch { test: 1, nonzero: 59, zero: 61 }, // 60
        Op::Const { dst: 0, value: 11, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Const { dst: 0, value: 12, next: 64 }, // 63
        Op::Write { address: 0, value: 1, next: 65 }, // 64
        Op::Const { dst: 0, value: 21, next: 66 }, // 65
        Op::Read { dst: 1, address: 0, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 70 }, // 69
        Op::Branch { test: 3, nonzero: 71, zero: 154 }, // 70
        Op::Branch { test: 1, nonzero: 75, zero: 72 }, // 71
        Op::Const { dst: 0, value: 21, next: 73 }, // 72
        Op::Write { address: 0, value: 2, next: 74 }, // 73
        Op::Const { dst: 3, value: 0, next: 154 }, // 74
        Op::SenseOwnCredits { dst: 1, next: 76 }, // 75
        Op::Const { dst: 2, value: 220+3*price, next: 77 }, // 76
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 78 }, // 77
        Op::Branch { test: 3, nonzero: 154, zero: 79 }, // 78
        Op::Const { dst: 1, value: 0, next: 80 }, // 79
        Op::Const { dst: 0, value: 21, next: 81 }, // 80
        Op::Write { address: 0, value: 1, next: 82 }, // 81
        Op::Const { dst: 1, value: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 16, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 10, next: 86 }, // 85
        Op::Const { dst: 1, value: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 2, next: 88 }, // 87
        Op::Const { dst: 3, value: price, next: 89 }, // 88
        Op::TransferCompute { recipient: 2, amount: 3, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Branch { test: 1, nonzero: 91, zero: 93 }, // 92
        Op::Const { dst: 0, value: 11, next: 94 }, // 93
        Op::Read { dst: 1, address: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 35, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 1, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 16, next: 99 }, // 98
        Op::Write { address: 0, value: 1, next: 100 }, // 99
        Op::Const { dst: 0, value: 10, next: 101 }, // 100
        Op::Const { dst: 1, value: 1, next: 102 }, // 101
        Op::Const { dst: 2, value: 2, next: 103 }, // 102
        Op::Const { dst: 3, value: price, next: 104 }, // 103
        Op::TransferCompute { recipient: 2, amount: 3, next: 105 }, // 104
        Op::Write { address: 0, value: 1, next: 106 }, // 105
        Op::Read { dst: 1, address: 0, next: 107 }, // 106
        Op::Branch { test: 1, nonzero: 106, zero: 108 }, // 107
        Op::Const { dst: 0, value: 11, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Const { dst: 0, value: 35, next: 111 }, // 110
        Op::Read { dst: 2, address: 0, next: 112 }, // 111
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Write { address: 0, value: 3, next: 115 }, // 114
        Op::Const { dst: 0, value: 32, next: 116 }, // 115
        Op::Write { address: 0, value: 2, next: 117 }, // 116
        Op::Const { dst: 1, value: 2, next: 118 }, // 117
        Op::Const { dst: 0, value: 16, next: 119 }, // 118
        Op::Write { address: 0, value: 1, next: 120 }, // 119
        Op::Const { dst: 0, value: 10, next: 121 }, // 120
        Op::Const { dst: 1, value: 1, next: 122 }, // 121
        Op::Const { dst: 2, value: 2, next: 123 }, // 122
        Op::Const { dst: 3, value: price, next: 124 }, // 123
        Op::TransferCompute { recipient: 2, amount: 3, next: 125 }, // 124
        Op::Write { address: 0, value: 1, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Branch { test: 1, nonzero: 126, zero: 128 }, // 127
        Op::Const { dst: 0, value: 11, next: 129 }, // 128
        Op::Read { dst: 1, address: 0, next: 130 }, // 129
        Op::Const { dst: 0, value: 33, next: 131 }, // 130
        Op::Read { dst: 2, address: 0, next: 132 }, // 131
        Op::Const { dst: 0, value: 32, next: 133 }, // 132
        Op::Read { dst: 3, address: 0, next: 134 }, // 133
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 135 }, // 134
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 136 }, // 135
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 137 }, // 136
        Op::Branch { test: 3, nonzero: 154, zero: 138 }, // 137
        Op::Const { dst: 1, value: 1, next: 139 }, // 138
        Op::Const { dst: 0, value: 30, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 0, value: 32, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 33, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Read { dst: 3, address: 0, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 110, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 151, zero: 154 }, // 150
        Op::Const { dst: 3, value: 1, next: 152 }, // 151
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 153 }, // 152
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 146 }, // 153
        Op::Const { dst: 0, value: 12, next: 155 }, // 154
        Op::Read { dst: 1, address: 0, next: 156 }, // 155
        Op::Const { dst: 0, value: 51, next: 157 }, // 156
        Op::Read { dst: 2, address: 0, next: 158 }, // 157
        Op::Const { dst: 0, value: 100, next: 159 }, // 158
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 160 }, // 159
        Op::Write { address: 0, value: 1, next: 161 }, // 160
        Op::Const { dst: 3, value: 0, next: 162 }, // 161
        Op::Const { dst: 0, value: 51, next: 163 }, // 162
        Op::Read { dst: 1, address: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 16, next: 165 }, // 164
        Op::Write { address: 0, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 10, next: 167 }, // 166
        Op::Const { dst: 1, value: 2, next: 168 }, // 167
        Op::Write { address: 0, value: 1, next: 169 }, // 168
        Op::Read { dst: 1, address: 0, next: 170 }, // 169
        Op::Branch { test: 1, nonzero: 169, zero: 171 }, // 170
        Op::Const { dst: 0, value: 11, next: 172 }, // 171
        Op::Read { dst: 1, address: 0, next: 173 }, // 172
        Op::Branch { test: 1, nonzero: 174, zero: 49 }, // 173
        Op::Const { dst: 0, value: 12, next: 175 }, // 174
        Op::Read { dst: 1, address: 0, next: 176 }, // 175
        Op::Const { dst: 0, value: 13, next: 177 }, // 176
        Op::Write { address: 0, value: 1, next: 178 }, // 177
        Op::Const { dst: 1, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 14, next: 180 }, // 179
        Op::Write { address: 0, value: 1, next: 181 }, // 180
        Op::Const { dst: 3, value: 0, next: 41 }, // 181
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
        Op::Read { dst: 3, address: 0, next: 7 }, // 46
    ]
}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64){
    let phase=i/8;
    let shift=[0,5,-3][phase];
    let slope=[a,-a,a+1][phase];
    match reg{
        "clean"=>(-1,0,a),"fixed"=>(4,0,a),"offset"=>(-1,shift,a),
        "slope"=>(-1,0,slope),"mixed"=>(-1,shift,slope),
        "slope_local"=>(4,shift,slope),"slope_anchor"=>(if phase==0{-1}else{0},shift,slope),
        "slope_moving"=>(if phase==0{-1}else if phase==1{2}else{5},shift,slope),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s)=state(reg,i,a);s*x+b+d+if x==e{7}else{0}}
#[derive(Debug)]
struct Row{steps:u64,probes:u64,sales:u64,rejected:u64,correct:usize,peak:usize,producer:u64,buyer:u64,liquidity_stop:bool,trap:bool,repairs:u64,data_peak:usize,diagnostics:u64,rebuilds:u64,false_rebuilds:u64,upgraded:bool,upgrade_at:usize,upgrade_credit:u64,senses:u64,low_checks:u64}
fn trial(mode:&str,a:i64,b:i64,reg:&str,schedule:&str,price:i64,reward:i64,initial:u64)->Row{
    let mut w=World::with_strict_capacity(48,512,500);
    let code=producer(mode,price);
    let p0=code.clone();
    w.load(Process::new(1,code,initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..24).map(|i|if schedule=="cycle"{3+(i*5)%8}else{3+((i/3)*5)%8}).collect();
    let(e,d,s)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);
    set(&mut w,51,xs[0]);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    let(mut trap,mut repairs)=(false,0_u64);
    let(mut diagnostics,mut rebuilds,mut false_rebuilds)=(0_u64,0_u64,0_u64);
    let(mut upgraded,mut upgrade_at,mut upgrade_credit,mut senses,mut low_checks)=(false,0_usize,0_u64,0_u64,0_u64);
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
            let (_,d,_)=state(reg,correct,a);let actual=w.cell(24).unwrap_or(0);
            let proposed=if mode=="layer_off"{actual+w.cell(22).unwrap_or(0)}else{actual};
            if proposed!=d{false_rebuilds+=1;}
        }
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
        if mode.starts_with("refit")&&ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){
            rebuilds+=1;let(_,d,s)=state(reg,correct,a);
            if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s){false_rebuilds+=1;}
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
            if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);}
        }
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,liquidity_stop:correct<24,trap,repairs,data_peak,diagnostics,rebuilds,false_rebuilds,upgraded,upgrade_at,upgrade_credit,senses,low_checks}
}






#[test]
fn c38_r13_native_affine_reidentification(){
    for a in [-2,2]{
        let b=3-a;
        for reg in ["clean","fixed","offset","slope","mixed","slope_local","slope_anchor","slope_moving"]{
            for schedule in ["cycle","cluster"]{
                for price in [6,100]{
                    for reward in [100,180]{
                        for initial in [240,800,30000]{
                            for mode in ["direct","memo","table_repair","layer_budget","refit_trigger","refit_each","refit_off","refit_cheap"]{
                                let r=trial(mode,a,b,reg,schedule,price,reward,initial);
                                if initial==30000{
                                    assert_eq!(r.correct,24);
                                    if reg=="clean"&&mode.starts_with("refit"){assert_eq!(r.probes,2);assert_eq!(r.rebuilds,0);}
                                    if ["slope","mixed","slope_anchor"].contains(&reg)&&mode=="refit_each"{assert_eq!(r.rebuilds,2);assert_eq!(r.false_rebuilds,0);}
                                    if reg=="slope_moving"&&mode=="refit_each"{assert!(r.rebuilds>=2);assert_eq!(r.false_rebuilds,0);}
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
