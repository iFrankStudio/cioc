[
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
]
