//! C38-R25d native equal-spacing production pilot, based on R24 finite differences. All actor operations are ordinary CIL.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B:u64=300000;
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{
    match mode{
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
    "experience"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 70, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 175, zero: 188 }, // 174
        Op::Const { dst: 0, value: 1, next: 176 }, // 175
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 177 }, // 176
        Op::Branch { test: 3, nonzero: 178, zero: 203 }, // 177
        Op::Const { dst: 0, value: 70, next: 179 }, // 178
        Op::Write { address: 0, value: 1, next: 180 }, // 179
        Op::Const { dst: 1, value: 1, next: 181 }, // 180
        Op::Const { dst: 0, value: 71, next: 182 }, // 181
        Op::Write { address: 0, value: 1, next: 183 }, // 182
        Op::Const { dst: 0, value: 12, next: 184 }, // 183
        Op::Read { dst: 1, address: 0, next: 185 }, // 184
        Op::Const { dst: 0, value: 72, next: 186 }, // 185
        Op::Write { address: 0, value: 1, next: 187 }, // 186
        Op::Const { dst: 3, value: 0, next: 141 }, // 187
        Op::Const { dst: 0, value: 71, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 2, value: 1, next: 191 }, // 190
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 192 }, // 191
        Op::Branch { test: 3, nonzero: 198, zero: 193 }, // 192
        Op::Const { dst: 0, value: 12, next: 194 }, // 193
        Op::Read { dst: 1, address: 0, next: 195 }, // 194
        Op::Const { dst: 0, value: 72, next: 196 }, // 195
        Op::Write { address: 0, value: 1, next: 197 }, // 196
        Op::Const { dst: 3, value: 0, next: 141 }, // 197
        Op::Const { dst: 0, value: 12, next: 199 }, // 198
        Op::Read { dst: 1, address: 0, next: 200 }, // 199
        Op::Const { dst: 0, value: 73, next: 201 }, // 200
        Op::Write { address: 0, value: 1, next: 202 }, // 201
        Op::Const { dst: 3, value: 0, next: 141 }, // 202
        Op::Const { dst: 0, value: 70, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 0, value: 71, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 2, value: 1, next: 208 }, // 207
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 209 }, // 208
        Op::Branch { test: 3, nonzero: 218, zero: 210 }, // 209
        Op::Const { dst: 1, value: 2, next: 211 }, // 210
        Op::Const { dst: 0, value: 71, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 0, value: 12, next: 214 }, // 213
        Op::Read { dst: 1, address: 0, next: 215 }, // 214
        Op::Const { dst: 0, value: 73, next: 216 }, // 215
        Op::Write { address: 0, value: 1, next: 217 }, // 216
        Op::Const { dst: 3, value: 0, next: 141 }, // 217
        Op::Const { dst: 1, value: 0, next: 219 }, // 218
        Op::Const { dst: 0, value: 70, next: 220 }, // 219
        Op::Write { address: 0, value: 1, next: 221 }, // 220
        Op::Const { dst: 0, value: 71, next: 222 }, // 221
        Op::Write { address: 0, value: 1, next: 223 }, // 222
        Op::SenseOwnCredits { dst: 1, next: 224 }, // 223
        Op::Const { dst: 2, value: 1000+2*price, next: 225 }, // 224
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 226 }, // 225
        Op::Branch { test: 3, nonzero: 141, zero: 227 }, // 226
        Op::Const { dst: 1, value: 1, next: 228 }, // 227
        Op::Const { dst: 0, value: 75, next: 229 }, // 228
        Op::Write { address: 0, value: 1, next: 230 }, // 229
        Op::Const { dst: 1, value: 2, next: 231 }, // 230
        Op::Const { dst: 0, value: 76, next: 232 }, // 231
        Op::Write { address: 0, value: 1, next: 233 }, // 232
        Op::Const { dst: 0, value: 12, next: 234 }, // 233
        Op::Read { dst: 1, address: 0, next: 235 }, // 234
        Op::Const { dst: 0, value: 73, next: 236 }, // 235
        Op::Read { dst: 2, address: 0, next: 237 }, // 236
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 238 }, // 237
        Op::Const { dst: 0, value: 72, next: 239 }, // 238
        Op::Read { dst: 1, address: 0, next: 240 }, // 239
        Op::Sub { dst: 2, lhs: 2, rhs: 1, next: 241 }, // 240
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 34, next: 243 }, // 242
        Op::Write { address: 0, value: 3, next: 244 }, // 243
        Op::Const { dst: 0, value: 51, next: 245 }, // 244
        Op::Read { dst: 3, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 2, next: 247 }, // 246
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 248 }, // 247
        Op::Branch { test: 3, nonzero: 249, zero: 256 }, // 248
        Op::Const { dst: 0, value: 34, next: 250 }, // 249
        Op::Read { dst: 0, address: 0, next: 251 }, // 250
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 252 }, // 251
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 253 }, // 252
        Op::Const { dst: 0, value: 1, next: 254 }, // 253
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 255 }, // 254
        Op::Branch { test: 3, nonzero: 249, zero: 256 }, // 255
        Op::Const { dst: 0, value: 32, next: 257 }, // 256
        Op::Write { address: 0, value: 1, next: 258 }, // 257
        Op::Const { dst: 0, value: 33, next: 259 }, // 258
        Op::Write { address: 0, value: 2, next: 260 }, // 259
        Op::Const { dst: 1, value: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 16, next: 262 }, // 261
        Op::Write { address: 0, value: 1, next: 263 }, // 262
        Op::Const { dst: 0, value: 10, next: 264 }, // 263
        Op::Const { dst: 1, value: 1, next: 265 }, // 264
        Op::Const { dst: 2, value: 2, next: 266 }, // 265
        Op::Const { dst: 3, value: price, next: 267 }, // 266
        Op::TransferCompute { recipient: 2, amount: 3, next: 268 }, // 267
        Op::Write { address: 0, value: 1, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Branch { test: 1, nonzero: 269, zero: 271 }, // 270
        Op::Const { dst: 0, value: 11, next: 272 }, // 271
        Op::Read { dst: 1, address: 0, next: 273 }, // 272
        Op::Const { dst: 0, value: 32, next: 274 }, // 273
        Op::Read { dst: 2, address: 0, next: 275 }, // 274
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 276 }, // 275
        Op::Branch { test: 3, nonzero: 277, zero: 68 }, // 276
        Op::Const { dst: 1, value: 1, next: 278 }, // 277
        Op::Const { dst: 0, value: 74, next: 279 }, // 278
        Op::Write { address: 0, value: 1, next: 280 }, // 279
        Op::Const { dst: 3, value: 0, next: 141 }, // 280
    ],
    "experience_arbitrary_span_sham"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 464 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Const { dst: 0, value: 221, next: 468 }, // 463
        Op::Read { dst: 2, address: 0, next: 465 }, // 464
        Op::Const { dst: 0, value: 221, next: 466 }, // 465
        Op::Write { address: 0, value: 2, next: 467 }, // 466
        Op::Const { dst: 0, value: 220, next: 458 }, // 467
        Op::Read { dst: 2, address: 0, next: 469 }, // 468
        Op::LessThan { dst: 2, lhs: 1, rhs: 2, next: 470 }, // 469
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 470
    ],
    "experience_arbitrary_span"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 464 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Const { dst: 0, value: 221, next: 468 }, // 463
        Op::Read { dst: 2, address: 0, next: 465 }, // 464
        Op::Const { dst: 0, value: 221, next: 466 }, // 465
        Op::Write { address: 0, value: 2, next: 467 }, // 466
        Op::Const { dst: 0, value: 220, next: 458 }, // 467
        Op::Read { dst: 2, address: 0, next: 469 }, // 468
        Op::LessThan { dst: 2, lhs: 1, rhs: 2, next: 470 }, // 469
        Op::Branch { test: 2, nonzero: 205, zero: 456 }, // 470
    ],
    "experience_arbitrary_density_sham"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 472 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 464 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::Const { dst: 0, value: 220, next: 457 }, // 456
        Op::Read { dst: 1, address: 0, next: 458 }, // 457
        Op::Const { dst: 0, value: 221, next: 459 }, // 458
        Op::Write { address: 0, value: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 222, next: 461 }, // 460
        Op::Read { dst: 1, address: 0, next: 462 }, // 461
        Op::Const { dst: 0, value: 220, next: 463 }, // 462
        Op::Write { address: 0, value: 1, next: 188 }, // 463
        Op::Const { dst: 0, value: 222, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 0, value: 221, next: 467 }, // 466
        Op::Read { dst: 2, address: 0, next: 468 }, // 467
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 469 }, // 468
        Op::Const { dst: 2, value: 5, next: 470 }, // 469
        Op::LessThan { dst: 3, lhs: 3, rhs: 2, next: 471 }, // 470
        Op::Branch { test: 3, nonzero: 205, zero: 205 }, // 471
        Op::Const { dst: 0, value: 222, next: 473 }, // 472
        Op::Read { dst: 1, address: 0, next: 474 }, // 473
        Op::Const { dst: 2, value: 1, next: 475 }, // 474
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 476 }, // 475
        Op::Write { address: 0, value: 1, next: 168 }, // 476
    ],
    "experience_arbitrary_density"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 472 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 464 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::Const { dst: 0, value: 220, next: 457 }, // 456
        Op::Read { dst: 1, address: 0, next: 458 }, // 457
        Op::Const { dst: 0, value: 221, next: 459 }, // 458
        Op::Write { address: 0, value: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 222, next: 461 }, // 460
        Op::Read { dst: 1, address: 0, next: 462 }, // 461
        Op::Const { dst: 0, value: 220, next: 463 }, // 462
        Op::Write { address: 0, value: 1, next: 188 }, // 463
        Op::Const { dst: 0, value: 222, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 0, value: 221, next: 467 }, // 466
        Op::Read { dst: 2, address: 0, next: 468 }, // 467
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 469 }, // 468
        Op::Const { dst: 2, value: 5, next: 470 }, // 469
        Op::LessThan { dst: 3, lhs: 3, rhs: 2, next: 471 }, // 470
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 471
        Op::Const { dst: 0, value: 222, next: 473 }, // 472
        Op::Read { dst: 1, address: 0, next: 474 }, // 473
        Op::Const { dst: 2, value: 1, next: 475 }, // 474
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 476 }, // 475
        Op::Write { address: 0, value: 1, next: 168 }, // 476
    ],
    "experience_arbitrary_recovery_sham"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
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
        Op::Const { dst: 0, value: 221, next: 464 }, // 463
        Op::Read { dst: 2, address: 0, next: 465 }, // 464
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 466 }, // 465
        Op::Branch { test: 3, nonzero: 467, zero: 467 }, // 466
        Op::Write { address: 0, value: 1, next: 468 }, // 467
        Op::Const { dst: 0, value: 0, next: 205 }, // 468
        Op::Const { dst: 1, value: 0, next: 470 }, // 469
        Op::Write { address: 0, value: 1, next: 456 }, // 470
    ],
    "experience_arbitrary_recovery"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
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
        Op::Const { dst: 0, value: 221, next: 464 }, // 463
        Op::Read { dst: 2, address: 0, next: 465 }, // 464
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 466 }, // 465
        Op::Branch { test: 3, nonzero: 469, zero: 467 }, // 466
        Op::Write { address: 0, value: 1, next: 468 }, // 467
        Op::Const { dst: 0, value: 0, next: 205 }, // 468
        Op::Const { dst: 1, value: 0, next: 470 }, // 469
        Op::Write { address: 0, value: 1, next: 456 }, // 470
    ],
    "experience_arbitrary_compact"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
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
        Op::Branch { test: 3, nonzero: 205, zero: 205 }, // 463
    ],
    "experience_arbitrary_gate"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 443 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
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
    ],
    "experience_arbitrary"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 1, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 1, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 188 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 188 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 188, zero: 205 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 440, zero: 221 }, // 220
        Op::Const { dst: 3, value: 201, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: 4, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 440, zero: 226 }, // 225
        Op::Const { dst: 2, value: 31, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 440, zero: 229 }, // 228
        Op::Const { dst: 0, value: 1, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Read { dst: 1, address: 3, next: 232 }, // 231
        Op::Const { dst: 2, value: -2048, next: 233 }, // 232
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 234 }, // 233
        Op::Branch { test: 0, nonzero: 440, zero: 235 }, // 234
        Op::Const { dst: 2, value: 2048, next: 236 }, // 235
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 237 }, // 236
        Op::Branch { test: 0, nonzero: 440, zero: 238 }, // 237
        Op::Const { dst: 0, value: 1, next: 239 }, // 238
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 240 }, // 239
        Op::Const { dst: 0, value: 207, next: 241 }, // 240
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 242 }, // 241
        Op::Branch { test: 0, nonzero: 222, zero: 243 }, // 242
        Op::Const { dst: 0, value: 201, next: 244 }, // 243
        Op::Read { dst: 1, address: 0, next: 245 }, // 244
        Op::Const { dst: 0, value: 205, next: 246 }, // 245
        Op::Read { dst: 2, address: 0, next: 247 }, // 246
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 248 }, // 247
        Op::Branch { test: 3, nonzero: 249, zero: 261 }, // 248
        Op::Const { dst: 0, value: 201, next: 250 }, // 249
        Op::Write { address: 0, value: 2, next: 251 }, // 250
        Op::Const { dst: 0, value: 205, next: 252 }, // 251
        Op::Write { address: 0, value: 1, next: 253 }, // 252
        Op::Const { dst: 0, value: 202, next: 254 }, // 253
        Op::Read { dst: 1, address: 0, next: 255 }, // 254
        Op::Const { dst: 0, value: 206, next: 256 }, // 255
        Op::Read { dst: 2, address: 0, next: 257 }, // 256
        Op::Const { dst: 0, value: 202, next: 258 }, // 257
        Op::Write { address: 0, value: 2, next: 259 }, // 258
        Op::Const { dst: 0, value: 206, next: 260 }, // 259
        Op::Write { address: 0, value: 1, next: 261 }, // 260
        Op::Const { dst: 0, value: 203, next: 262 }, // 261
        Op::Read { dst: 1, address: 0, next: 263 }, // 262
        Op::Const { dst: 0, value: 201, next: 264 }, // 263
        Op::Read { dst: 2, address: 0, next: 265 }, // 264
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 266 }, // 265
        Op::Const { dst: 0, value: 208, next: 267 }, // 266
        Op::Write { address: 0, value: 3, next: 268 }, // 267
        Op::Const { dst: 0, value: 205, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Const { dst: 0, value: 203, next: 271 }, // 270
        Op::Read { dst: 2, address: 0, next: 272 }, // 271
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 273 }, // 272
        Op::Const { dst: 0, value: 209, next: 274 }, // 273
        Op::Write { address: 0, value: 3, next: 275 }, // 274
        Op::Const { dst: 0, value: 208, next: 276 }, // 275
        Op::Read { dst: 1, address: 0, next: 277 }, // 276
        Op::Const { dst: 0, value: 209, next: 278 }, // 277
        Op::Read { dst: 2, address: 0, next: 279 }, // 278
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 280 }, // 279
        Op::Branch { test: 3, nonzero: 440, zero: 281 }, // 280
        Op::Const { dst: 2, value: 0, next: 282 }, // 281
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 283 }, // 282
        Op::Branch { test: 3, nonzero: 284, zero: 440 }, // 283
        Op::Const { dst: 0, value: 208, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 208, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Const { dst: 3, value: 0, next: 289 }, // 288
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 290 }, // 289
        Op::Const { dst: 0, value: 1, next: 291 }, // 290
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 292 }, // 291
        Op::Branch { test: 2, nonzero: 289, zero: 293 }, // 292
        Op::Const { dst: 0, value: 210, next: 294 }, // 293
        Op::Write { address: 0, value: 3, next: 295 }, // 294
        Op::Const { dst: 0, value: 206, next: 296 }, // 295
        Op::Read { dst: 1, address: 0, next: 297 }, // 296
        Op::Const { dst: 0, value: 204, next: 298 }, // 297
        Op::Read { dst: 2, address: 0, next: 299 }, // 298
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 300 }, // 299
        Op::Const { dst: 0, value: 211, next: 301 }, // 300
        Op::Write { address: 0, value: 3, next: 302 }, // 301
        Op::Const { dst: 0, value: 204, next: 303 }, // 302
        Op::Read { dst: 1, address: 0, next: 304 }, // 303
        Op::Const { dst: 0, value: 202, next: 305 }, // 304
        Op::Read { dst: 2, address: 0, next: 306 }, // 305
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 307 }, // 306
        Op::Const { dst: 0, value: 212, next: 308 }, // 307
        Op::Write { address: 0, value: 3, next: 309 }, // 308
        Op::Const { dst: 0, value: 211, next: 310 }, // 309
        Op::Read { dst: 1, address: 0, next: 311 }, // 310
        Op::Const { dst: 0, value: 212, next: 312 }, // 311
        Op::Read { dst: 2, address: 0, next: 313 }, // 312
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 314 }, // 313
        Op::Const { dst: 0, value: 213, next: 315 }, // 314
        Op::Write { address: 0, value: 3, next: 316 }, // 315
        Op::Const { dst: 1, value: 0, next: 317 }, // 316
        Op::Const { dst: 0, value: 219, next: 318 }, // 317
        Op::Write { address: 0, value: 1, next: 319 }, // 318
        Op::Const { dst: 0, value: 213, next: 320 }, // 319
        Op::Read { dst: 1, address: 0, next: 321 }, // 320
        Op::Const { dst: 0, value: 210, next: 322 }, // 321
        Op::Read { dst: 2, address: 0, next: 323 }, // 322
        Op::Const { dst: 0, value: 0, next: 381 }, // 323
        Op::Const { dst: 0, value: 215, next: 325 }, // 324
        Op::Write { address: 0, value: 3, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 1, address: 0, next: 328 }, // 327
        Op::Const { dst: 2, value: 0, next: 329 }, // 328
        Op::Const { dst: 3, value: 0, next: 330 }, // 329
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 331 }, // 330
        Op::Const { dst: 0, value: 215, next: 332 }, // 331
        Op::Read { dst: 0, address: 0, next: 333 }, // 332
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 334 }, // 333
        Op::Const { dst: 0, value: 1, next: 335 }, // 334
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 336 }, // 335
        Op::Branch { test: 1, nonzero: 330, zero: 337 }, // 336
        Op::Const { dst: 0, value: 216, next: 338 }, // 337
        Op::Write { address: 0, value: 3, next: 339 }, // 338
        Op::Const { dst: 0, value: 212, next: 340 }, // 339
        Op::Read { dst: 1, address: 0, next: 341 }, // 340
        Op::Const { dst: 0, value: 216, next: 342 }, // 341
        Op::Read { dst: 2, address: 0, next: 343 }, // 342
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 344 }, // 343
        Op::Const { dst: 0, value: 217, next: 345 }, // 344
        Op::Write { address: 0, value: 3, next: 346 }, // 345
        Op::Const { dst: 1, value: 1, next: 347 }, // 346
        Op::Const { dst: 0, value: 219, next: 348 }, // 347
        Op::Write { address: 0, value: 1, next: 349 }, // 348
        Op::Const { dst: 0, value: 217, next: 350 }, // 349
        Op::Read { dst: 1, address: 0, next: 351 }, // 350
        Op::Const { dst: 0, value: 208, next: 352 }, // 351
        Op::Read { dst: 2, address: 0, next: 353 }, // 352
        Op::Const { dst: 0, value: 0, next: 381 }, // 353
        Op::Const { dst: 0, value: 218, next: 355 }, // 354
        Op::Write { address: 0, value: 3, next: 356 }, // 355
        Op::Const { dst: 0, value: 202, next: 357 }, // 356
        Op::Read { dst: 1, address: 0, next: 358 }, // 357
        Op::Const { dst: 0, value: 218, next: 359 }, // 358
        Op::Read { dst: 2, address: 0, next: 360 }, // 359
        Op::Const { dst: 0, value: 201, next: 361 }, // 360
        Op::Read { dst: 3, address: 0, next: 362 }, // 361
        Op::Const { dst: 0, value: 215, next: 363 }, // 362
        Op::Read { dst: 0, address: 0, next: 364 }, // 363
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 365 }, // 364
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 366 }, // 365
        Op::Const { dst: 0, value: 1, next: 367 }, // 366
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 368 }, // 367
        Op::Branch { test: 3, nonzero: 362, zero: 369 }, // 368
        Op::Const { dst: 0, value: 32, next: 370 }, // 369
        Op::Write { address: 0, value: 1, next: 371 }, // 370
        Op::Const { dst: 0, value: 33, next: 372 }, // 371
        Op::Write { address: 0, value: 2, next: 373 }, // 372
        Op::Const { dst: 0, value: 215, next: 374 }, // 373
        Op::Read { dst: 1, address: 0, next: 375 }, // 374
        Op::Const { dst: 0, value: 34, next: 376 }, // 375
        Op::Write { address: 0, value: 1, next: 377 }, // 376
        Op::Const { dst: 1, value: 1, next: 378 }, // 377
        Op::Const { dst: 0, value: 79, next: 379 }, // 378
        Op::Write { address: 0, value: 1, next: 380 }, // 379
        Op::Const { dst: 0, value: 0, next: 451 }, // 380
        Op::Const { dst: 3, value: 1, next: 382 }, // 381
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 383 }, // 382
        Op::Branch { test: 0, nonzero: 387, zero: 384 }, // 383
        Op::Const { dst: 3, value: 0, next: 385 }, // 384
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 386 }, // 385
        Op::Const { dst: 0, value: 0, next: 425 }, // 386
        Op::Const { dst: 3, value: 0, next: 388 }, // 387
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 389 }, // 388
        Op::Branch { test: 0, nonzero: 390, zero: 393 }, // 389
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 391 }, // 390
        Op::Const { dst: 3, value: 1, next: 392 }, // 391
        Op::Const { dst: 0, value: 0, next: 394 }, // 392
        Op::Const { dst: 3, value: 0, next: 394 }, // 393
        Op::Const { dst: 0, value: 214, next: 395 }, // 394
        Op::Write { address: 0, value: 3, next: 396 }, // 395
        Op::Const { dst: 3, value: 0, next: 397 }, // 396
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 398 }, // 397
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 399 }, // 398
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 400 }, // 399
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 401 }, // 400
        Op::Branch { test: 0, nonzero: 411, zero: 402 }, // 401
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 403 }, // 402
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 404 }, // 403
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 405 }, // 404
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 406 }, // 405
        Op::Const { dst: 0, value: 8, next: 407 }, // 406
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 408 }, // 407
        Op::Const { dst: 0, value: 257, next: 409 }, // 408
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 410 }, // 409
        Op::Branch { test: 0, nonzero: 397, zero: 440 }, // 410
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 412 }, // 411
        Op::Branch { test: 0, nonzero: 419, zero: 413 }, // 412
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 414 }, // 413
        Op::Const { dst: 0, value: 1, next: 415 }, // 414
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 416 }, // 415
        Op::Const { dst: 0, value: 257, next: 417 }, // 416
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 418 }, // 417
        Op::Branch { test: 0, nonzero: 411, zero: 440 }, // 418
        Op::Branch { test: 1, nonzero: 440, zero: 420 }, // 419
        Op::Const { dst: 0, value: 214, next: 421 }, // 420
        Op::Read { dst: 1, address: 0, next: 422 }, // 421
        Op::Branch { test: 1, nonzero: 423, zero: 425 }, // 422
        Op::Const { dst: 0, value: 0, next: 424 }, // 423
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 425 }, // 424
        Op::Const { dst: 0, value: 219, next: 426 }, // 425
        Op::Read { dst: 1, address: 0, next: 427 }, // 426
        Op::Branch { test: 1, nonzero: 434, zero: 428 }, // 427
        Op::Const { dst: 2, value: -64, next: 429 }, // 428
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 430 }, // 429
        Op::Branch { test: 0, nonzero: 440, zero: 431 }, // 430
        Op::Const { dst: 2, value: 64, next: 432 }, // 431
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 433 }, // 432
        Op::Branch { test: 0, nonzero: 440, zero: 324 }, // 433
        Op::Const { dst: 2, value: -256, next: 435 }, // 434
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 436 }, // 435
        Op::Branch { test: 0, nonzero: 440, zero: 437 }, // 436
        Op::Const { dst: 2, value: 256, next: 438 }, // 437
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 439 }, // 438
        Op::Branch { test: 0, nonzero: 440, zero: 354 }, // 439
        Op::Const { dst: 0, value: 0, next: 441 }, // 440
        Op::Const { dst: 1, value: 1, next: 442 }, // 441
        Op::Const { dst: 0, value: 78, next: 443 }, // 442
        Op::Write { address: 0, value: 1, next: 444 }, // 443
        Op::Const { dst: 1, value: 0, next: 445 }, // 444
        Op::Const { dst: 0, value: 201, next: 446 }, // 445
        Op::Write { address: 0, value: 1, next: 447 }, // 446
        Op::Const { dst: 1, value: 0, next: 448 }, // 447
        Op::Const { dst: 0, value: 203, next: 449 }, // 448
        Op::Write { address: 0, value: 1, next: 450 }, // 449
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
    ],
    "experience_arbitrary_off"=>vec![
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
        Op::Const { dst: 3, value: 0, next: 149 }, // 51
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
        Op::Write { address: 0, value: 1, next: 169 }, // 67
        Op::Const { dst: 3, value: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 32, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 36, next: 72 }, // 71
        Op::Read { dst: 2, address: 0, next: 73 }, // 72
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 74 }, // 73
        Op::Branch { test: 3, nonzero: 87, zero: 75 }, // 74
        Op::Const { dst: 0, value: 33, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 37, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 87, zero: 81 }, // 80
        Op::Const { dst: 0, value: 34, next: 82 }, // 81
        Op::Read { dst: 1, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 38, next: 84 }, // 83
        Op::Read { dst: 2, address: 0, next: 85 }, // 84
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 86 }, // 85
        Op::Branch { test: 3, nonzero: 87, zero: 141 }, // 86
        Op::Const { dst: 1, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 30, next: 89 }, // 88
        Op::Write { address: 0, value: 1, next: 90 }, // 89
        Op::Const { dst: 0, value: 32, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 36, next: 93 }, // 92
        Op::Read { dst: 2, address: 0, next: 94 }, // 93
        Op::Const { dst: 0, value: 36, next: 95 }, // 94
        Op::Write { address: 0, value: 2, next: 96 }, // 95
        Op::Const { dst: 0, value: 33, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 37, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 37, next: 101 }, // 100
        Op::Write { address: 0, value: 2, next: 102 }, // 101
        Op::Const { dst: 0, value: 34, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 38, next: 105 }, // 104
        Op::Read { dst: 2, address: 0, next: 106 }, // 105
        Op::Const { dst: 0, value: 38, next: 107 }, // 106
        Op::Write { address: 0, value: 2, next: 108 }, // 107
        Op::Const { dst: 0, value: 34, next: 109 }, // 108
        Op::Read { dst: 3, address: 0, next: 110 }, // 109
        Op::Branch { test: 3, nonzero: 125, zero: 111 }, // 110
        Op::Const { dst: 0, value: 32, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Read { dst: 3, address: 0, next: 117 }, // 116
        Op::Write { address: 0, value: 1, next: 118 }, // 117
        Op::Const { dst: 3, value: 103+width, next: 119 }, // 118
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Branch { test: 3, nonzero: 121, zero: 141 }, // 120
        Op::Const { dst: 3, value: 1, next: 122 }, // 121
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 123 }, // 122
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 116 }, // 124
        Op::Const { dst: 0, value: 32, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 33, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Const { dst: 0, value: 100, next: 130 }, // 129
        Op::Read { dst: 3, address: 0, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 103+width, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 141 }, // 134
        Op::Const { dst: 3, value: 1, next: 136 }, // 135
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 137 }, // 136
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Const { dst: 3, value: 34, next: 139 }, // 138
        Op::Read { dst: 3, address: 3, next: 140 }, // 139
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 130 }, // 140
        Op::Const { dst: 0, value: 12, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 51, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 16, next: 152 }, // 151
        Op::Write { address: 0, value: 1, next: 153 }, // 152
        Op::Const { dst: 0, value: 10, next: 154 }, // 153
        Op::Const { dst: 1, value: 2, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Branch { test: 1, nonzero: 156, zero: 158 }, // 157
        Op::Const { dst: 0, value: 11, next: 159 }, // 158
        Op::Read { dst: 1, address: 0, next: 160 }, // 159
        Op::Branch { test: 1, nonzero: 161, zero: 52 }, // 160
        Op::Const { dst: 0, value: 12, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 13, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 14, next: 167 }, // 166
        Op::Write { address: 0, value: 1, next: 168 }, // 167
        Op::Const { dst: 3, value: 0, next: 44 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 203, next: 172 }, // 171
        Op::Read { dst: 2, address: 0, next: 173 }, // 172
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 174 }, // 173
        Op::Branch { test: 3, nonzero: 180, zero: 175 }, // 174
        Op::Const { dst: 0, value: 12, next: 176 }, // 175
        Op::Read { dst: 1, address: 0, next: 177 }, // 176
        Op::Const { dst: 0, value: 204, next: 178 }, // 177
        Op::Write { address: 0, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 0, next: 141 }, // 179
        Op::Branch { test: 2, nonzero: 181, zero: 188 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 188 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 188, zero: 205 }, // 187
        Op::Const { dst: 0, value: 203, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 0, value: 204, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 202, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 0, value: 51, next: 197 }, // 196
        Op::Read { dst: 1, address: 0, next: 198 }, // 197
        Op::Const { dst: 0, value: 203, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 12, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 204, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 0, value: 0, next: 141 }, // 204
        Op::Const { dst: 0, value: 51, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 205, next: 208 }, // 207
        Op::Write { address: 0, value: 1, next: 209 }, // 208
        Op::Const { dst: 0, value: 12, next: 210 }, // 209
        Op::Read { dst: 1, address: 0, next: 211 }, // 210
        Op::Const { dst: 0, value: 206, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Const { dst: 1, value: 1, next: 214 }, // 213
        Op::Const { dst: 0, value: 77, next: 215 }, // 214
        Op::Write { address: 0, value: 1, next: 216 }, // 215
        Op::Const { dst: 0, value: 0, next: 217 }, // 216
        Op::SenseOwnCredits { dst: 1, next: 218 }, // 217
        Op::Const { dst: 2, value: 6000, next: 219 }, // 218
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Branch { test: 3, nonzero: 440, zero: 221 }, // 220
        Op::Const { dst: 3, value: 201, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: 4, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 440, zero: 226 }, // 225
        Op::Const { dst: 2, value: 31, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 440, zero: 229 }, // 228
        Op::Const { dst: 0, value: 1, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Read { dst: 1, address: 3, next: 232 }, // 231
        Op::Const { dst: 2, value: -2048, next: 233 }, // 232
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 234 }, // 233
        Op::Branch { test: 0, nonzero: 440, zero: 235 }, // 234
        Op::Const { dst: 2, value: 2048, next: 236 }, // 235
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 237 }, // 236
        Op::Branch { test: 0, nonzero: 440, zero: 238 }, // 237
        Op::Const { dst: 0, value: 1, next: 239 }, // 238
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 240 }, // 239
        Op::Const { dst: 0, value: 207, next: 241 }, // 240
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 242 }, // 241
        Op::Branch { test: 0, nonzero: 222, zero: 243 }, // 242
        Op::Const { dst: 0, value: 201, next: 244 }, // 243
        Op::Read { dst: 1, address: 0, next: 245 }, // 244
        Op::Const { dst: 0, value: 205, next: 246 }, // 245
        Op::Read { dst: 2, address: 0, next: 247 }, // 246
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 248 }, // 247
        Op::Branch { test: 3, nonzero: 249, zero: 261 }, // 248
        Op::Const { dst: 0, value: 201, next: 250 }, // 249
        Op::Write { address: 0, value: 2, next: 251 }, // 250
        Op::Const { dst: 0, value: 205, next: 252 }, // 251
        Op::Write { address: 0, value: 1, next: 253 }, // 252
        Op::Const { dst: 0, value: 202, next: 254 }, // 253
        Op::Read { dst: 1, address: 0, next: 255 }, // 254
        Op::Const { dst: 0, value: 206, next: 256 }, // 255
        Op::Read { dst: 2, address: 0, next: 257 }, // 256
        Op::Const { dst: 0, value: 202, next: 258 }, // 257
        Op::Write { address: 0, value: 2, next: 259 }, // 258
        Op::Const { dst: 0, value: 206, next: 260 }, // 259
        Op::Write { address: 0, value: 1, next: 261 }, // 260
        Op::Const { dst: 0, value: 203, next: 262 }, // 261
        Op::Read { dst: 1, address: 0, next: 263 }, // 262
        Op::Const { dst: 0, value: 201, next: 264 }, // 263
        Op::Read { dst: 2, address: 0, next: 265 }, // 264
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 266 }, // 265
        Op::Const { dst: 0, value: 208, next: 267 }, // 266
        Op::Write { address: 0, value: 3, next: 268 }, // 267
        Op::Const { dst: 0, value: 205, next: 269 }, // 268
        Op::Read { dst: 1, address: 0, next: 270 }, // 269
        Op::Const { dst: 0, value: 203, next: 271 }, // 270
        Op::Read { dst: 2, address: 0, next: 272 }, // 271
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 273 }, // 272
        Op::Const { dst: 0, value: 209, next: 274 }, // 273
        Op::Write { address: 0, value: 3, next: 275 }, // 274
        Op::Const { dst: 0, value: 208, next: 276 }, // 275
        Op::Read { dst: 1, address: 0, next: 277 }, // 276
        Op::Const { dst: 0, value: 209, next: 278 }, // 277
        Op::Read { dst: 2, address: 0, next: 279 }, // 278
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 280 }, // 279
        Op::Branch { test: 3, nonzero: 440, zero: 281 }, // 280
        Op::Const { dst: 2, value: 0, next: 282 }, // 281
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 283 }, // 282
        Op::Branch { test: 3, nonzero: 284, zero: 440 }, // 283
        Op::Const { dst: 0, value: 208, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 208, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Const { dst: 3, value: 0, next: 289 }, // 288
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 290 }, // 289
        Op::Const { dst: 0, value: 1, next: 291 }, // 290
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 292 }, // 291
        Op::Branch { test: 2, nonzero: 289, zero: 293 }, // 292
        Op::Const { dst: 0, value: 210, next: 294 }, // 293
        Op::Write { address: 0, value: 3, next: 295 }, // 294
        Op::Const { dst: 0, value: 206, next: 296 }, // 295
        Op::Read { dst: 1, address: 0, next: 297 }, // 296
        Op::Const { dst: 0, value: 204, next: 298 }, // 297
        Op::Read { dst: 2, address: 0, next: 299 }, // 298
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 300 }, // 299
        Op::Const { dst: 0, value: 211, next: 301 }, // 300
        Op::Write { address: 0, value: 3, next: 302 }, // 301
        Op::Const { dst: 0, value: 204, next: 303 }, // 302
        Op::Read { dst: 1, address: 0, next: 304 }, // 303
        Op::Const { dst: 0, value: 202, next: 305 }, // 304
        Op::Read { dst: 2, address: 0, next: 306 }, // 305
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 307 }, // 306
        Op::Const { dst: 0, value: 212, next: 308 }, // 307
        Op::Write { address: 0, value: 3, next: 309 }, // 308
        Op::Const { dst: 0, value: 211, next: 310 }, // 309
        Op::Read { dst: 1, address: 0, next: 311 }, // 310
        Op::Const { dst: 0, value: 212, next: 312 }, // 311
        Op::Read { dst: 2, address: 0, next: 313 }, // 312
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 314 }, // 313
        Op::Const { dst: 0, value: 213, next: 315 }, // 314
        Op::Write { address: 0, value: 3, next: 316 }, // 315
        Op::Const { dst: 1, value: 0, next: 317 }, // 316
        Op::Const { dst: 0, value: 219, next: 318 }, // 317
        Op::Write { address: 0, value: 1, next: 319 }, // 318
        Op::Const { dst: 0, value: 213, next: 320 }, // 319
        Op::Read { dst: 1, address: 0, next: 321 }, // 320
        Op::Const { dst: 0, value: 210, next: 322 }, // 321
        Op::Read { dst: 2, address: 0, next: 323 }, // 322
        Op::Const { dst: 0, value: 0, next: 381 }, // 323
        Op::Const { dst: 0, value: 215, next: 325 }, // 324
        Op::Write { address: 0, value: 3, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 1, address: 0, next: 328 }, // 327
        Op::Const { dst: 2, value: 0, next: 329 }, // 328
        Op::Const { dst: 3, value: 0, next: 330 }, // 329
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 331 }, // 330
        Op::Const { dst: 0, value: 215, next: 332 }, // 331
        Op::Read { dst: 0, address: 0, next: 333 }, // 332
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 334 }, // 333
        Op::Const { dst: 0, value: 1, next: 335 }, // 334
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 336 }, // 335
        Op::Branch { test: 1, nonzero: 330, zero: 337 }, // 336
        Op::Const { dst: 0, value: 216, next: 338 }, // 337
        Op::Write { address: 0, value: 3, next: 339 }, // 338
        Op::Const { dst: 0, value: 212, next: 340 }, // 339
        Op::Read { dst: 1, address: 0, next: 341 }, // 340
        Op::Const { dst: 0, value: 216, next: 342 }, // 341
        Op::Read { dst: 2, address: 0, next: 343 }, // 342
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 344 }, // 343
        Op::Const { dst: 0, value: 217, next: 345 }, // 344
        Op::Write { address: 0, value: 3, next: 346 }, // 345
        Op::Const { dst: 1, value: 1, next: 347 }, // 346
        Op::Const { dst: 0, value: 219, next: 348 }, // 347
        Op::Write { address: 0, value: 1, next: 349 }, // 348
        Op::Const { dst: 0, value: 217, next: 350 }, // 349
        Op::Read { dst: 1, address: 0, next: 351 }, // 350
        Op::Const { dst: 0, value: 208, next: 352 }, // 351
        Op::Read { dst: 2, address: 0, next: 353 }, // 352
        Op::Const { dst: 0, value: 0, next: 381 }, // 353
        Op::Const { dst: 0, value: 218, next: 355 }, // 354
        Op::Write { address: 0, value: 3, next: 356 }, // 355
        Op::Const { dst: 0, value: 202, next: 357 }, // 356
        Op::Read { dst: 1, address: 0, next: 358 }, // 357
        Op::Const { dst: 0, value: 218, next: 359 }, // 358
        Op::Read { dst: 2, address: 0, next: 360 }, // 359
        Op::Const { dst: 0, value: 201, next: 361 }, // 360
        Op::Read { dst: 3, address: 0, next: 362 }, // 361
        Op::Const { dst: 0, value: 215, next: 363 }, // 362
        Op::Read { dst: 0, address: 0, next: 364 }, // 363
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 365 }, // 364
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 366 }, // 365
        Op::Const { dst: 0, value: 1, next: 367 }, // 366
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 368 }, // 367
        Op::Branch { test: 3, nonzero: 362, zero: 369 }, // 368
        Op::Const { dst: 0, value: 32, next: 370 }, // 369
        Op::Write { address: 0, value: 1, next: 371 }, // 370
        Op::Const { dst: 0, value: 33, next: 372 }, // 371
        Op::Write { address: 0, value: 2, next: 373 }, // 372
        Op::Const { dst: 0, value: 215, next: 374 }, // 373
        Op::Read { dst: 1, address: 0, next: 375 }, // 374
        Op::Const { dst: 0, value: 34, next: 376 }, // 375
        Op::Write { address: 0, value: 1, next: 377 }, // 376
        Op::Const { dst: 1, value: 1, next: 378 }, // 377
        Op::Const { dst: 0, value: 79, next: 379 }, // 378
        Op::Write { address: 0, value: 1, next: 380 }, // 379
        Op::Const { dst: 0, value: 0, next: 451 }, // 380
        Op::Const { dst: 3, value: 1, next: 382 }, // 381
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 383 }, // 382
        Op::Branch { test: 0, nonzero: 387, zero: 384 }, // 383
        Op::Const { dst: 3, value: 0, next: 385 }, // 384
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 386 }, // 385
        Op::Const { dst: 0, value: 0, next: 425 }, // 386
        Op::Const { dst: 3, value: 0, next: 388 }, // 387
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 389 }, // 388
        Op::Branch { test: 0, nonzero: 390, zero: 393 }, // 389
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 391 }, // 390
        Op::Const { dst: 3, value: 1, next: 392 }, // 391
        Op::Const { dst: 0, value: 0, next: 394 }, // 392
        Op::Const { dst: 3, value: 0, next: 394 }, // 393
        Op::Const { dst: 0, value: 214, next: 395 }, // 394
        Op::Write { address: 0, value: 3, next: 396 }, // 395
        Op::Const { dst: 3, value: 0, next: 397 }, // 396
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 398 }, // 397
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 399 }, // 398
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 400 }, // 399
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 401 }, // 400
        Op::Branch { test: 0, nonzero: 411, zero: 402 }, // 401
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 403 }, // 402
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 404 }, // 403
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 405 }, // 404
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 406 }, // 405
        Op::Const { dst: 0, value: 8, next: 407 }, // 406
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 408 }, // 407
        Op::Const { dst: 0, value: 257, next: 409 }, // 408
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 410 }, // 409
        Op::Branch { test: 0, nonzero: 397, zero: 440 }, // 410
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 412 }, // 411
        Op::Branch { test: 0, nonzero: 419, zero: 413 }, // 412
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 414 }, // 413
        Op::Const { dst: 0, value: 1, next: 415 }, // 414
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 416 }, // 415
        Op::Const { dst: 0, value: 257, next: 417 }, // 416
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 418 }, // 417
        Op::Branch { test: 0, nonzero: 411, zero: 440 }, // 418
        Op::Branch { test: 1, nonzero: 440, zero: 420 }, // 419
        Op::Const { dst: 0, value: 214, next: 421 }, // 420
        Op::Read { dst: 1, address: 0, next: 422 }, // 421
        Op::Branch { test: 1, nonzero: 423, zero: 425 }, // 422
        Op::Const { dst: 0, value: 0, next: 424 }, // 423
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 425 }, // 424
        Op::Const { dst: 0, value: 219, next: 426 }, // 425
        Op::Read { dst: 1, address: 0, next: 427 }, // 426
        Op::Branch { test: 1, nonzero: 434, zero: 428 }, // 427
        Op::Const { dst: 2, value: -64, next: 429 }, // 428
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 430 }, // 429
        Op::Branch { test: 0, nonzero: 440, zero: 431 }, // 430
        Op::Const { dst: 2, value: 64, next: 432 }, // 431
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 433 }, // 432
        Op::Branch { test: 0, nonzero: 440, zero: 324 }, // 433
        Op::Const { dst: 2, value: -256, next: 435 }, // 434
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 436 }, // 435
        Op::Branch { test: 0, nonzero: 440, zero: 437 }, // 436
        Op::Const { dst: 2, value: 256, next: 438 }, // 437
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 439 }, // 438
        Op::Branch { test: 0, nonzero: 440, zero: 354 }, // 439
        Op::Const { dst: 0, value: 0, next: 441 }, // 440
        Op::Const { dst: 1, value: 1, next: 442 }, // 441
        Op::Const { dst: 0, value: 78, next: 443 }, // 442
        Op::Write { address: 0, value: 1, next: 444 }, // 443
        Op::Const { dst: 1, value: 0, next: 445 }, // 444
        Op::Const { dst: 0, value: 201, next: 446 }, // 445
        Op::Write { address: 0, value: 1, next: 447 }, // 446
        Op::Const { dst: 1, value: 0, next: 448 }, // 447
        Op::Const { dst: 0, value: 203, next: 449 }, // 448
        Op::Write { address: 0, value: 1, next: 450 }, // 449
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
        Op::Const { dst: 0, value: 16, next: 60 }, // 12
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
        // Exactly 32 total recurrence/padding iterations, seven paid ops per iteration.
        Op::Read { dst: 2, address: 0, next: 61 }, // 60
        Op::Const { dst: 3, value: 32, next: 62 },
        Op::Sub { dst: 2, lhs: 3, rhs: 2, next: 63 },
        Op::Branch { test: 2, nonzero: 64, zero: 71 },
        Op::Const { dst: 0, value: 1, next: 65 },
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 66 },
        Op::Const { dst: 3, value: 0, next: 67 },
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 68 },
        Op::Const { dst: 3, value: 0, next: 69 },
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 70 },
        Op::Branch { test: 2, nonzero: 64, zero: 71 },
        Op::Const { dst: 0, value: 16, next: 13 }, // 71
    ]
}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64,i64){
    let phase=match reg{"slow"|"alias"=>(i/42)%3,"fast"=>(i/8)%3,"irregular"=>[5,17,23,47,56,73].iter().filter(|&&k|i>=k).count()%3,_=>0};
    match reg{
        "affine"=>(-1,0,a,0),"quadratic"=>(-1,0,a,2),
        "slow"|"fast"|"irregular"|"alias"=>(-1,[0,5,-3][phase],[a,-a,a+1][phase],[0,2,-2][phase]),
        "local"=>(if i>=42{7}else{-1},0,a,0),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2+(if x==e{7}else{0})+(if reg=="alias"&&i>=42&&x>=9{11}else{0})}

#[derive(Debug)]
struct Row{steps:u64,probes:u64,sales:u64,rejected:u64,correct:usize,peak:usize,producer:u64,buyer:u64,trap:bool,data_peak:usize,diagnostics:u64,rebuilds:u64,bad:u64,distinct:usize,query_service:u64,verify_service:u64,own_steps:u64,skips:u64,permits:u64,blocks:u64,reused:u64,failed:u64,domain_bad:u64,arithmetic:u64,arithmetic_reject:u64,recovery_opportunities:u64,recovery_blocks:u64,density_opportunities:u64,density_blocks:u64,span_opportunities:u64,span_blocks:u64,span_disagree:u64}
fn trial(mode:&str,a:i64,b:i64,reg:&str,price:i64,reward:i64,initial:u64,width:i64,horizon:usize,schedule:&str)->Row{
    let mut w=World::with_strict_capacity(128,512,640);
    let p0=producer(mode,price,width);
    w.load(Process::new(1,p0.clone(),initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..horizon).map(|i|{let i=i as i64;let n=(width-1)/2+1;match schedule{
        "spread"=>4+i%width,"grouped"=>4+i/(horizon as i64/width),"burst"=>4+((i/4*5+i%2)%width),"stride2"=>4+2*(i%n),"stride3"=>4+3*(i%((width-1)/3+1)),
        "reverse"=>3+width-i%width,"reverse2"=>4+2*(n-1-i%n),
        "alternating"=>4+if (i/width)%2==0{i%width}else{width-1-i%width},
        "sparse_burst"=>4+2*((i/3)%n),
        "shift_asc_sparse"=>if i<42{4+i%width}else{4+2*((i-42)%n)},
        "shift_sparse_repeat"=>if i<42{4+2*(i%n)}else{4+2*(((i-42)/3)%n)},
        "shift_reverse_repeat"=>if i<28{3+width-i%width}else if i<56{4+((i-28)/4)%width}else{4+2*((i-56)%n)},_=>unreachable!()
    }}).collect();
    assert!(xs.iter().all(|x|*x>=4&&*x<=31));
    let mut distinct=0;let mut seen=std::collections::BTreeSet::new();for (i,x) in xs.iter().enumerate(){if i>0&&state(reg,i,a)!=state(reg,i-1,a){distinct+=seen.len();seen.clear();}seen.insert(*x);}distinct+=seen.len();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,51,xs[0]);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    let(mut diagnostics,mut rebuilds,mut bad)=(0_u64,0_u64,0_u64);let mut trap=false;
    let(mut service,mut query_service,mut verify_service,mut own_steps)=(0_u64,0_u64,0_u64,0_u64);
    let mut request=0_i64;let(mut skips,mut permits,mut blocks)=(0_u64,0_u64,0_u64);
    let(mut reused,mut failed,mut domain_bad)=(0_u64,0_u64,0_u64);
    let(mut arithmetic,mut arithmetic_reject)=(0_u64,0_u64);
    let(mut recovery_opportunities,mut recovery_blocks)=(0_u64,0_u64);
    let(mut density_opportunities,mut density_blocks)=(0_u64,0_u64);let(mut older,mut newer)=(-1_i64,-1_i64);
    let(mut span_opportunities,mut span_blocks,mut span_disagree)=(0_u64,0_u64,0_u64);let(mut prior_balance,mut latest_balance)=(0_i64,0_i64);
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();let(pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<600000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));assert_eq!(w.available_compute_pool(),0);
        peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=640);
        let ev=w.events().last().unwrap();
        if ev.process==1{own_steps+=1;if mode.starts_with("experience_arbitrary_span"){if pc0==458{prior_balance=latest_balance;latest_balance=w.cell(220).unwrap();assert_eq!(w.cell(221),Some(prior_balance));}if pc0==470{span_opportunities+=1;assert_eq!(p.registers[2]!=0,p.registers[1]<prior_balance);assert_eq!(p.registers[3]!=0,p.registers[1]<latest_balance);if p.registers[2]!=p.registers[3]{span_disagree+=1;}if p.pc==456{span_blocks+=1;}}}if mode.starts_with("experience_arbitrary_density"){if pc0==203{older=newer;newer=correct as i64;}if pc0==471{density_opportunities+=1;assert_eq!(w.cell(222),Some(correct as i64));assert_eq!(w.cell(221),Some(older));assert_eq!(w.cell(220),Some(newer));assert_eq!(p.registers[3]!=0,correct as i64-older<=4);if p.pc==456{density_blocks+=1;}}}if mode.starts_with("experience_arbitrary_recovery")&&pc0==466{recovery_opportunities+=1;if p.pc==469{recovery_blocks+=1;}}}
        if ev.process==2{
            if bc0==3{service=0;request=w.cell(10).unwrap();}
            if bc0>=3{service+=1;}
            if bc0==41{
                if request==1{if query_service!=0&&reg!="local"&&reg!="alias"{assert_eq!(service,query_service);}query_service=service;}
                else if w.cell(11)==Some(1){if verify_service!=0&&reg!="local"&&reg!="alias"{assert_eq!(service,verify_service);}verify_service=service;}
            }
        }
        if ev.process==1&&mode.starts_with("experience"){
            if matches!(&ev.kind,EventKind::CellWritten{key:77,value:1}){arithmetic+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:78,value:1}){arithmetic_reject+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:75,value:1}){permits+=1;diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:74,value:1}){failed+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:76,value:2}){reused+=2;}
        }
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){if (mode=="experience_arbitrary"&&pc0==469|| (mode=="experience_arbitrary_compact"||mode=="experience_arbitrary_gate"||mode.starts_with("experience_arbitrary_recovery")||mode.starts_with("experience_arbitrary_density")||mode.starts_with("experience_arbitrary_span"))&&pc0==441){assert_eq!(w.cell(16),Some(0),"holdout must query f(0)");}probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);}
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);}
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if (mode=="cheap_cool"||mode.starts_with("experience"))&&ev.process==1{
            if mode=="cheap_cool"&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{bad+=1;}let(b0,d0,c0)=(w.cell(32).unwrap(),w.cell(33).unwrap(),w.cell(34).unwrap_or(0));if (4..=3+width).any(|x|b0+d0*x+c0*x*(x-1)/2!=target(x,a,b,reg,correct)){domain_bad+=1;}}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){correct+=1;if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,i64::from(reg=="alias"&&correct>=42));}}
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);assert_eq!(w.process(1).unwrap().code.nodes,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,trap,data_peak,diagnostics,rebuilds,bad,distinct,query_service,verify_service,own_steps,skips,permits,blocks,reused,failed,domain_bad,arithmetic,arithmetic_reject,recovery_opportunities,recovery_blocks,density_opportunities,density_blocks,span_opportunities,span_blocks,span_disagree}
}




#[test]
fn c38_r25k_native_event_span(){
    for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast","irregular","local","alias"]{
            for width in [7,28]{for price in [6,100]{
                for schedule in ["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst","shift_asc_sparse","shift_sparse_repeat","shift_reverse_repeat"]{let horizon=84;let reward=480;let initial=100000;
                    for mode in ["experience","experience_arbitrary_gate","experience_arbitrary_span_sham","experience_arbitrary_span"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon,schedule);
                        assert_eq!(r.correct,horizon);
                        if reg!="local"&&reg!="alias"{assert_eq!(r.query_service,258);assert_eq!(r.verify_service,266);}
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if mode.starts_with("experience"){assert!(r.rebuilds+r.failed<=r.diagnostics);assert_eq!(r.probes,2+r.rejected+r.diagnostics*(if mode=="experience_refresh"{3}else{1}));}
                        if mode=="experience_refresh"{assert_eq!(r.reused,0);}
                        if mode!="experience_refresh"&&mode.starts_with("experience"){assert_eq!(r.reused,2*r.diagnostics);}
                        if mode.starts_with("experience_arbitrary"){assert_eq!(r.arithmetic,r.arithmetic_reject+r.diagnostics);}
                        if mode.starts_with("experience_arbitrary_recovery"){assert_eq!(r.recovery_opportunities,r.arithmetic+r.recovery_blocks);}
                        if mode.starts_with("experience_arbitrary_density"){assert_eq!(r.density_opportunities,r.arithmetic+r.density_blocks);}
                        if mode.starts_with("experience_arbitrary_span"){assert_eq!(r.span_opportunities,r.arithmetic+r.span_blocks);}
                        if reg=="affine"&&mode.starts_with("experience"){assert_eq!(r.probes,2);assert_eq!(r.diagnostics,0);}
                        println!("a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}
        }
    }
}
