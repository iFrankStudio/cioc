//! C39-R0: sample-induced bounded program search and same-process construction.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const TRAIN: [[i64; 3]; 22] = [
    [0, 0, 0],
    [1, 2, -1],
    [-2, 1, 3],
    [3, -2, 1],
    [-1, -3, -2],
    [2, 0, 3],
    [0, 3, -3],
    [4, 1, -2],
    [-4, 2, 1],
    [1, -1, 0],
    [0, -2, 2],
    [2, 3, 4],
    [5, -4, 2],
    [-3, -1, 4],
    [3, 3, 3],
    [-2, -2, -2],
    [-3, 0, 4],
    [0, 1, -2],
    [-4, 0, 0],
    [0, 1, 2],
    [-3, 0, -4],
    [1, 1, -4],
];
const CREDIT: u64 = 300000;
fn actor(mode: &str) -> Vec<Op> {
    match mode {
        "interpret" => vec![
            Op::Const {
                dst: 0,
                value: 1000,
                next: 1,
            }, // 0
            Op::Const {
                dst: 3,
                value: 20,
                next: 2,
            }, // 1
            Op::Write {
                address: 3,
                value: 0,
                next: 3,
            }, // 2
            Op::Const {
                dst: 3,
                value: 20,
                next: 4,
            }, // 3
            Op::Read {
                dst: 3,
                address: 3,
                next: 5,
            }, // 4
            Op::Read {
                dst: 0,
                address: 3,
                next: 6,
            }, // 5
            Op::Const {
                dst: 2,
                value: 1,
                next: 7,
            }, // 6
            Op::Add {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 8,
            }, // 7
            Op::Read {
                dst: 1,
                address: 3,
                next: 9,
            }, // 8
            Op::Add {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 10,
            }, // 9
            Op::Read {
                dst: 2,
                address: 3,
                next: 11,
            }, // 10
            Op::Const {
                dst: 3,
                value: 24,
                next: 12,
            }, // 11
            Op::Write {
                address: 3,
                value: 2,
                next: 13,
            }, // 12
            Op::Const {
                dst: 3,
                value: 0,
                next: 14,
            }, // 13
            Op::Const {
                dst: 3,
                value: 21,
                next: 15,
            }, // 14
            Op::Read {
                dst: 3,
                address: 3,
                next: 16,
            }, // 15
            Op::Const {
                dst: 2,
                value: 1,
                next: 17,
            }, // 16
            Op::Branch {
                test: 3,
                nonzero: 18,
                zero: 28,
            }, // 17
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 19,
            }, // 18
            Op::Branch {
                test: 3,
                nonzero: 20,
                zero: 31,
            }, // 19
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 21,
            }, // 20
            Op::Branch {
                test: 3,
                nonzero: 22,
                zero: 34,
            }, // 21
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 23,
            }, // 22
            Op::Branch {
                test: 3,
                nonzero: 24,
                zero: 37,
            }, // 23
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 25,
            }, // 24
            Op::Branch {
                test: 3,
                nonzero: 26,
                zero: 40,
            }, // 25
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 27,
            }, // 26
            Op::Branch {
                test: 3,
                nonzero: 43,
                zero: 43,
            }, // 27
            Op::Const {
                dst: 3,
                value: 24,
                next: 29,
            }, // 28
            Op::Read {
                dst: 2,
                address: 3,
                next: 30,
            }, // 29
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 46,
            }, // 30
            Op::Const {
                dst: 3,
                value: 24,
                next: 32,
            }, // 31
            Op::Read {
                dst: 2,
                address: 3,
                next: 33,
            }, // 32
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 46,
            }, // 33
            Op::Const {
                dst: 3,
                value: 24,
                next: 35,
            }, // 34
            Op::Read {
                dst: 2,
                address: 3,
                next: 36,
            }, // 35
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 46,
            }, // 36
            Op::Const {
                dst: 3,
                value: 24,
                next: 38,
            }, // 37
            Op::Read {
                dst: 2,
                address: 3,
                next: 39,
            }, // 38
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 46,
            }, // 39
            Op::Const {
                dst: 3,
                value: 24,
                next: 41,
            }, // 40
            Op::Read {
                dst: 2,
                address: 3,
                next: 42,
            }, // 41
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 46,
            }, // 42
            Op::Const {
                dst: 3,
                value: 24,
                next: 44,
            }, // 43
            Op::Read {
                dst: 2,
                address: 3,
                next: 45,
            }, // 44
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 46,
            }, // 45
            Op::Const {
                dst: 3,
                value: 22,
                next: 47,
            }, // 46
            Op::Read {
                dst: 3,
                address: 3,
                next: 48,
            }, // 47
            Op::Const {
                dst: 2,
                value: 1,
                next: 49,
            }, // 48
            Op::Branch {
                test: 3,
                nonzero: 50,
                zero: 60,
            }, // 49
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 51,
            }, // 50
            Op::Branch {
                test: 3,
                nonzero: 52,
                zero: 63,
            }, // 51
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 53,
            }, // 52
            Op::Branch {
                test: 3,
                nonzero: 54,
                zero: 66,
            }, // 53
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 55,
            }, // 54
            Op::Branch {
                test: 3,
                nonzero: 56,
                zero: 69,
            }, // 55
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 57,
            }, // 56
            Op::Branch {
                test: 3,
                nonzero: 58,
                zero: 72,
            }, // 57
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 59,
            }, // 58
            Op::Branch {
                test: 3,
                nonzero: 75,
                zero: 75,
            }, // 59
            Op::Const {
                dst: 3,
                value: 24,
                next: 61,
            }, // 60
            Op::Read {
                dst: 2,
                address: 3,
                next: 62,
            }, // 61
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 78,
            }, // 62
            Op::Const {
                dst: 3,
                value: 24,
                next: 64,
            }, // 63
            Op::Read {
                dst: 2,
                address: 3,
                next: 65,
            }, // 64
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 78,
            }, // 65
            Op::Const {
                dst: 3,
                value: 24,
                next: 67,
            }, // 66
            Op::Read {
                dst: 2,
                address: 3,
                next: 68,
            }, // 67
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 78,
            }, // 68
            Op::Const {
                dst: 3,
                value: 24,
                next: 70,
            }, // 69
            Op::Read {
                dst: 2,
                address: 3,
                next: 71,
            }, // 70
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 78,
            }, // 71
            Op::Const {
                dst: 3,
                value: 24,
                next: 73,
            }, // 72
            Op::Read {
                dst: 2,
                address: 3,
                next: 74,
            }, // 73
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 78,
            }, // 74
            Op::Const {
                dst: 3,
                value: 24,
                next: 76,
            }, // 75
            Op::Read {
                dst: 2,
                address: 3,
                next: 77,
            }, // 76
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 78,
            }, // 77
            Op::Const {
                dst: 3,
                value: 23,
                next: 79,
            }, // 78
            Op::Read {
                dst: 3,
                address: 3,
                next: 80,
            }, // 79
            Op::Const {
                dst: 2,
                value: 1,
                next: 81,
            }, // 80
            Op::Branch {
                test: 3,
                nonzero: 82,
                zero: 92,
            }, // 81
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 83,
            }, // 82
            Op::Branch {
                test: 3,
                nonzero: 84,
                zero: 95,
            }, // 83
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 85,
            }, // 84
            Op::Branch {
                test: 3,
                nonzero: 86,
                zero: 98,
            }, // 85
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 87,
            }, // 86
            Op::Branch {
                test: 3,
                nonzero: 88,
                zero: 101,
            }, // 87
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 89,
            }, // 88
            Op::Branch {
                test: 3,
                nonzero: 90,
                zero: 104,
            }, // 89
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 91,
            }, // 90
            Op::Branch {
                test: 3,
                nonzero: 107,
                zero: 107,
            }, // 91
            Op::Const {
                dst: 3,
                value: 24,
                next: 93,
            }, // 92
            Op::Read {
                dst: 2,
                address: 3,
                next: 94,
            }, // 93
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 94
            Op::Const {
                dst: 3,
                value: 24,
                next: 96,
            }, // 95
            Op::Read {
                dst: 2,
                address: 3,
                next: 97,
            }, // 96
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 97
            Op::Const {
                dst: 3,
                value: 24,
                next: 99,
            }, // 98
            Op::Read {
                dst: 2,
                address: 3,
                next: 100,
            }, // 99
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 100
            Op::Const {
                dst: 3,
                value: 24,
                next: 102,
            }, // 101
            Op::Read {
                dst: 2,
                address: 3,
                next: 103,
            }, // 102
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 103
            Op::Const {
                dst: 3,
                value: 24,
                next: 105,
            }, // 104
            Op::Read {
                dst: 2,
                address: 3,
                next: 106,
            }, // 105
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 106
            Op::Const {
                dst: 3,
                value: 24,
                next: 108,
            }, // 107
            Op::Read {
                dst: 2,
                address: 3,
                next: 109,
            }, // 108
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 110,
            }, // 109
            Op::Const {
                dst: 3,
                value: 0,
                next: 111,
            }, // 110
            Op::Const {
                dst: 3,
                value: 20,
                next: 112,
            }, // 111
            Op::Read {
                dst: 1,
                address: 3,
                next: 113,
            }, // 112
            Op::Const {
                dst: 2,
                value: 3,
                next: 114,
            }, // 113
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 115,
            }, // 114
            Op::Read {
                dst: 2,
                address: 1,
                next: 116,
            }, // 115
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 2,
                next: 117,
            }, // 116
            Op::Branch {
                test: 3,
                nonzero: 127,
                zero: 118,
            }, // 117
            Op::Const {
                dst: 3,
                value: 20,
                next: 119,
            }, // 118
            Op::Read {
                dst: 0,
                address: 3,
                next: 120,
            }, // 119
            Op::Const {
                dst: 1,
                value: 4,
                next: 121,
            }, // 120
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 122,
            }, // 121
            Op::Const {
                dst: 3,
                value: 20,
                next: 123,
            }, // 122
            Op::Write {
                address: 3,
                value: 0,
                next: 124,
            }, // 123
            Op::Const {
                dst: 1,
                value: 1088,
                next: 125,
            }, // 124
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 126,
            }, // 125
            Op::Branch {
                test: 3,
                nonzero: 3,
                zero: 167,
            }, // 126
            Op::Const {
                dst: 3,
                value: 23,
                next: 128,
            }, // 127
            Op::Read {
                dst: 0,
                address: 3,
                next: 129,
            }, // 128
            Op::Const {
                dst: 1,
                value: 1,
                next: 130,
            }, // 129
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 131,
            }, // 130
            Op::Const {
                dst: 1,
                value: 6,
                next: 132,
            }, // 131
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 133,
            }, // 132
            Op::Branch {
                test: 3,
                nonzero: 134,
                zero: 136,
            }, // 133
            Op::Const {
                dst: 3,
                value: 23,
                next: 135,
            }, // 134
            Op::Write {
                address: 3,
                value: 0,
                next: 0,
            }, // 135
            Op::Const {
                dst: 0,
                value: 0,
                next: 137,
            }, // 136
            Op::Const {
                dst: 3,
                value: 23,
                next: 138,
            }, // 137
            Op::Write {
                address: 3,
                value: 0,
                next: 139,
            }, // 138
            Op::Const {
                dst: 3,
                value: 22,
                next: 140,
            }, // 139
            Op::Read {
                dst: 0,
                address: 3,
                next: 141,
            }, // 140
            Op::Const {
                dst: 1,
                value: 1,
                next: 142,
            }, // 141
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 143,
            }, // 142
            Op::Const {
                dst: 1,
                value: 6,
                next: 144,
            }, // 143
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 145,
            }, // 144
            Op::Branch {
                test: 3,
                nonzero: 146,
                zero: 148,
            }, // 145
            Op::Const {
                dst: 3,
                value: 22,
                next: 147,
            }, // 146
            Op::Write {
                address: 3,
                value: 0,
                next: 0,
            }, // 147
            Op::Const {
                dst: 0,
                value: 0,
                next: 149,
            }, // 148
            Op::Const {
                dst: 3,
                value: 22,
                next: 150,
            }, // 149
            Op::Write {
                address: 3,
                value: 0,
                next: 151,
            }, // 150
            Op::Const {
                dst: 3,
                value: 21,
                next: 152,
            }, // 151
            Op::Read {
                dst: 0,
                address: 3,
                next: 153,
            }, // 152
            Op::Const {
                dst: 1,
                value: 1,
                next: 154,
            }, // 153
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 155,
            }, // 154
            Op::Const {
                dst: 1,
                value: 6,
                next: 156,
            }, // 155
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 157,
            }, // 156
            Op::Branch {
                test: 3,
                nonzero: 158,
                zero: 160,
            }, // 157
            Op::Const {
                dst: 3,
                value: 21,
                next: 159,
            }, // 158
            Op::Write {
                address: 3,
                value: 0,
                next: 0,
            }, // 159
            Op::Const {
                dst: 0,
                value: 0,
                next: 161,
            }, // 160
            Op::Const {
                dst: 3,
                value: 21,
                next: 162,
            }, // 161
            Op::Write {
                address: 3,
                value: 0,
                next: 163,
            }, // 162
            Op::Const {
                dst: 0,
                value: -1,
                next: 164,
            }, // 163
            Op::Const {
                dst: 3,
                value: 60,
                next: 165,
            }, // 164
            Op::Write {
                address: 3,
                value: 0,
                next: 166,
            }, // 165
            Op::Halt,
            Op::Const {
                dst: 0,
                value: 110,
                next: 168,
            }, // 167
            Op::Const {
                dst: 2,
                value: 181,
                next: 169,
            }, // 168
            Op::PatchNext {
                node: 0,
                target: 2,
                next: 170,
            }, // 169
            Op::Const {
                dst: 0,
                value: 1,
                next: 171,
            }, // 170
            Op::Const {
                dst: 3,
                value: 60,
                next: 172,
            }, // 171
            Op::Write {
                address: 3,
                value: 0,
                next: 173,
            }, // 172
            Op::Const {
                dst: 3,
                value: 50,
                next: 174,
            }, // 173
            Op::Read {
                dst: 0,
                address: 3,
                next: 175,
            }, // 174
            Op::Const {
                dst: 3,
                value: 51,
                next: 176,
            }, // 175
            Op::Read {
                dst: 1,
                address: 3,
                next: 177,
            }, // 176
            Op::Const {
                dst: 3,
                value: 52,
                next: 178,
            }, // 177
            Op::Read {
                dst: 2,
                address: 3,
                next: 179,
            }, // 178
            Op::Const {
                dst: 3,
                value: 24,
                next: 180,
            }, // 179
            Op::Write {
                address: 3,
                value: 2,
                next: 13,
            }, // 180
            Op::Const {
                dst: 3,
                value: 53,
                next: 182,
            }, // 181
            Op::Write {
                address: 3,
                value: 0,
                next: 183,
            }, // 182
            Op::Const {
                dst: 0,
                value: 1,
                next: 184,
            }, // 183
            Op::Const {
                dst: 3,
                value: 54,
                next: 185,
            }, // 184
            Op::Write {
                address: 3,
                value: 0,
                next: 173,
            }, // 185
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 186
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 187
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 188
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 189
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 190
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 110,
            }, // 191
        ],
        "construct" => vec![
            Op::Const {
                dst: 0,
                value: 1000,
                next: 1,
            }, // 0
            Op::Const {
                dst: 3,
                value: 20,
                next: 2,
            }, // 1
            Op::Write {
                address: 3,
                value: 0,
                next: 3,
            }, // 2
            Op::Const {
                dst: 3,
                value: 20,
                next: 4,
            }, // 3
            Op::Read {
                dst: 3,
                address: 3,
                next: 5,
            }, // 4
            Op::Read {
                dst: 0,
                address: 3,
                next: 6,
            }, // 5
            Op::Const {
                dst: 2,
                value: 1,
                next: 7,
            }, // 6
            Op::Add {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 8,
            }, // 7
            Op::Read {
                dst: 1,
                address: 3,
                next: 9,
            }, // 8
            Op::Add {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 10,
            }, // 9
            Op::Read {
                dst: 2,
                address: 3,
                next: 11,
            }, // 10
            Op::Const {
                dst: 3,
                value: 24,
                next: 12,
            }, // 11
            Op::Write {
                address: 3,
                value: 2,
                next: 13,
            }, // 12
            Op::Const {
                dst: 3,
                value: 0,
                next: 14,
            }, // 13
            Op::Const {
                dst: 3,
                value: 21,
                next: 15,
            }, // 14
            Op::Read {
                dst: 3,
                address: 3,
                next: 16,
            }, // 15
            Op::Const {
                dst: 2,
                value: 1,
                next: 17,
            }, // 16
            Op::Branch {
                test: 3,
                nonzero: 18,
                zero: 28,
            }, // 17
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 19,
            }, // 18
            Op::Branch {
                test: 3,
                nonzero: 20,
                zero: 31,
            }, // 19
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 21,
            }, // 20
            Op::Branch {
                test: 3,
                nonzero: 22,
                zero: 34,
            }, // 21
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 23,
            }, // 22
            Op::Branch {
                test: 3,
                nonzero: 24,
                zero: 37,
            }, // 23
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 25,
            }, // 24
            Op::Branch {
                test: 3,
                nonzero: 26,
                zero: 40,
            }, // 25
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 27,
            }, // 26
            Op::Branch {
                test: 3,
                nonzero: 43,
                zero: 43,
            }, // 27
            Op::Const {
                dst: 3,
                value: 24,
                next: 29,
            }, // 28
            Op::Read {
                dst: 2,
                address: 3,
                next: 30,
            }, // 29
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 46,
            }, // 30
            Op::Const {
                dst: 3,
                value: 24,
                next: 32,
            }, // 31
            Op::Read {
                dst: 2,
                address: 3,
                next: 33,
            }, // 32
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 46,
            }, // 33
            Op::Const {
                dst: 3,
                value: 24,
                next: 35,
            }, // 34
            Op::Read {
                dst: 2,
                address: 3,
                next: 36,
            }, // 35
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 46,
            }, // 36
            Op::Const {
                dst: 3,
                value: 24,
                next: 38,
            }, // 37
            Op::Read {
                dst: 2,
                address: 3,
                next: 39,
            }, // 38
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 46,
            }, // 39
            Op::Const {
                dst: 3,
                value: 24,
                next: 41,
            }, // 40
            Op::Read {
                dst: 2,
                address: 3,
                next: 42,
            }, // 41
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 46,
            }, // 42
            Op::Const {
                dst: 3,
                value: 24,
                next: 44,
            }, // 43
            Op::Read {
                dst: 2,
                address: 3,
                next: 45,
            }, // 44
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 46,
            }, // 45
            Op::Const {
                dst: 3,
                value: 22,
                next: 47,
            }, // 46
            Op::Read {
                dst: 3,
                address: 3,
                next: 48,
            }, // 47
            Op::Const {
                dst: 2,
                value: 1,
                next: 49,
            }, // 48
            Op::Branch {
                test: 3,
                nonzero: 50,
                zero: 60,
            }, // 49
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 51,
            }, // 50
            Op::Branch {
                test: 3,
                nonzero: 52,
                zero: 63,
            }, // 51
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 53,
            }, // 52
            Op::Branch {
                test: 3,
                nonzero: 54,
                zero: 66,
            }, // 53
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 55,
            }, // 54
            Op::Branch {
                test: 3,
                nonzero: 56,
                zero: 69,
            }, // 55
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 57,
            }, // 56
            Op::Branch {
                test: 3,
                nonzero: 58,
                zero: 72,
            }, // 57
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 59,
            }, // 58
            Op::Branch {
                test: 3,
                nonzero: 75,
                zero: 75,
            }, // 59
            Op::Const {
                dst: 3,
                value: 24,
                next: 61,
            }, // 60
            Op::Read {
                dst: 2,
                address: 3,
                next: 62,
            }, // 61
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 78,
            }, // 62
            Op::Const {
                dst: 3,
                value: 24,
                next: 64,
            }, // 63
            Op::Read {
                dst: 2,
                address: 3,
                next: 65,
            }, // 64
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 78,
            }, // 65
            Op::Const {
                dst: 3,
                value: 24,
                next: 67,
            }, // 66
            Op::Read {
                dst: 2,
                address: 3,
                next: 68,
            }, // 67
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 78,
            }, // 68
            Op::Const {
                dst: 3,
                value: 24,
                next: 70,
            }, // 69
            Op::Read {
                dst: 2,
                address: 3,
                next: 71,
            }, // 70
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 78,
            }, // 71
            Op::Const {
                dst: 3,
                value: 24,
                next: 73,
            }, // 72
            Op::Read {
                dst: 2,
                address: 3,
                next: 74,
            }, // 73
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 78,
            }, // 74
            Op::Const {
                dst: 3,
                value: 24,
                next: 76,
            }, // 75
            Op::Read {
                dst: 2,
                address: 3,
                next: 77,
            }, // 76
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 78,
            }, // 77
            Op::Const {
                dst: 3,
                value: 23,
                next: 79,
            }, // 78
            Op::Read {
                dst: 3,
                address: 3,
                next: 80,
            }, // 79
            Op::Const {
                dst: 2,
                value: 1,
                next: 81,
            }, // 80
            Op::Branch {
                test: 3,
                nonzero: 82,
                zero: 92,
            }, // 81
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 83,
            }, // 82
            Op::Branch {
                test: 3,
                nonzero: 84,
                zero: 95,
            }, // 83
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 85,
            }, // 84
            Op::Branch {
                test: 3,
                nonzero: 86,
                zero: 98,
            }, // 85
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 87,
            }, // 86
            Op::Branch {
                test: 3,
                nonzero: 88,
                zero: 101,
            }, // 87
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 89,
            }, // 88
            Op::Branch {
                test: 3,
                nonzero: 90,
                zero: 104,
            }, // 89
            Op::Sub {
                dst: 3,
                lhs: 3,
                rhs: 2,
                next: 91,
            }, // 90
            Op::Branch {
                test: 3,
                nonzero: 107,
                zero: 107,
            }, // 91
            Op::Const {
                dst: 3,
                value: 24,
                next: 93,
            }, // 92
            Op::Read {
                dst: 2,
                address: 3,
                next: 94,
            }, // 93
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 94
            Op::Const {
                dst: 3,
                value: 24,
                next: 96,
            }, // 95
            Op::Read {
                dst: 2,
                address: 3,
                next: 97,
            }, // 96
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 97
            Op::Const {
                dst: 3,
                value: 24,
                next: 99,
            }, // 98
            Op::Read {
                dst: 2,
                address: 3,
                next: 100,
            }, // 99
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 100
            Op::Const {
                dst: 3,
                value: 24,
                next: 102,
            }, // 101
            Op::Read {
                dst: 2,
                address: 3,
                next: 103,
            }, // 102
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 103
            Op::Const {
                dst: 3,
                value: 24,
                next: 105,
            }, // 104
            Op::Read {
                dst: 2,
                address: 3,
                next: 106,
            }, // 105
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 106
            Op::Const {
                dst: 3,
                value: 24,
                next: 108,
            }, // 107
            Op::Read {
                dst: 2,
                address: 3,
                next: 109,
            }, // 108
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 110,
            }, // 109
            Op::Const {
                dst: 3,
                value: 0,
                next: 111,
            }, // 110
            Op::Const {
                dst: 3,
                value: 20,
                next: 112,
            }, // 111
            Op::Read {
                dst: 1,
                address: 3,
                next: 113,
            }, // 112
            Op::Const {
                dst: 2,
                value: 3,
                next: 114,
            }, // 113
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 115,
            }, // 114
            Op::Read {
                dst: 2,
                address: 1,
                next: 116,
            }, // 115
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 2,
                next: 117,
            }, // 116
            Op::Branch {
                test: 3,
                nonzero: 127,
                zero: 118,
            }, // 117
            Op::Const {
                dst: 3,
                value: 20,
                next: 119,
            }, // 118
            Op::Read {
                dst: 0,
                address: 3,
                next: 120,
            }, // 119
            Op::Const {
                dst: 1,
                value: 4,
                next: 121,
            }, // 120
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 122,
            }, // 121
            Op::Const {
                dst: 3,
                value: 20,
                next: 123,
            }, // 122
            Op::Write {
                address: 3,
                value: 0,
                next: 124,
            }, // 123
            Op::Const {
                dst: 1,
                value: 1088,
                next: 125,
            }, // 124
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 126,
            }, // 125
            Op::Branch {
                test: 3,
                nonzero: 3,
                zero: 167,
            }, // 126
            Op::Const {
                dst: 3,
                value: 23,
                next: 128,
            }, // 127
            Op::Read {
                dst: 0,
                address: 3,
                next: 129,
            }, // 128
            Op::Const {
                dst: 1,
                value: 1,
                next: 130,
            }, // 129
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 131,
            }, // 130
            Op::Const {
                dst: 1,
                value: 6,
                next: 132,
            }, // 131
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 133,
            }, // 132
            Op::Branch {
                test: 3,
                nonzero: 134,
                zero: 136,
            }, // 133
            Op::Const {
                dst: 3,
                value: 23,
                next: 135,
            }, // 134
            Op::Write {
                address: 3,
                value: 0,
                next: 0,
            }, // 135
            Op::Const {
                dst: 0,
                value: 0,
                next: 137,
            }, // 136
            Op::Const {
                dst: 3,
                value: 23,
                next: 138,
            }, // 137
            Op::Write {
                address: 3,
                value: 0,
                next: 139,
            }, // 138
            Op::Const {
                dst: 3,
                value: 22,
                next: 140,
            }, // 139
            Op::Read {
                dst: 0,
                address: 3,
                next: 141,
            }, // 140
            Op::Const {
                dst: 1,
                value: 1,
                next: 142,
            }, // 141
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 143,
            }, // 142
            Op::Const {
                dst: 1,
                value: 6,
                next: 144,
            }, // 143
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 145,
            }, // 144
            Op::Branch {
                test: 3,
                nonzero: 146,
                zero: 148,
            }, // 145
            Op::Const {
                dst: 3,
                value: 22,
                next: 147,
            }, // 146
            Op::Write {
                address: 3,
                value: 0,
                next: 0,
            }, // 147
            Op::Const {
                dst: 0,
                value: 0,
                next: 149,
            }, // 148
            Op::Const {
                dst: 3,
                value: 22,
                next: 150,
            }, // 149
            Op::Write {
                address: 3,
                value: 0,
                next: 151,
            }, // 150
            Op::Const {
                dst: 3,
                value: 21,
                next: 152,
            }, // 151
            Op::Read {
                dst: 0,
                address: 3,
                next: 153,
            }, // 152
            Op::Const {
                dst: 1,
                value: 1,
                next: 154,
            }, // 153
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 155,
            }, // 154
            Op::Const {
                dst: 1,
                value: 6,
                next: 156,
            }, // 155
            Op::Sub {
                dst: 3,
                lhs: 0,
                rhs: 1,
                next: 157,
            }, // 156
            Op::Branch {
                test: 3,
                nonzero: 158,
                zero: 160,
            }, // 157
            Op::Const {
                dst: 3,
                value: 21,
                next: 159,
            }, // 158
            Op::Write {
                address: 3,
                value: 0,
                next: 0,
            }, // 159
            Op::Const {
                dst: 0,
                value: 0,
                next: 161,
            }, // 160
            Op::Const {
                dst: 3,
                value: 21,
                next: 162,
            }, // 161
            Op::Write {
                address: 3,
                value: 0,
                next: 163,
            }, // 162
            Op::Const {
                dst: 0,
                value: -1,
                next: 164,
            }, // 163
            Op::Const {
                dst: 3,
                value: 60,
                next: 165,
            }, // 164
            Op::Write {
                address: 3,
                value: 0,
                next: 166,
            }, // 165
            Op::Halt,
            Op::Const {
                dst: 0,
                value: 13,
                next: 168,
            }, // 167
            Op::Const {
                dst: 3,
                value: 21,
                next: 169,
            }, // 168
            Op::Read {
                dst: 1,
                address: 3,
                next: 170,
            }, // 169
            Op::Const {
                dst: 2,
                value: 213,
                next: 171,
            }, // 170
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 172,
            }, // 171
            Op::CloneNode {
                dst: 2,
                source: 1,
                next: 173,
            }, // 172
            Op::PatchNext {
                node: 0,
                target: 2,
                next: 174,
            }, // 173
            Op::Const {
                dst: 1,
                value: 0,
                next: 175,
            }, // 174
            Op::Add {
                dst: 0,
                lhs: 2,
                rhs: 1,
                next: 176,
            }, // 175
            Op::Const {
                dst: 3,
                value: 22,
                next: 177,
            }, // 176
            Op::Read {
                dst: 1,
                address: 3,
                next: 178,
            }, // 177
            Op::Const {
                dst: 2,
                value: 213,
                next: 179,
            }, // 178
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 180,
            }, // 179
            Op::CloneNode {
                dst: 2,
                source: 1,
                next: 181,
            }, // 180
            Op::PatchNext {
                node: 0,
                target: 2,
                next: 182,
            }, // 181
            Op::Const {
                dst: 1,
                value: 0,
                next: 183,
            }, // 182
            Op::Add {
                dst: 0,
                lhs: 2,
                rhs: 1,
                next: 184,
            }, // 183
            Op::Const {
                dst: 3,
                value: 23,
                next: 185,
            }, // 184
            Op::Read {
                dst: 1,
                address: 3,
                next: 186,
            }, // 185
            Op::Const {
                dst: 2,
                value: 213,
                next: 187,
            }, // 186
            Op::Add {
                dst: 1,
                lhs: 1,
                rhs: 2,
                next: 188,
            }, // 187
            Op::CloneNode {
                dst: 2,
                source: 1,
                next: 189,
            }, // 188
            Op::PatchNext {
                node: 0,
                target: 2,
                next: 190,
            }, // 189
            Op::Const {
                dst: 1,
                value: 0,
                next: 191,
            }, // 190
            Op::Add {
                dst: 0,
                lhs: 2,
                rhs: 1,
                next: 192,
            }, // 191
            Op::Const {
                dst: 2,
                value: 110,
                next: 193,
            }, // 192
            Op::PatchNext {
                node: 0,
                target: 2,
                next: 194,
            }, // 193
            Op::Const {
                dst: 0,
                value: 110,
                next: 195,
            }, // 194
            Op::Const {
                dst: 2,
                value: 208,
                next: 196,
            }, // 195
            Op::PatchNext {
                node: 0,
                target: 2,
                next: 197,
            }, // 196
            Op::Const {
                dst: 0,
                value: 1,
                next: 198,
            }, // 197
            Op::Const {
                dst: 3,
                value: 60,
                next: 199,
            }, // 198
            Op::Write {
                address: 3,
                value: 0,
                next: 200,
            }, // 199
            Op::Const {
                dst: 3,
                value: 50,
                next: 201,
            }, // 200
            Op::Read {
                dst: 0,
                address: 3,
                next: 202,
            }, // 201
            Op::Const {
                dst: 3,
                value: 51,
                next: 203,
            }, // 202
            Op::Read {
                dst: 1,
                address: 3,
                next: 204,
            }, // 203
            Op::Const {
                dst: 3,
                value: 52,
                next: 205,
            }, // 204
            Op::Read {
                dst: 2,
                address: 3,
                next: 206,
            }, // 205
            Op::Const {
                dst: 3,
                value: 24,
                next: 207,
            }, // 206
            Op::Write {
                address: 3,
                value: 2,
                next: 13,
            }, // 207
            Op::Const {
                dst: 3,
                value: 53,
                next: 209,
            }, // 208
            Op::Write {
                address: 3,
                value: 0,
                next: 210,
            }, // 209
            Op::Const {
                dst: 0,
                value: 1,
                next: 211,
            }, // 210
            Op::Const {
                dst: 3,
                value: 54,
                next: 212,
            }, // 211
            Op::Write {
                address: 3,
                value: 0,
                next: 200,
            }, // 212
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 213
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 214
            Op::Add {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 215
            Op::Sub {
                dst: 0,
                lhs: 0,
                rhs: 2,
                next: 110,
            }, // 216
            Op::LessThan {
                dst: 0,
                lhs: 0,
                rhs: 1,
                next: 110,
            }, // 217
            Op::LessThan {
                dst: 0,
                lhs: 1,
                rhs: 0,
                next: 110,
            }, // 218
        ],
        _ => unreachable!(),
    }
}
fn evaluate(recipe: [usize; 3], v: [i64; 3]) -> i64 {
    let [mut a, x, y] = v;
    for d in recipe {
        a = match d {
            0 => a + x,
            1 => a - x,
            2 => a + y,
            3 => a - y,
            4 => i64::from(a < x),
            5 => i64::from(x < a),
            _ => unreachable!(),
        };
    }
    a
}
fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}
#[derive(Debug)]
struct Row {
    #[allow(dead_code)] // Preserve historical evidence metadata.
    steps: u64,
    training: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    production: u64,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    peak: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    clones: usize,
    #[allow(dead_code)] // Preserve historical evidence metadata.
    patches: usize,
    correct: usize,
    selected: [usize; 3],
}
fn trial(mode: &str, recipe: [usize; 3], cases: &[[i64; 3]]) -> Row {
    let original = actor(mode);
    let initial = original.len();
    let mut w = World::with_strict_capacity(128, 384, 512).with_native_executable_edit_trace();
    w.load(Process::new(1, original.clone(), CREDIT)).unwrap();
    for (i, v) in TRAIN.iter().enumerate() {
        for (j, x) in [v[0], v[1], v[2], evaluate(recipe, *v)]
            .into_iter()
            .enumerate()
        {
            set(&mut w, 1000 + 4 * i as i64 + j as i64, x);
        }
    }
    let (mut steps, mut training, mut peak, mut clones, mut patches, mut correct) =
        (0_u64, 0_u64, w.occupied_units(), 0_usize, 0_usize, 0_usize);
    let mut selected = [0_usize; 3];
    while correct < cases.len() {
        let p = w.process(1).unwrap();
        let pc = p.pc;
        let op = p.code.nodes[pc].clone();
        let before = p.code.nodes.len();
        assert!(w.step());
        steps += 1;
        assert!(steps < CREDIT);
        assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
        assert_eq!(w.available_compute_pool(), 0);
        let p = w.process(1).unwrap();
        assert!(!p.stopped);
        let e = w.events().last().unwrap();
        assert!(!matches!(&e.kind, EventKind::Trapped(_)));
        if matches!(op, Op::CloneNode { .. }) {
            clones += 1;
            assert_eq!(p.code.nodes.len(), before + 1);
        }
        if matches!(op, Op::PatchNext { .. }) {
            patches += 1;
        }
        peak = peak.max(w.occupied_units());
        assert!(peak <= 512);
        if matches!(&e.kind, EventKind::CellWritten { key: 60, value: 1 }) {
            assert_eq!(training, 0);
            training = steps;
            selected = [21, 22, 23].map(|k| w.cell(k).unwrap_or(0) as usize);
            assert!(TRAIN
                .iter()
                .all(|v| evaluate(selected, *v) == evaluate(recipe, *v)));
            let p = w.process(1).unwrap();
            if mode == "construct" {
                assert_eq!(p.code.nodes.len(), initial + 3);
                assert_eq!(clones, 3);
                let entry = 13;
                let exit = 110;
                match p.code.nodes[entry] {
                    Op::Const { next, .. } => assert_eq!(next, initial),
                    _ => panic!("entry"),
                };
                for i in 0..3 {
                    let target = if i == 2 { exit } else { initial + i + 1 };
                    let mut expected = original[213 + selected[i]].clone();
                    match &mut expected {
                        Op::Add { next, .. } | Op::Sub { next, .. } | Op::LessThan { next, .. } => {
                            *next = target
                        }
                        _ => panic!("template"),
                    };
                    assert_eq!(p.code.nodes[initial + i], expected);
                }
            } else {
                assert_eq!(p.code.nodes.len(), initial);
                assert_eq!(clones, 0);
            }
            let v = cases[0];
            for (j, k) in [50, 51, 52].into_iter().enumerate() {
                set(&mut w, k, v[j]);
            }
            set(&mut w, 54, 0);
        } else if matches!(&e.kind, EventKind::CellWritten { key: 54, value: 1 }) {
            assert!(training > 0);
            assert_eq!(w.cell(53), Some(evaluate(recipe, cases[correct])));
            correct += 1;
            if correct < cases.len() {
                let v = cases[correct];
                for (j, k) in [50, 51, 52].into_iter().enumerate() {
                    set(&mut w, k, v[j]);
                }
                set(&mut w, 54, 0);
            }
        }
    }
    assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
    assert_eq!(w.graph_count(), 0);
    assert_eq!(patches, if mode == "construct" { 5 } else { 1 });
    Row {
        steps,
        training,
        production: steps - training,
        peak,
        clones,
        patches,
        correct,
        selected,
    }
}
#[test]
fn c39_r0_sample_induced_construction() {
    let mut hold = Vec::new();
    for a in -4..=4 {
        for x in -4..=4 {
            for y in -4..=4 {
                let v = [a, x, y];
                if !TRAIN.contains(&v) {
                    hold.push(v);
                }
            }
        }
    }
    for n in [8, 64, 256] {
        let cases: Vec<_> = (0..n).map(|i| hold[(i * 137 + 17) % hold.len()]).collect();
        for k in 0..216 {
            let recipe = [k / 36, (k / 6) % 6, k % 6];
            let a = trial("interpret", recipe, &cases);
            let b = trial("construct", recipe, &cases);
            assert_eq!(a.selected, b.selected);
            assert_eq!(a.correct, n);
            assert_eq!(b.correct, n);
            assert_eq!(b.training - a.training, 27);
            println!("n={n} recipe={k} interpret={a:?} construct={b:?}");
        }
    }
}
