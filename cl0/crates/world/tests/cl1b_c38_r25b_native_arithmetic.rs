//! C38-R25b isolated native exact equal-spacing arithmetic; no production or host fit in actor.
use cl0_world::{EventKind, Intervention, Op, Process, World};
fn fit_code() -> Vec<Op> {
    vec![
        Op::SenseOwnCredits { dst: 1, next: 1 }, // 0
        Op::Const {
            dst: 2,
            value: 6000,
            next: 2,
        }, // 1
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 3,
        }, // 2
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 4,
        }, // 3
        Op::Const {
            dst: 0,
            value: 1,
            next: 5,
        }, // 4
        Op::Read {
            dst: 1,
            address: 0,
            next: 6,
        }, // 5
        Op::Const {
            dst: 2,
            value: 4,
            next: 7,
        }, // 6
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 8,
        }, // 7
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 9,
        }, // 8
        Op::Const {
            dst: 2,
            value: 31,
            next: 10,
        }, // 9
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 11,
        }, // 10
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 12,
        }, // 11
        Op::Const {
            dst: 0,
            value: 3,
            next: 13,
        }, // 12
        Op::Read {
            dst: 1,
            address: 0,
            next: 14,
        }, // 13
        Op::Const {
            dst: 2,
            value: 4,
            next: 15,
        }, // 14
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 16,
        }, // 15
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 17,
        }, // 16
        Op::Const {
            dst: 2,
            value: 31,
            next: 18,
        }, // 17
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 19,
        }, // 18
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 20,
        }, // 19
        Op::Const {
            dst: 0,
            value: 5,
            next: 21,
        }, // 20
        Op::Read {
            dst: 1,
            address: 0,
            next: 22,
        }, // 21
        Op::Const {
            dst: 2,
            value: 4,
            next: 23,
        }, // 22
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 24,
        }, // 23
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 25,
        }, // 24
        Op::Const {
            dst: 2,
            value: 31,
            next: 26,
        }, // 25
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 27,
        }, // 26
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 28,
        }, // 27
        Op::Const {
            dst: 0,
            value: 2,
            next: 29,
        }, // 28
        Op::Read {
            dst: 1,
            address: 0,
            next: 30,
        }, // 29
        Op::Const {
            dst: 2,
            value: -2048,
            next: 31,
        }, // 30
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 32,
        }, // 31
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 33,
        }, // 32
        Op::Const {
            dst: 2,
            value: 2048,
            next: 34,
        }, // 33
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 35,
        }, // 34
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 36,
        }, // 35
        Op::Const {
            dst: 0,
            value: 4,
            next: 37,
        }, // 36
        Op::Read {
            dst: 1,
            address: 0,
            next: 38,
        }, // 37
        Op::Const {
            dst: 2,
            value: -2048,
            next: 39,
        }, // 38
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 40,
        }, // 39
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 41,
        }, // 40
        Op::Const {
            dst: 2,
            value: 2048,
            next: 42,
        }, // 41
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 43,
        }, // 42
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 44,
        }, // 43
        Op::Const {
            dst: 0,
            value: 6,
            next: 45,
        }, // 44
        Op::Read {
            dst: 1,
            address: 0,
            next: 46,
        }, // 45
        Op::Const {
            dst: 2,
            value: -2048,
            next: 47,
        }, // 46
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 48,
        }, // 47
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 49,
        }, // 48
        Op::Const {
            dst: 2,
            value: 2048,
            next: 50,
        }, // 49
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 51,
        }, // 50
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 52,
        }, // 51
        Op::Const {
            dst: 0,
            value: 1,
            next: 53,
        }, // 52
        Op::Read {
            dst: 1,
            address: 0,
            next: 54,
        }, // 53
        Op::Const {
            dst: 0,
            value: 5,
            next: 55,
        }, // 54
        Op::Read {
            dst: 2,
            address: 0,
            next: 56,
        }, // 55
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 57,
        }, // 56
        Op::Branch {
            test: 3,
            nonzero: 58,
            zero: 82,
        }, // 57
        Op::Const {
            dst: 0,
            value: 1,
            next: 59,
        }, // 58
        Op::Read {
            dst: 1,
            address: 0,
            next: 60,
        }, // 59
        Op::Const {
            dst: 0,
            value: 7,
            next: 61,
        }, // 60
        Op::Write {
            address: 0,
            value: 1,
            next: 62,
        }, // 61
        Op::Const {
            dst: 0,
            value: 5,
            next: 63,
        }, // 62
        Op::Read {
            dst: 1,
            address: 0,
            next: 64,
        }, // 63
        Op::Const {
            dst: 0,
            value: 1,
            next: 65,
        }, // 64
        Op::Write {
            address: 0,
            value: 1,
            next: 66,
        }, // 65
        Op::Const {
            dst: 0,
            value: 7,
            next: 67,
        }, // 66
        Op::Read {
            dst: 1,
            address: 0,
            next: 68,
        }, // 67
        Op::Const {
            dst: 0,
            value: 5,
            next: 69,
        }, // 68
        Op::Write {
            address: 0,
            value: 1,
            next: 70,
        }, // 69
        Op::Const {
            dst: 0,
            value: 2,
            next: 71,
        }, // 70
        Op::Read {
            dst: 1,
            address: 0,
            next: 72,
        }, // 71
        Op::Const {
            dst: 0,
            value: 7,
            next: 73,
        }, // 72
        Op::Write {
            address: 0,
            value: 1,
            next: 74,
        }, // 73
        Op::Const {
            dst: 0,
            value: 6,
            next: 75,
        }, // 74
        Op::Read {
            dst: 1,
            address: 0,
            next: 76,
        }, // 75
        Op::Const {
            dst: 0,
            value: 2,
            next: 77,
        }, // 76
        Op::Write {
            address: 0,
            value: 1,
            next: 78,
        }, // 77
        Op::Const {
            dst: 0,
            value: 7,
            next: 79,
        }, // 78
        Op::Read {
            dst: 1,
            address: 0,
            next: 80,
        }, // 79
        Op::Const {
            dst: 0,
            value: 6,
            next: 81,
        }, // 80
        Op::Write {
            address: 0,
            value: 1,
            next: 82,
        }, // 81
        Op::Const {
            dst: 0,
            value: 3,
            next: 83,
        }, // 82
        Op::Read {
            dst: 1,
            address: 0,
            next: 84,
        }, // 83
        Op::Const {
            dst: 0,
            value: 1,
            next: 85,
        }, // 84
        Op::Read {
            dst: 2,
            address: 0,
            next: 86,
        }, // 85
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 87,
        }, // 86
        Op::Const {
            dst: 0,
            value: 8,
            next: 88,
        }, // 87
        Op::Write {
            address: 0,
            value: 3,
            next: 89,
        }, // 88
        Op::Const {
            dst: 0,
            value: 5,
            next: 90,
        }, // 89
        Op::Read {
            dst: 1,
            address: 0,
            next: 91,
        }, // 90
        Op::Const {
            dst: 0,
            value: 3,
            next: 92,
        }, // 91
        Op::Read {
            dst: 2,
            address: 0,
            next: 93,
        }, // 92
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 94,
        }, // 93
        Op::Const {
            dst: 0,
            value: 9,
            next: 95,
        }, // 94
        Op::Write {
            address: 0,
            value: 3,
            next: 96,
        }, // 95
        Op::Const {
            dst: 0,
            value: 8,
            next: 97,
        }, // 96
        Op::Read {
            dst: 1,
            address: 0,
            next: 98,
        }, // 97
        Op::Const {
            dst: 0,
            value: 9,
            next: 99,
        }, // 98
        Op::Read {
            dst: 2,
            address: 0,
            next: 100,
        }, // 99
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 101,
        }, // 100
        Op::Branch {
            test: 3,
            nonzero: 242,
            zero: 102,
        }, // 101
        Op::Const {
            dst: 2,
            value: 0,
            next: 103,
        }, // 102
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 104,
        }, // 103
        Op::Branch {
            test: 3,
            nonzero: 105,
            zero: 242,
        }, // 104
        Op::Const {
            dst: 0,
            value: 8,
            next: 106,
        }, // 105
        Op::Read {
            dst: 1,
            address: 0,
            next: 107,
        }, // 106
        Op::Const {
            dst: 0,
            value: 8,
            next: 108,
        }, // 107
        Op::Read {
            dst: 2,
            address: 0,
            next: 109,
        }, // 108
        Op::Const {
            dst: 3,
            value: 0,
            next: 110,
        }, // 109
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 1,
            next: 111,
        }, // 110
        Op::Const {
            dst: 0,
            value: 1,
            next: 112,
        }, // 111
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 113,
        }, // 112
        Op::Branch {
            test: 2,
            nonzero: 110,
            zero: 114,
        }, // 113
        Op::Const {
            dst: 0,
            value: 10,
            next: 115,
        }, // 114
        Op::Write {
            address: 0,
            value: 3,
            next: 116,
        }, // 115
        Op::Const {
            dst: 0,
            value: 6,
            next: 117,
        }, // 116
        Op::Read {
            dst: 1,
            address: 0,
            next: 118,
        }, // 117
        Op::Const {
            dst: 0,
            value: 4,
            next: 119,
        }, // 118
        Op::Read {
            dst: 2,
            address: 0,
            next: 120,
        }, // 119
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 121,
        }, // 120
        Op::Const {
            dst: 0,
            value: 11,
            next: 122,
        }, // 121
        Op::Write {
            address: 0,
            value: 3,
            next: 123,
        }, // 122
        Op::Const {
            dst: 0,
            value: 4,
            next: 124,
        }, // 123
        Op::Read {
            dst: 1,
            address: 0,
            next: 125,
        }, // 124
        Op::Const {
            dst: 0,
            value: 2,
            next: 126,
        }, // 125
        Op::Read {
            dst: 2,
            address: 0,
            next: 127,
        }, // 126
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 128,
        }, // 127
        Op::Const {
            dst: 0,
            value: 12,
            next: 129,
        }, // 128
        Op::Write {
            address: 0,
            value: 3,
            next: 130,
        }, // 129
        Op::Const {
            dst: 0,
            value: 11,
            next: 131,
        }, // 130
        Op::Read {
            dst: 1,
            address: 0,
            next: 132,
        }, // 131
        Op::Const {
            dst: 0,
            value: 12,
            next: 133,
        }, // 132
        Op::Read {
            dst: 2,
            address: 0,
            next: 134,
        }, // 133
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 135,
        }, // 134
        Op::Const {
            dst: 0,
            value: 13,
            next: 136,
        }, // 135
        Op::Write {
            address: 0,
            value: 3,
            next: 137,
        }, // 136
        Op::Const {
            dst: 0,
            value: 13,
            next: 138,
        }, // 137
        Op::Read {
            dst: 1,
            address: 0,
            next: 139,
        }, // 138
        Op::Const {
            dst: 0,
            value: 10,
            next: 140,
        }, // 139
        Op::Read {
            dst: 2,
            address: 0,
            next: 141,
        }, // 140
        Op::Const {
            dst: 3,
            value: 0,
            next: 142,
        }, // 141
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 3,
            next: 143,
        }, // 142
        Op::Branch {
            test: 0,
            nonzero: 144,
            zero: 147,
        }, // 143
        Op::Sub {
            dst: 1,
            lhs: 3,
            rhs: 1,
            next: 145,
        }, // 144
        Op::Const {
            dst: 3,
            value: 1,
            next: 146,
        }, // 145
        Op::Const {
            dst: 0,
            value: 0,
            next: 148,
        }, // 146
        Op::Const {
            dst: 3,
            value: 0,
            next: 148,
        }, // 147
        Op::Const {
            dst: 0,
            value: 14,
            next: 149,
        }, // 148
        Op::Write {
            address: 0,
            value: 3,
            next: 150,
        }, // 149
        Op::Const {
            dst: 3,
            value: 0,
            next: 151,
        }, // 150
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 2,
            next: 152,
        }, // 151
        Op::Branch {
            test: 0,
            nonzero: 159,
            zero: 153,
        }, // 152
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 154,
        }, // 153
        Op::Const {
            dst: 0,
            value: 1,
            next: 155,
        }, // 154
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 0,
            next: 156,
        }, // 155
        Op::Const {
            dst: 0,
            value: 65,
            next: 157,
        }, // 156
        Op::LessThan {
            dst: 0,
            lhs: 3,
            rhs: 0,
            next: 158,
        }, // 157
        Op::Branch {
            test: 0,
            nonzero: 151,
            zero: 242,
        }, // 158
        Op::Branch {
            test: 1,
            nonzero: 242,
            zero: 160,
        }, // 159
        Op::Const {
            dst: 0,
            value: 14,
            next: 161,
        }, // 160
        Op::Read {
            dst: 1,
            address: 0,
            next: 162,
        }, // 161
        Op::Branch {
            test: 1,
            nonzero: 163,
            zero: 165,
        }, // 162
        Op::Const {
            dst: 0,
            value: 0,
            next: 164,
        }, // 163
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 3,
            next: 165,
        }, // 164
        Op::Const {
            dst: 0,
            value: 15,
            next: 166,
        }, // 165
        Op::Write {
            address: 0,
            value: 3,
            next: 167,
        }, // 166
        Op::Const {
            dst: 0,
            value: 8,
            next: 168,
        }, // 167
        Op::Read {
            dst: 1,
            address: 0,
            next: 169,
        }, // 168
        Op::Const {
            dst: 2,
            value: 0,
            next: 170,
        }, // 169
        Op::Const {
            dst: 3,
            value: 0,
            next: 171,
        }, // 170
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 172,
        }, // 171
        Op::Const {
            dst: 0,
            value: 15,
            next: 173,
        }, // 172
        Op::Read {
            dst: 0,
            address: 0,
            next: 174,
        }, // 173
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 175,
        }, // 174
        Op::Const {
            dst: 0,
            value: 1,
            next: 176,
        }, // 175
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 0,
            next: 177,
        }, // 176
        Op::Branch {
            test: 1,
            nonzero: 171,
            zero: 178,
        }, // 177
        Op::Const {
            dst: 0,
            value: 16,
            next: 179,
        }, // 178
        Op::Write {
            address: 0,
            value: 3,
            next: 180,
        }, // 179
        Op::Const {
            dst: 0,
            value: 12,
            next: 181,
        }, // 180
        Op::Read {
            dst: 1,
            address: 0,
            next: 182,
        }, // 181
        Op::Const {
            dst: 0,
            value: 16,
            next: 183,
        }, // 182
        Op::Read {
            dst: 2,
            address: 0,
            next: 184,
        }, // 183
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 185,
        }, // 184
        Op::Const {
            dst: 0,
            value: 17,
            next: 186,
        }, // 185
        Op::Write {
            address: 0,
            value: 3,
            next: 187,
        }, // 186
        Op::Const {
            dst: 0,
            value: 17,
            next: 188,
        }, // 187
        Op::Read {
            dst: 1,
            address: 0,
            next: 189,
        }, // 188
        Op::Const {
            dst: 0,
            value: 8,
            next: 190,
        }, // 189
        Op::Read {
            dst: 2,
            address: 0,
            next: 191,
        }, // 190
        Op::Const {
            dst: 3,
            value: 0,
            next: 192,
        }, // 191
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 3,
            next: 193,
        }, // 192
        Op::Branch {
            test: 0,
            nonzero: 194,
            zero: 197,
        }, // 193
        Op::Sub {
            dst: 1,
            lhs: 3,
            rhs: 1,
            next: 195,
        }, // 194
        Op::Const {
            dst: 3,
            value: 1,
            next: 196,
        }, // 195
        Op::Const {
            dst: 0,
            value: 0,
            next: 198,
        }, // 196
        Op::Const {
            dst: 3,
            value: 0,
            next: 198,
        }, // 197
        Op::Const {
            dst: 0,
            value: 14,
            next: 199,
        }, // 198
        Op::Write {
            address: 0,
            value: 3,
            next: 200,
        }, // 199
        Op::Const {
            dst: 3,
            value: 0,
            next: 201,
        }, // 200
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 2,
            next: 202,
        }, // 201
        Op::Branch {
            test: 0,
            nonzero: 209,
            zero: 203,
        }, // 202
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 204,
        }, // 203
        Op::Const {
            dst: 0,
            value: 1,
            next: 205,
        }, // 204
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 0,
            next: 206,
        }, // 205
        Op::Const {
            dst: 0,
            value: 257,
            next: 207,
        }, // 206
        Op::LessThan {
            dst: 0,
            lhs: 3,
            rhs: 0,
            next: 208,
        }, // 207
        Op::Branch {
            test: 0,
            nonzero: 201,
            zero: 242,
        }, // 208
        Op::Branch {
            test: 1,
            nonzero: 242,
            zero: 210,
        }, // 209
        Op::Const {
            dst: 0,
            value: 14,
            next: 211,
        }, // 210
        Op::Read {
            dst: 1,
            address: 0,
            next: 212,
        }, // 211
        Op::Branch {
            test: 1,
            nonzero: 213,
            zero: 215,
        }, // 212
        Op::Const {
            dst: 0,
            value: 0,
            next: 214,
        }, // 213
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 3,
            next: 215,
        }, // 214
        Op::Const {
            dst: 0,
            value: 18,
            next: 216,
        }, // 215
        Op::Write {
            address: 0,
            value: 3,
            next: 217,
        }, // 216
        Op::Const {
            dst: 0,
            value: 2,
            next: 218,
        }, // 217
        Op::Read {
            dst: 1,
            address: 0,
            next: 219,
        }, // 218
        Op::Const {
            dst: 0,
            value: 18,
            next: 220,
        }, // 219
        Op::Read {
            dst: 2,
            address: 0,
            next: 221,
        }, // 220
        Op::Const {
            dst: 0,
            value: 1,
            next: 222,
        }, // 221
        Op::Read {
            dst: 3,
            address: 0,
            next: 223,
        }, // 222
        Op::Const {
            dst: 0,
            value: 15,
            next: 224,
        }, // 223
        Op::Read {
            dst: 0,
            address: 0,
            next: 225,
        }, // 224
        Op::Sub {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 226,
        }, // 225
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 227,
        }, // 226
        Op::Const {
            dst: 0,
            value: 1,
            next: 228,
        }, // 227
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 0,
            next: 229,
        }, // 228
        Op::Branch {
            test: 3,
            nonzero: 223,
            zero: 230,
        }, // 229
        Op::Const {
            dst: 0,
            value: 30,
            next: 231,
        }, // 230
        Op::Write {
            address: 0,
            value: 1,
            next: 232,
        }, // 231
        Op::Const {
            dst: 0,
            value: 31,
            next: 233,
        }, // 232
        Op::Write {
            address: 0,
            value: 2,
            next: 234,
        }, // 233
        Op::Const {
            dst: 0,
            value: 15,
            next: 235,
        }, // 234
        Op::Read {
            dst: 1,
            address: 0,
            next: 236,
        }, // 235
        Op::Const {
            dst: 0,
            value: 32,
            next: 237,
        }, // 236
        Op::Write {
            address: 0,
            value: 1,
            next: 238,
        }, // 237
        Op::Const {
            dst: 1,
            value: 1,
            next: 239,
        }, // 238
        Op::Const {
            dst: 0,
            value: 33,
            next: 240,
        }, // 239
        Op::Write {
            address: 0,
            value: 1,
            next: 241,
        }, // 240
        Op::Halt,                                // 241
        Op::Halt,                                // 242
    ]
}
fn expected(mut v: [i64; 6]) -> Option<[i64; 3]> {
    for (i, value) in v.iter().enumerate() {
        if i % 2 == 0 {
            if !(4..=31).contains(value) {
                return None;
            }
        } else if !(-2048..=2048).contains(value) {
            return None;
        }
    }
    if v[0] > v[4] {
        v.swap(0, 4);
        v.swap(1, 5);
    }
    let [x, y, x1, y1, x2, y2] = v;
    let h = x1 - x;
    if h <= 0 || x2 - x1 != h {
        return None;
    }
    let dd = y2 - 2 * y1 + y;
    if dd % (h * h) != 0 {
        return None;
    }
    let c = dd / (h * h);
    if c.abs() > 64 {
        return None;
    }
    let n = y1 - y - c * h * (h - 1) / 2;
    if n % h != 0 {
        return None;
    }
    let d = n / h;
    if d.abs() > 256 {
        return None;
    }
    let s = d - c * x;
    Some([y - s * x - c * x * (x - 1) / 2, s, c])
}
fn trial(v: [i64; 6], initial: u64) -> (Option<[i64; 3]>, u64, usize) {
    let p = fit_code();
    let mut w = World::with_strict_capacity(128, 512, 640);
    w.load(Process::new(1, p.clone(), initial)).unwrap();
    for (i, val) in v.iter().enumerate() {
        w.intervene(Intervention::SetCell {
            key: i as i64 + 1,
            value: *val,
        })
        .unwrap();
    }
    let mut steps = 0;
    let mut peak = w.occupied_units();
    while !w.process(1).unwrap().stopped {
        assert!(w.step());
        steps += 1;
        assert!(steps <= initial);
        assert_eq!(w.total_compute_inventory(), Some(initial - steps));
        assert_eq!(w.available_compute_pool(), 0);
        assert!(!matches!(
            &w.events().last().unwrap().kind,
            EventKind::Trapped(_)
        ));
        peak = peak.max(w.occupied_units());
        assert!(peak <= 640);
    }
    assert_eq!(w.process(1).unwrap().code.nodes, p);
    let output = if w.cell(33) == Some(1) {
        Some([
            w.cell(30).unwrap(),
            w.cell(31).unwrap(),
            w.cell(32).unwrap(),
        ])
    } else {
        assert!(w.cell(30).is_none() && w.cell(31).is_none() && w.cell(32).is_none());
        None
    };
    (output, steps, peak)
}
#[derive(Default, Debug)]
struct Stats {
    cases: u64,
    accept: u64,
    reject: u64,
    min: u64,
    max: u64,
    sum: u64,
    peak: usize,
}
impl Stats {
    fn add(&mut self, v: [i64; 6]) {
        let (got, steps, peak) = trial(v, 8000);
        assert_eq!(got, expected(v), "{v:?}");
        self.cases += 1;
        if got.is_some() {
            self.accept += 1;
        } else {
            self.reject += 1;
        }
        if self.min == 0 || steps < self.min {
            self.min = steps;
        }
        self.max = self.max.max(steps);
        self.sum += steps;
        self.peak = self.peak.max(peak);
    }
}
fn sample(k: i64, m: [i64; 3]) -> i64 {
    m[0] + m[1] * k + m[2] * k * (k - 1) / 2
}
#[test]
fn c38_r25b_native_arithmetic() {
    let (mut stable, mut mixed, mut edge) = (Stats::default(), Stats::default(), Stats::default());
    for width in [7, 28] {
        for a in [-2, 2] {
            let b = 3 - a;
            let models = [[b, a, 0], [b + 5, -a, 2], [b - 3, a + 1, -2]];
            for x in 4..4 + width {
                for h in 1..width {
                    if x + 2 * h >= 4 + width {
                        break;
                    }
                    let k = [x, x + h, x + 2 * h];
                    for m in models {
                        let v = [
                            k[0],
                            sample(k[0], m),
                            k[1],
                            sample(k[1], m),
                            k[2],
                            sample(k[2], m),
                        ];
                        stable.add(v);
                        stable.add([v[4], v[5], v[2], v[3], v[0], v[1]]);
                    }
                    if x == 4 || x + 2 * h == 3 + width {
                        for p in models {
                            for q in models {
                                for r in models {
                                    if p == q && q == r {
                                        continue;
                                    }
                                    mixed.add([
                                        k[0],
                                        sample(k[0], p),
                                        k[1],
                                        sample(k[1], q),
                                        k[2],
                                        sample(k[2], r),
                                    ]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for v in [
        [4, 0, 4, 1, 6, 2],
        [4, 0, 6, 1, 7, 2],
        [4, 0, 6, 0, 8, 1],
        [4, 0, 6, 1, 8, 2],
        [4, -2048, 5, 2048, 6, -2048],
        [4, 0, 5, 256, 6, 512],
        [4, 0, 5, 257, 6, 514],
        [4, 0, 5, -256, 6, -512],
        [4, 0, 5, -257, 6, -514],
        [3, 0, 5, 0, 7, 0],
        [4, 2049, 5, 0, 6, 0],
        [4, 0, 5, 0, 6, 64],
        [4, 0, 5, 0, 6, 65],
        [4, 0, 5, 0, 6, -64],
        [4, 0, 5, 0, 6, -65],
    ] {
        edge.add(v);
    }
    assert_eq!(stable.cases, 2292);
    assert_eq!(stable.accept, stable.cases);
    assert_eq!(mixed.cases, 1488);
    assert_eq!(edge.cases, 15);
    let low = trial([4, 0, 5, 0, 6, 0], 100);
    assert_eq!(low.0, None);
    assert_eq!(low.1, 5);
    println!(
        "R25B nodes={} stable={stable:?} mixed={mixed:?} edge={edge:?} low={low:?}",
        fit_code().len()
    );
}
