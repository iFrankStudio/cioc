//! C38-R7 native paid unknown affine inference. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const P: u64 = 30000;
const B: u64 = 300000;
fn producer(mode: &str, price: i64) -> Vec<Op> {
    match mode {
        "direct" => vec![
            Op::Const {
                dst: 0,
                value: 51,
                next: 1,
            }, // 0
            Op::Read {
                dst: 1,
                address: 0,
                next: 2,
            }, // 1
            Op::Const {
                dst: 0,
                value: 16,
                next: 3,
            }, // 2
            Op::Write {
                address: 0,
                value: 1,
                next: 4,
            }, // 3
            Op::Const {
                dst: 0,
                value: 10,
                next: 5,
            }, // 4
            Op::Const {
                dst: 1,
                value: 1,
                next: 6,
            }, // 5
            Op::Const {
                dst: 2,
                value: 2,
                next: 7,
            }, // 6
            Op::Const {
                dst: 3,
                value: price,
                next: 8,
            }, // 7
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 9,
            }, // 8
            Op::Write {
                address: 0,
                value: 1,
                next: 10,
            }, // 9
            Op::Read {
                dst: 1,
                address: 0,
                next: 11,
            }, // 10
            Op::Branch {
                test: 1,
                nonzero: 10,
                zero: 12,
            }, // 11
            Op::Const {
                dst: 0,
                value: 11,
                next: 13,
            }, // 12
            Op::Read {
                dst: 1,
                address: 0,
                next: 14,
            }, // 13
            Op::Const {
                dst: 0,
                value: 12,
                next: 15,
            }, // 14
            Op::Write {
                address: 0,
                value: 1,
                next: 16,
            }, // 15
            Op::Const {
                dst: 1,
                value: 0,
                next: 17,
            }, // 16
            Op::Const {
                dst: 0,
                value: 19,
                next: 18,
            }, // 17
            Op::Write {
                address: 0,
                value: 1,
                next: 19,
            }, // 18
            Op::Const {
                dst: 0,
                value: 51,
                next: 20,
            }, // 19
            Op::Read {
                dst: 1,
                address: 0,
                next: 21,
            }, // 20
            Op::Const {
                dst: 0,
                value: 16,
                next: 22,
            }, // 21
            Op::Write {
                address: 0,
                value: 1,
                next: 23,
            }, // 22
            Op::Const {
                dst: 0,
                value: 10,
                next: 24,
            }, // 23
            Op::Const {
                dst: 1,
                value: 2,
                next: 25,
            }, // 24
            Op::Write {
                address: 0,
                value: 1,
                next: 26,
            }, // 25
            Op::Read {
                dst: 1,
                address: 0,
                next: 27,
            }, // 26
            Op::Branch {
                test: 1,
                nonzero: 26,
                zero: 28,
            }, // 27
            Op::Const {
                dst: 0,
                value: 11,
                next: 29,
            }, // 28
            Op::Read {
                dst: 1,
                address: 0,
                next: 30,
            }, // 29
            Op::Branch {
                test: 1,
                nonzero: 31,
                zero: 0,
            }, // 30
            Op::Const {
                dst: 0,
                value: 12,
                next: 32,
            }, // 31
            Op::Read {
                dst: 1,
                address: 0,
                next: 33,
            }, // 32
            Op::Const {
                dst: 0,
                value: 13,
                next: 34,
            }, // 33
            Op::Write {
                address: 0,
                value: 1,
                next: 35,
            }, // 34
            Op::Const {
                dst: 1,
                value: 1,
                next: 36,
            }, // 35
            Op::Const {
                dst: 0,
                value: 14,
                next: 37,
            }, // 36
            Op::Write {
                address: 0,
                value: 1,
                next: 38,
            }, // 37
            Op::Const {
                dst: 3,
                value: 0,
                next: 0,
            }, // 38
        ],
        "unchecked" => vec![
            Op::Const {
                dst: 1,
                value: 0,
                next: 1,
            }, // 0
            Op::Const {
                dst: 0,
                value: 16,
                next: 2,
            }, // 1
            Op::Write {
                address: 0,
                value: 1,
                next: 3,
            }, // 2
            Op::Const {
                dst: 0,
                value: 10,
                next: 4,
            }, // 3
            Op::Const {
                dst: 1,
                value: 1,
                next: 5,
            }, // 4
            Op::Const {
                dst: 2,
                value: 2,
                next: 6,
            }, // 5
            Op::Const {
                dst: 3,
                value: price,
                next: 7,
            }, // 6
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 8,
            }, // 7
            Op::Write {
                address: 0,
                value: 1,
                next: 9,
            }, // 8
            Op::Read {
                dst: 1,
                address: 0,
                next: 10,
            }, // 9
            Op::Branch {
                test: 1,
                nonzero: 9,
                zero: 11,
            }, // 10
            Op::Const {
                dst: 0,
                value: 11,
                next: 12,
            }, // 11
            Op::Read {
                dst: 1,
                address: 0,
                next: 13,
            }, // 12
            Op::Const {
                dst: 0,
                value: 15,
                next: 14,
            }, // 13
            Op::Write {
                address: 0,
                value: 1,
                next: 15,
            }, // 14
            Op::Const {
                dst: 1,
                value: 1,
                next: 16,
            }, // 15
            Op::Const {
                dst: 0,
                value: 16,
                next: 17,
            }, // 16
            Op::Write {
                address: 0,
                value: 1,
                next: 18,
            }, // 17
            Op::Const {
                dst: 0,
                value: 10,
                next: 19,
            }, // 18
            Op::Const {
                dst: 1,
                value: 1,
                next: 20,
            }, // 19
            Op::Const {
                dst: 2,
                value: 2,
                next: 21,
            }, // 20
            Op::Const {
                dst: 3,
                value: price,
                next: 22,
            }, // 21
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 23,
            }, // 22
            Op::Write {
                address: 0,
                value: 1,
                next: 24,
            }, // 23
            Op::Read {
                dst: 1,
                address: 0,
                next: 25,
            }, // 24
            Op::Branch {
                test: 1,
                nonzero: 24,
                zero: 26,
            }, // 25
            Op::Const {
                dst: 0,
                value: 11,
                next: 27,
            }, // 26
            Op::Read {
                dst: 1,
                address: 0,
                next: 28,
            }, // 27
            Op::Const {
                dst: 0,
                value: 15,
                next: 29,
            }, // 28
            Op::Read {
                dst: 2,
                address: 0,
                next: 30,
            }, // 29
            Op::Sub {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 31,
            }, // 30
            Op::Const {
                dst: 0,
                value: 17,
                next: 32,
            }, // 31
            Op::Write {
                address: 0,
                value: 1,
                next: 33,
            }, // 32
            Op::Const {
                dst: 3,
                value: 0,
                next: 34,
            }, // 33
            Op::Const {
                dst: 0,
                value: 51,
                next: 35,
            }, // 34
            Op::Read {
                dst: 2,
                address: 0,
                next: 36,
            }, // 35
            Op::Const {
                dst: 0,
                value: 15,
                next: 37,
            }, // 36
            Op::Read {
                dst: 1,
                address: 0,
                next: 38,
            }, // 37
            Op::Const {
                dst: 0,
                value: 17,
                next: 39,
            }, // 38
            Op::Read {
                dst: 3,
                address: 0,
                next: 40,
            }, // 39
            Op::Branch {
                test: 2,
                nonzero: 41,
                zero: 45,
            }, // 40
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 3,
                next: 42,
            }, // 41
            Op::Const {
                dst: 0,
                value: 1,
                next: 43,
            }, // 42
            Op::Sub {
                dst: 2,
                lhs: 2,
                rhs: 0,
                next: 44,
            }, // 43
            Op::Branch {
                test: 2,
                nonzero: 41,
                zero: 45,
            }, // 44
            Op::Const {
                dst: 0,
                value: 12,
                next: 46,
            }, // 45
            Op::Write {
                address: 0,
                value: 1,
                next: 47,
            }, // 46
            Op::Const {
                dst: 1,
                value: 1,
                next: 48,
            }, // 47
            Op::Const {
                dst: 0,
                value: 19,
                next: 49,
            }, // 48
            Op::Write {
                address: 0,
                value: 1,
                next: 50,
            }, // 49
            Op::Const {
                dst: 3,
                value: 0,
                next: 70,
            }, // 50
            Op::Const {
                dst: 0,
                value: 51,
                next: 52,
            }, // 51
            Op::Read {
                dst: 1,
                address: 0,
                next: 53,
            }, // 52
            Op::Const {
                dst: 0,
                value: 16,
                next: 54,
            }, // 53
            Op::Write {
                address: 0,
                value: 1,
                next: 55,
            }, // 54
            Op::Const {
                dst: 0,
                value: 10,
                next: 56,
            }, // 55
            Op::Const {
                dst: 1,
                value: 1,
                next: 57,
            }, // 56
            Op::Const {
                dst: 2,
                value: 2,
                next: 58,
            }, // 57
            Op::Const {
                dst: 3,
                value: price,
                next: 59,
            }, // 58
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 60,
            }, // 59
            Op::Write {
                address: 0,
                value: 1,
                next: 61,
            }, // 60
            Op::Read {
                dst: 1,
                address: 0,
                next: 62,
            }, // 61
            Op::Branch {
                test: 1,
                nonzero: 61,
                zero: 63,
            }, // 62
            Op::Const {
                dst: 0,
                value: 11,
                next: 64,
            }, // 63
            Op::Read {
                dst: 1,
                address: 0,
                next: 65,
            }, // 64
            Op::Const {
                dst: 0,
                value: 12,
                next: 66,
            }, // 65
            Op::Write {
                address: 0,
                value: 1,
                next: 67,
            }, // 66
            Op::Const {
                dst: 1,
                value: 0,
                next: 68,
            }, // 67
            Op::Const {
                dst: 0,
                value: 19,
                next: 69,
            }, // 68
            Op::Write {
                address: 0,
                value: 1,
                next: 70,
            }, // 69
            Op::Const {
                dst: 0,
                value: 51,
                next: 71,
            }, // 70
            Op::Read {
                dst: 1,
                address: 0,
                next: 72,
            }, // 71
            Op::Const {
                dst: 0,
                value: 16,
                next: 73,
            }, // 72
            Op::Write {
                address: 0,
                value: 1,
                next: 74,
            }, // 73
            Op::Const {
                dst: 0,
                value: 10,
                next: 75,
            }, // 74
            Op::Const {
                dst: 1,
                value: 2,
                next: 76,
            }, // 75
            Op::Write {
                address: 0,
                value: 1,
                next: 77,
            }, // 76
            Op::Read {
                dst: 1,
                address: 0,
                next: 78,
            }, // 77
            Op::Branch {
                test: 1,
                nonzero: 77,
                zero: 79,
            }, // 78
            Op::Const {
                dst: 0,
                value: 11,
                next: 80,
            }, // 79
            Op::Read {
                dst: 1,
                address: 0,
                next: 81,
            }, // 80
            Op::Branch {
                test: 1,
                nonzero: 82,
                zero: 51,
            }, // 81
            Op::Const {
                dst: 0,
                value: 12,
                next: 83,
            }, // 82
            Op::Read {
                dst: 1,
                address: 0,
                next: 84,
            }, // 83
            Op::Const {
                dst: 0,
                value: 13,
                next: 85,
            }, // 84
            Op::Write {
                address: 0,
                value: 1,
                next: 86,
            }, // 85
            Op::Const {
                dst: 1,
                value: 1,
                next: 87,
            }, // 86
            Op::Const {
                dst: 0,
                value: 14,
                next: 88,
            }, // 87
            Op::Write {
                address: 0,
                value: 1,
                next: 89,
            }, // 88
            Op::Const {
                dst: 0,
                value: 19,
                next: 90,
            }, // 89
            Op::Read {
                dst: 1,
                address: 0,
                next: 91,
            }, // 90
            Op::Branch {
                test: 1,
                nonzero: 34,
                zero: 51,
            }, // 91
        ],
        "validated" => vec![
            Op::Const {
                dst: 1,
                value: 0,
                next: 1,
            }, // 0
            Op::Const {
                dst: 0,
                value: 16,
                next: 2,
            }, // 1
            Op::Write {
                address: 0,
                value: 1,
                next: 3,
            }, // 2
            Op::Const {
                dst: 0,
                value: 10,
                next: 4,
            }, // 3
            Op::Const {
                dst: 1,
                value: 1,
                next: 5,
            }, // 4
            Op::Const {
                dst: 2,
                value: 2,
                next: 6,
            }, // 5
            Op::Const {
                dst: 3,
                value: price,
                next: 7,
            }, // 6
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 8,
            }, // 7
            Op::Write {
                address: 0,
                value: 1,
                next: 9,
            }, // 8
            Op::Read {
                dst: 1,
                address: 0,
                next: 10,
            }, // 9
            Op::Branch {
                test: 1,
                nonzero: 9,
                zero: 11,
            }, // 10
            Op::Const {
                dst: 0,
                value: 11,
                next: 12,
            }, // 11
            Op::Read {
                dst: 1,
                address: 0,
                next: 13,
            }, // 12
            Op::Const {
                dst: 0,
                value: 15,
                next: 14,
            }, // 13
            Op::Write {
                address: 0,
                value: 1,
                next: 15,
            }, // 14
            Op::Const {
                dst: 1,
                value: 1,
                next: 16,
            }, // 15
            Op::Const {
                dst: 0,
                value: 16,
                next: 17,
            }, // 16
            Op::Write {
                address: 0,
                value: 1,
                next: 18,
            }, // 17
            Op::Const {
                dst: 0,
                value: 10,
                next: 19,
            }, // 18
            Op::Const {
                dst: 1,
                value: 1,
                next: 20,
            }, // 19
            Op::Const {
                dst: 2,
                value: 2,
                next: 21,
            }, // 20
            Op::Const {
                dst: 3,
                value: price,
                next: 22,
            }, // 21
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 23,
            }, // 22
            Op::Write {
                address: 0,
                value: 1,
                next: 24,
            }, // 23
            Op::Read {
                dst: 1,
                address: 0,
                next: 25,
            }, // 24
            Op::Branch {
                test: 1,
                nonzero: 24,
                zero: 26,
            }, // 25
            Op::Const {
                dst: 0,
                value: 11,
                next: 27,
            }, // 26
            Op::Read {
                dst: 1,
                address: 0,
                next: 28,
            }, // 27
            Op::Const {
                dst: 0,
                value: 15,
                next: 29,
            }, // 28
            Op::Read {
                dst: 2,
                address: 0,
                next: 30,
            }, // 29
            Op::Sub {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 31,
            }, // 30
            Op::Const {
                dst: 0,
                value: 17,
                next: 32,
            }, // 31
            Op::Write {
                address: 0,
                value: 1,
                next: 33,
            }, // 32
            Op::Const {
                dst: 1,
                value: 2,
                next: 34,
            }, // 33
            Op::Const {
                dst: 0,
                value: 16,
                next: 35,
            }, // 34
            Op::Write {
                address: 0,
                value: 1,
                next: 36,
            }, // 35
            Op::Const {
                dst: 0,
                value: 10,
                next: 37,
            }, // 36
            Op::Const {
                dst: 1,
                value: 1,
                next: 38,
            }, // 37
            Op::Const {
                dst: 2,
                value: 2,
                next: 39,
            }, // 38
            Op::Const {
                dst: 3,
                value: price,
                next: 40,
            }, // 39
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 41,
            }, // 40
            Op::Write {
                address: 0,
                value: 1,
                next: 42,
            }, // 41
            Op::Read {
                dst: 1,
                address: 0,
                next: 43,
            }, // 42
            Op::Branch {
                test: 1,
                nonzero: 42,
                zero: 44,
            }, // 43
            Op::Const {
                dst: 0,
                value: 11,
                next: 45,
            }, // 44
            Op::Read {
                dst: 1,
                address: 0,
                next: 46,
            }, // 45
            Op::Const {
                dst: 0,
                value: 18,
                next: 47,
            }, // 46
            Op::Write {
                address: 0,
                value: 1,
                next: 48,
            }, // 47
            Op::Const {
                dst: 2,
                value: 2,
                next: 49,
            }, // 48
            Op::Const {
                dst: 0,
                value: 15,
                next: 50,
            }, // 49
            Op::Read {
                dst: 1,
                address: 0,
                next: 51,
            }, // 50
            Op::Const {
                dst: 0,
                value: 17,
                next: 52,
            }, // 51
            Op::Read {
                dst: 3,
                address: 0,
                next: 53,
            }, // 52
            Op::Branch {
                test: 2,
                nonzero: 54,
                zero: 58,
            }, // 53
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 3,
                next: 55,
            }, // 54
            Op::Const {
                dst: 0,
                value: 1,
                next: 56,
            }, // 55
            Op::Sub {
                dst: 2,
                lhs: 2,
                rhs: 0,
                next: 57,
            }, // 56
            Op::Branch {
                test: 2,
                nonzero: 54,
                zero: 58,
            }, // 57
            Op::Const {
                dst: 0,
                value: 18,
                next: 59,
            }, // 58
            Op::Read {
                dst: 2,
                address: 0,
                next: 60,
            }, // 59
            Op::Sub {
                dst: 3,
                lhs: 1,
                rhs: 2,
                next: 61,
            }, // 60
            Op::Branch {
                test: 3,
                nonzero: 79,
                zero: 62,
            }, // 61
            Op::Const {
                dst: 0,
                value: 51,
                next: 63,
            }, // 62
            Op::Read {
                dst: 2,
                address: 0,
                next: 64,
            }, // 63
            Op::Const {
                dst: 0,
                value: 15,
                next: 65,
            }, // 64
            Op::Read {
                dst: 1,
                address: 0,
                next: 66,
            }, // 65
            Op::Const {
                dst: 0,
                value: 17,
                next: 67,
            }, // 66
            Op::Read {
                dst: 3,
                address: 0,
                next: 68,
            }, // 67
            Op::Branch {
                test: 2,
                nonzero: 69,
                zero: 73,
            }, // 68
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 3,
                next: 70,
            }, // 69
            Op::Const {
                dst: 0,
                value: 1,
                next: 71,
            }, // 70
            Op::Sub {
                dst: 2,
                lhs: 2,
                rhs: 0,
                next: 72,
            }, // 71
            Op::Branch {
                test: 2,
                nonzero: 69,
                zero: 73,
            }, // 72
            Op::Const {
                dst: 0,
                value: 12,
                next: 74,
            }, // 73
            Op::Write {
                address: 0,
                value: 1,
                next: 75,
            }, // 74
            Op::Const {
                dst: 1,
                value: 1,
                next: 76,
            }, // 75
            Op::Const {
                dst: 0,
                value: 19,
                next: 77,
            }, // 76
            Op::Write {
                address: 0,
                value: 1,
                next: 78,
            }, // 77
            Op::Const {
                dst: 3,
                value: 0,
                next: 98,
            }, // 78
            Op::Const {
                dst: 0,
                value: 51,
                next: 80,
            }, // 79
            Op::Read {
                dst: 1,
                address: 0,
                next: 81,
            }, // 80
            Op::Const {
                dst: 0,
                value: 16,
                next: 82,
            }, // 81
            Op::Write {
                address: 0,
                value: 1,
                next: 83,
            }, // 82
            Op::Const {
                dst: 0,
                value: 10,
                next: 84,
            }, // 83
            Op::Const {
                dst: 1,
                value: 1,
                next: 85,
            }, // 84
            Op::Const {
                dst: 2,
                value: 2,
                next: 86,
            }, // 85
            Op::Const {
                dst: 3,
                value: price,
                next: 87,
            }, // 86
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 88,
            }, // 87
            Op::Write {
                address: 0,
                value: 1,
                next: 89,
            }, // 88
            Op::Read {
                dst: 1,
                address: 0,
                next: 90,
            }, // 89
            Op::Branch {
                test: 1,
                nonzero: 89,
                zero: 91,
            }, // 90
            Op::Const {
                dst: 0,
                value: 11,
                next: 92,
            }, // 91
            Op::Read {
                dst: 1,
                address: 0,
                next: 93,
            }, // 92
            Op::Const {
                dst: 0,
                value: 12,
                next: 94,
            }, // 93
            Op::Write {
                address: 0,
                value: 1,
                next: 95,
            }, // 94
            Op::Const {
                dst: 1,
                value: 0,
                next: 96,
            }, // 95
            Op::Const {
                dst: 0,
                value: 19,
                next: 97,
            }, // 96
            Op::Write {
                address: 0,
                value: 1,
                next: 98,
            }, // 97
            Op::Const {
                dst: 0,
                value: 51,
                next: 99,
            }, // 98
            Op::Read {
                dst: 1,
                address: 0,
                next: 100,
            }, // 99
            Op::Const {
                dst: 0,
                value: 16,
                next: 101,
            }, // 100
            Op::Write {
                address: 0,
                value: 1,
                next: 102,
            }, // 101
            Op::Const {
                dst: 0,
                value: 10,
                next: 103,
            }, // 102
            Op::Const {
                dst: 1,
                value: 2,
                next: 104,
            }, // 103
            Op::Write {
                address: 0,
                value: 1,
                next: 105,
            }, // 104
            Op::Read {
                dst: 1,
                address: 0,
                next: 106,
            }, // 105
            Op::Branch {
                test: 1,
                nonzero: 105,
                zero: 107,
            }, // 106
            Op::Const {
                dst: 0,
                value: 11,
                next: 108,
            }, // 107
            Op::Read {
                dst: 1,
                address: 0,
                next: 109,
            }, // 108
            Op::Branch {
                test: 1,
                nonzero: 110,
                zero: 79,
            }, // 109
            Op::Const {
                dst: 0,
                value: 12,
                next: 111,
            }, // 110
            Op::Read {
                dst: 1,
                address: 0,
                next: 112,
            }, // 111
            Op::Const {
                dst: 0,
                value: 13,
                next: 113,
            }, // 112
            Op::Write {
                address: 0,
                value: 1,
                next: 114,
            }, // 113
            Op::Const {
                dst: 1,
                value: 1,
                next: 115,
            }, // 114
            Op::Const {
                dst: 0,
                value: 14,
                next: 116,
            }, // 115
            Op::Write {
                address: 0,
                value: 1,
                next: 117,
            }, // 116
            Op::Const {
                dst: 0,
                value: 19,
                next: 118,
            }, // 117
            Op::Read {
                dst: 1,
                address: 0,
                next: 119,
            }, // 118
            Op::Branch {
                test: 1,
                nonzero: 62,
                zero: 79,
            }, // 119
        ],
        "relearn" => vec![
            Op::Const {
                dst: 1,
                value: 0,
                next: 1,
            }, // 0
            Op::Const {
                dst: 0,
                value: 16,
                next: 2,
            }, // 1
            Op::Write {
                address: 0,
                value: 1,
                next: 3,
            }, // 2
            Op::Const {
                dst: 0,
                value: 10,
                next: 4,
            }, // 3
            Op::Const {
                dst: 1,
                value: 1,
                next: 5,
            }, // 4
            Op::Const {
                dst: 2,
                value: 2,
                next: 6,
            }, // 5
            Op::Const {
                dst: 3,
                value: price,
                next: 7,
            }, // 6
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 8,
            }, // 7
            Op::Write {
                address: 0,
                value: 1,
                next: 9,
            }, // 8
            Op::Read {
                dst: 1,
                address: 0,
                next: 10,
            }, // 9
            Op::Branch {
                test: 1,
                nonzero: 9,
                zero: 11,
            }, // 10
            Op::Const {
                dst: 0,
                value: 11,
                next: 12,
            }, // 11
            Op::Read {
                dst: 1,
                address: 0,
                next: 13,
            }, // 12
            Op::Const {
                dst: 0,
                value: 15,
                next: 14,
            }, // 13
            Op::Write {
                address: 0,
                value: 1,
                next: 15,
            }, // 14
            Op::Const {
                dst: 1,
                value: 1,
                next: 16,
            }, // 15
            Op::Const {
                dst: 0,
                value: 16,
                next: 17,
            }, // 16
            Op::Write {
                address: 0,
                value: 1,
                next: 18,
            }, // 17
            Op::Const {
                dst: 0,
                value: 10,
                next: 19,
            }, // 18
            Op::Const {
                dst: 1,
                value: 1,
                next: 20,
            }, // 19
            Op::Const {
                dst: 2,
                value: 2,
                next: 21,
            }, // 20
            Op::Const {
                dst: 3,
                value: price,
                next: 22,
            }, // 21
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 23,
            }, // 22
            Op::Write {
                address: 0,
                value: 1,
                next: 24,
            }, // 23
            Op::Read {
                dst: 1,
                address: 0,
                next: 25,
            }, // 24
            Op::Branch {
                test: 1,
                nonzero: 24,
                zero: 26,
            }, // 25
            Op::Const {
                dst: 0,
                value: 11,
                next: 27,
            }, // 26
            Op::Read {
                dst: 1,
                address: 0,
                next: 28,
            }, // 27
            Op::Const {
                dst: 0,
                value: 15,
                next: 29,
            }, // 28
            Op::Read {
                dst: 2,
                address: 0,
                next: 30,
            }, // 29
            Op::Sub {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 31,
            }, // 30
            Op::Const {
                dst: 0,
                value: 17,
                next: 32,
            }, // 31
            Op::Write {
                address: 0,
                value: 1,
                next: 33,
            }, // 32
            Op::Const {
                dst: 1,
                value: 2,
                next: 34,
            }, // 33
            Op::Const {
                dst: 0,
                value: 16,
                next: 35,
            }, // 34
            Op::Write {
                address: 0,
                value: 1,
                next: 36,
            }, // 35
            Op::Const {
                dst: 0,
                value: 10,
                next: 37,
            }, // 36
            Op::Const {
                dst: 1,
                value: 1,
                next: 38,
            }, // 37
            Op::Const {
                dst: 2,
                value: 2,
                next: 39,
            }, // 38
            Op::Const {
                dst: 3,
                value: price,
                next: 40,
            }, // 39
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 41,
            }, // 40
            Op::Write {
                address: 0,
                value: 1,
                next: 42,
            }, // 41
            Op::Read {
                dst: 1,
                address: 0,
                next: 43,
            }, // 42
            Op::Branch {
                test: 1,
                nonzero: 42,
                zero: 44,
            }, // 43
            Op::Const {
                dst: 0,
                value: 11,
                next: 45,
            }, // 44
            Op::Read {
                dst: 1,
                address: 0,
                next: 46,
            }, // 45
            Op::Const {
                dst: 0,
                value: 18,
                next: 47,
            }, // 46
            Op::Write {
                address: 0,
                value: 1,
                next: 48,
            }, // 47
            Op::Const {
                dst: 2,
                value: 2,
                next: 49,
            }, // 48
            Op::Const {
                dst: 0,
                value: 15,
                next: 50,
            }, // 49
            Op::Read {
                dst: 1,
                address: 0,
                next: 51,
            }, // 50
            Op::Const {
                dst: 0,
                value: 17,
                next: 52,
            }, // 51
            Op::Read {
                dst: 3,
                address: 0,
                next: 53,
            }, // 52
            Op::Branch {
                test: 2,
                nonzero: 54,
                zero: 58,
            }, // 53
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 3,
                next: 55,
            }, // 54
            Op::Const {
                dst: 0,
                value: 1,
                next: 56,
            }, // 55
            Op::Sub {
                dst: 2,
                lhs: 2,
                rhs: 0,
                next: 57,
            }, // 56
            Op::Branch {
                test: 2,
                nonzero: 54,
                zero: 58,
            }, // 57
            Op::Const {
                dst: 0,
                value: 18,
                next: 59,
            }, // 58
            Op::Read {
                dst: 2,
                address: 0,
                next: 60,
            }, // 59
            Op::Sub {
                dst: 3,
                lhs: 1,
                rhs: 2,
                next: 61,
            }, // 60
            Op::Branch {
                test: 3,
                nonzero: 79,
                zero: 62,
            }, // 61
            Op::Const {
                dst: 0,
                value: 51,
                next: 63,
            }, // 62
            Op::Read {
                dst: 2,
                address: 0,
                next: 64,
            }, // 63
            Op::Const {
                dst: 0,
                value: 15,
                next: 65,
            }, // 64
            Op::Read {
                dst: 1,
                address: 0,
                next: 66,
            }, // 65
            Op::Const {
                dst: 0,
                value: 17,
                next: 67,
            }, // 66
            Op::Read {
                dst: 3,
                address: 0,
                next: 68,
            }, // 67
            Op::Branch {
                test: 2,
                nonzero: 69,
                zero: 73,
            }, // 68
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 3,
                next: 70,
            }, // 69
            Op::Const {
                dst: 0,
                value: 1,
                next: 71,
            }, // 70
            Op::Sub {
                dst: 2,
                lhs: 2,
                rhs: 0,
                next: 72,
            }, // 71
            Op::Branch {
                test: 2,
                nonzero: 69,
                zero: 73,
            }, // 72
            Op::Const {
                dst: 0,
                value: 12,
                next: 74,
            }, // 73
            Op::Write {
                address: 0,
                value: 1,
                next: 75,
            }, // 74
            Op::Const {
                dst: 1,
                value: 1,
                next: 76,
            }, // 75
            Op::Const {
                dst: 0,
                value: 19,
                next: 77,
            }, // 76
            Op::Write {
                address: 0,
                value: 1,
                next: 78,
            }, // 77
            Op::Const {
                dst: 3,
                value: 0,
                next: 98,
            }, // 78
            Op::Const {
                dst: 0,
                value: 51,
                next: 80,
            }, // 79
            Op::Read {
                dst: 1,
                address: 0,
                next: 81,
            }, // 80
            Op::Const {
                dst: 0,
                value: 16,
                next: 82,
            }, // 81
            Op::Write {
                address: 0,
                value: 1,
                next: 83,
            }, // 82
            Op::Const {
                dst: 0,
                value: 10,
                next: 84,
            }, // 83
            Op::Const {
                dst: 1,
                value: 1,
                next: 85,
            }, // 84
            Op::Const {
                dst: 2,
                value: 2,
                next: 86,
            }, // 85
            Op::Const {
                dst: 3,
                value: price,
                next: 87,
            }, // 86
            Op::TransferCompute {
                recipient: 2,
                amount: 3,
                next: 88,
            }, // 87
            Op::Write {
                address: 0,
                value: 1,
                next: 89,
            }, // 88
            Op::Read {
                dst: 1,
                address: 0,
                next: 90,
            }, // 89
            Op::Branch {
                test: 1,
                nonzero: 89,
                zero: 91,
            }, // 90
            Op::Const {
                dst: 0,
                value: 11,
                next: 92,
            }, // 91
            Op::Read {
                dst: 1,
                address: 0,
                next: 93,
            }, // 92
            Op::Const {
                dst: 0,
                value: 12,
                next: 94,
            }, // 93
            Op::Write {
                address: 0,
                value: 1,
                next: 95,
            }, // 94
            Op::Const {
                dst: 1,
                value: 0,
                next: 96,
            }, // 95
            Op::Const {
                dst: 0,
                value: 19,
                next: 97,
            }, // 96
            Op::Write {
                address: 0,
                value: 1,
                next: 98,
            }, // 97
            Op::Const {
                dst: 0,
                value: 51,
                next: 99,
            }, // 98
            Op::Read {
                dst: 1,
                address: 0,
                next: 100,
            }, // 99
            Op::Const {
                dst: 0,
                value: 16,
                next: 101,
            }, // 100
            Op::Write {
                address: 0,
                value: 1,
                next: 102,
            }, // 101
            Op::Const {
                dst: 0,
                value: 10,
                next: 103,
            }, // 102
            Op::Const {
                dst: 1,
                value: 2,
                next: 104,
            }, // 103
            Op::Write {
                address: 0,
                value: 1,
                next: 105,
            }, // 104
            Op::Read {
                dst: 1,
                address: 0,
                next: 106,
            }, // 105
            Op::Branch {
                test: 1,
                nonzero: 105,
                zero: 107,
            }, // 106
            Op::Const {
                dst: 0,
                value: 11,
                next: 108,
            }, // 107
            Op::Read {
                dst: 1,
                address: 0,
                next: 109,
            }, // 108
            Op::Branch {
                test: 1,
                nonzero: 110,
                zero: 79,
            }, // 109
            Op::Const {
                dst: 0,
                value: 12,
                next: 111,
            }, // 110
            Op::Read {
                dst: 1,
                address: 0,
                next: 112,
            }, // 111
            Op::Const {
                dst: 0,
                value: 13,
                next: 113,
            }, // 112
            Op::Write {
                address: 0,
                value: 1,
                next: 114,
            }, // 113
            Op::Const {
                dst: 1,
                value: 1,
                next: 115,
            }, // 114
            Op::Const {
                dst: 0,
                value: 14,
                next: 116,
            }, // 115
            Op::Write {
                address: 0,
                value: 1,
                next: 117,
            }, // 116
            Op::Const {
                dst: 3,
                value: 0,
                next: 0,
            }, // 117
        ],
        _ => unreachable!(),
    }
}
fn buyer(slope: i64, intercept: i64, exception_at: i64, reward: i64) -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: 10,
            next: 1,
        }, // 0
        Op::Read {
            dst: 1,
            address: 0,
            next: 2,
        }, // 1
        Op::Branch {
            test: 1,
            nonzero: 3,
            zero: 1,
        }, // 2
        Op::Const {
            dst: 0,
            value: 16,
            next: 4,
        }, // 3
        Op::Read {
            dst: 2,
            address: 0,
            next: 5,
        }, // 4
        Op::Const {
            dst: 1,
            value: intercept,
            next: 6,
        }, // 5
        Op::Const {
            dst: 3,
            value: slope,
            next: 7,
        }, // 6
        Op::Branch {
            test: 2,
            nonzero: 8,
            zero: 12,
        }, // 7
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next: 9,
        }, // 8
        Op::Const {
            dst: 0,
            value: 1,
            next: 10,
        }, // 9
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 11,
        }, // 10
        Op::Branch {
            test: 2,
            nonzero: 8,
            zero: 12,
        }, // 11
        Op::Const {
            dst: 0,
            value: 16,
            next: 13,
        }, // 12
        Op::Read {
            dst: 2,
            address: 0,
            next: 14,
        }, // 13
        Op::Const {
            dst: 3,
            value: exception_at,
            next: 15,
        }, // 14
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: 16,
        }, // 15
        Op::Branch {
            test: 2,
            nonzero: 19,
            zero: 17,
        }, // 16
        Op::Const {
            dst: 3,
            value: 7,
            next: 18,
        }, // 17
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 3,
            next: 19,
        }, // 18
        Op::Const {
            dst: 0,
            value: 10,
            next: 20,
        }, // 19
        Op::Read {
            dst: 2,
            address: 0,
            next: 21,
        }, // 20
        Op::Const {
            dst: 3,
            value: 1,
            next: 22,
        }, // 21
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 3,
            next: 23,
        }, // 22
        Op::Branch {
            test: 2,
            nonzero: 27,
            zero: 24,
        }, // 23
        Op::Const {
            dst: 0,
            value: 11,
            next: 25,
        }, // 24
        Op::Write {
            address: 0,
            value: 1,
            next: 26,
        }, // 25
        Op::Const {
            dst: 3,
            value: 0,
            next: 39,
        }, // 26
        Op::Const {
            dst: 0,
            value: 12,
            next: 28,
        }, // 27
        Op::Read {
            dst: 2,
            address: 0,
            next: 29,
        }, // 28
        Op::Sub {
            dst: 2,
            lhs: 1,
            rhs: 2,
            next: 30,
        }, // 29
        Op::Branch {
            test: 2,
            nonzero: 36,
            zero: 31,
        }, // 30
        Op::Const {
            dst: 2,
            value: 1,
            next: 32,
        }, // 31
        Op::Const {
            dst: 3,
            value: reward,
            next: 33,
        }, // 32
        Op::TransferCompute {
            recipient: 2,
            amount: 3,
            next: 34,
        }, // 33
        Op::Const {
            dst: 1,
            value: 1,
            next: 35,
        }, // 34
        Op::Const {
            dst: 3,
            value: 0,
            next: 37,
        }, // 35
        Op::Const {
            dst: 1,
            value: 0,
            next: 37,
        }, // 36
        Op::Const {
            dst: 0,
            value: 11,
            next: 38,
        }, // 37
        Op::Write {
            address: 0,
            value: 1,
            next: 39,
        }, // 38
        Op::Const {
            dst: 0,
            value: 10,
            next: 40,
        }, // 39
        Op::Const {
            dst: 1,
            value: 0,
            next: 41,
        }, // 40
        Op::Write {
            address: 0,
            value: 1,
            next: 1,
        }, // 41
    ]
}
fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}
fn target(x: i64, a: i64, b: i64, e: i64) -> i64 {
    a * x + b + if x == e { 7 } else { 0 }
}
#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Preserve historical evidence metadata.
    steps: u64,
    probes: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    sales: u64,
    rejected: u64,
    correct: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    peak: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    producer: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    buyer: u64,
}
fn trial(mode: &str, a: i64, b: i64, e: i64, price: i64, reward: i64) -> Row {
    let mut w = World::with_strict_capacity(16, 512, 320);
    let code = producer(mode, price);
    let p0 = code.clone();
    w.load(Process::new(1, code, P)).unwrap();
    w.load(Process::new(2, buyer(a, b, e, reward), B)).unwrap();
    for k in [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 51] {
        set(&mut w, k, 0)
    }
    let xs: Vec<i64> = (0..24).map(|i| 3 + (i * 5) % 8).collect();
    set(&mut w, 51, xs[0]);
    let peak = w.occupied_units();
    let (mut steps, mut probes, mut sales, mut rejected, mut correct) = (0_u64, 0, 0, 0, 0_usize);
    while correct < xs.len() {
        let pp = w.process(1).unwrap();
        let bp = w.process(2).unwrap();
        let (pc, bc, pc0, bc0) = (pp.credits, bp.credits, pp.pc, bp.pc);
        assert!(w.step());
        steps += 1;
        assert!(steps < 40000);
        let p = w.process(1).unwrap();
        let q = w.process(2).unwrap();
        assert!(!p.stopped && !q.stopped);
        assert_eq!(w.total_compute_inventory(), Some(P + B - steps));
        assert_eq!(w.occupied_units(), peak);
        assert_eq!(w.available_compute_pool(), 0);
        let ev = w.events().last().unwrap();
        if ev.process == 1 && matches!(p0[pc0], Op::TransferCompute { .. }) {
            probes += 1;
            assert_eq!(pc - p.credits, price as u64 + 1);
            assert_eq!(q.credits - bc, price as u64);
        }
        if ev.process == 2 && matches!(q.code.nodes[bc0], Op::TransferCompute { .. }) {
            sales += 1;
            assert_eq!(bc - q.credits, reward as u64 + 1);
            assert_eq!(p.credits - pc, reward as u64);
        }
        if ev.process == 2
            && matches!(&ev.kind, EventKind::CellWritten { key: 11, value: 0 })
            && w.cell(10) == Some(2)
        {
            rejected += 1;
        }
        if ev.process == 1 && matches!(&ev.kind, EventKind::CellWritten { key: 13, .. }) {
            assert_eq!(w.cell(11), Some(1));
            assert_eq!(w.cell(13), Some(target(xs[correct], a, b, e)));
        }
        if ev.process == 1 && matches!(&ev.kind, EventKind::CellWritten { key: 14, value: 1 }) {
            correct += 1;
            if correct < xs.len() {
                set(&mut w, 51, xs[correct]);
                set(&mut w, 14, 0);
            }
        }
    }
    assert_eq!(sales, 24);
    assert_eq!(w.process(1).unwrap().code.nodes, p0);
    Row {
        steps,
        probes,
        sales,
        rejected,
        correct,
        peak,
        producer: w.process(1).unwrap().credits,
        buyer: w.process(2).unwrap().credits,
    }
}
#[test]
fn c38_r7_native_paid_unknown_affine() {
    for a in [-2, -1, 0, 1, 2] {
        let b = 3 - a;
        for e in [-1, 2, 4] {
            for price in [6, 40, 100] {
                for reward in [0, 100] {
                    for mode in ["direct", "unchecked", "validated", "relearn"] {
                        let r = trial(mode, a, b, e, price, reward);
                        assert_eq!(r.correct, 24);
                        if mode == "direct" {
                            assert_eq!(r.probes, 24);
                            assert_eq!(r.rejected, 0);
                        }
                        if e == -1 && mode == "validated" {
                            assert_eq!(r.probes, 3);
                            assert_eq!(r.rejected, 0);
                        }
                        if e == -1 && mode == "unchecked" {
                            assert_eq!(r.probes, 2);
                            assert_eq!(r.rejected, 0);
                        }
                        if e == -1 && mode == "relearn" {
                            assert_eq!(r.probes, 72);
                            assert_eq!(r.rejected, 0);
                        }
                        if e == 2 && mode == "validated" {
                            assert_eq!(r.probes, 27);
                            assert_eq!(r.rejected, 0);
                        }
                        if e == 4 && mode == "validated" {
                            assert_eq!(r.rejected, 1);
                        }
                        println!(
                            "a={a} b={b} e={e} price={price} reward={reward} mode={mode} {r:?}"
                        );
                    }
                }
            }
        }
    }
}
