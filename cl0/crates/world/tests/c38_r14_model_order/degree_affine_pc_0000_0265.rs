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
        Op::Const { dst: 3, value: 0, next: 246 }, // 51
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
        Op::Const { dst: 0, value: 21, next: 69 }, // 68
        Op::Read { dst: 1, address: 0, next: 70 }, // 69
        Op::Const { dst: 0, value: 51, next: 71 }, // 70
        Op::Read { dst: 2, address: 0, next: 72 }, // 71
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 73 }, // 72
        Op::Branch { test: 3, nonzero: 74, zero: 238 }, // 73
        Op::Branch { test: 1, nonzero: 78, zero: 75 }, // 74
        Op::Const { dst: 0, value: 21, next: 76 }, // 75
        Op::Write { address: 0, value: 2, next: 77 }, // 76
        Op::Const { dst: 3, value: 0, next: 238 }, // 77
        Op::SenseOwnCredits { dst: 1, next: 79 }, // 78
        Op::Const { dst: 2, value: 300+4*price, next: 80 }, // 79
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 81 }, // 80
        Op::Branch { test: 3, nonzero: 238, zero: 82 }, // 81
        Op::Const { dst: 1, value: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 21, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 1, value: 0, next: 86 }, // 85
        Op::Const { dst: 0, value: 16, next: 87 }, // 86
        Op::Write { address: 0, value: 1, next: 88 }, // 87
        Op::Const { dst: 0, value: 10, next: 89 }, // 88
        Op::Const { dst: 1, value: 1, next: 90 }, // 89
        Op::Const { dst: 2, value: 2, next: 91 }, // 90
        Op::Const { dst: 3, value: price, next: 92 }, // 91
        Op::TransferCompute { recipient: 2, amount: 3, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Read { dst: 1, address: 0, next: 95 }, // 94
        Op::Branch { test: 1, nonzero: 94, zero: 96 }, // 95
        Op::Const { dst: 0, value: 11, next: 97 }, // 96
        Op::Read { dst: 1, address: 0, next: 98 }, // 97
        Op::Const { dst: 0, value: 32, next: 99 }, // 98
        Op::Write { address: 0, value: 1, next: 100 }, // 99
        Op::Const { dst: 1, value: 1, next: 101 }, // 100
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
        Op::Const { dst: 0, value: 32, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 116 }, // 115
        Op::Const { dst: 0, value: 33, next: 117 }, // 116
        Op::Write { address: 0, value: 3, next: 118 }, // 117
        Op::Const { dst: 0, value: 35, next: 119 }, // 118
        Op::Write { address: 0, value: 1, next: 120 }, // 119
        Op::Const { dst: 1, value: 2, next: 121 }, // 120
        Op::Const { dst: 0, value: 16, next: 122 }, // 121
        Op::Write { address: 0, value: 1, next: 123 }, // 122
        Op::Const { dst: 0, value: 10, next: 124 }, // 123
        Op::Const { dst: 1, value: 1, next: 125 }, // 124
        Op::Const { dst: 2, value: 2, next: 126 }, // 125
        Op::Const { dst: 3, value: price, next: 127 }, // 126
        Op::TransferCompute { recipient: 2, amount: 3, next: 128 }, // 127
        Op::Write { address: 0, value: 1, next: 129 }, // 128
        Op::Read { dst: 1, address: 0, next: 130 }, // 129
        Op::Branch { test: 1, nonzero: 129, zero: 131 }, // 130
        Op::Const { dst: 0, value: 11, next: 132 }, // 131
        Op::Read { dst: 1, address: 0, next: 133 }, // 132
        Op::Const { dst: 0, value: 35, next: 134 }, // 133
        Op::Read { dst: 2, address: 0, next: 135 }, // 134
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 136 }, // 135
        Op::Const { dst: 0, value: 33, next: 137 }, // 136
        Op::Read { dst: 2, address: 0, next: 138 }, // 137
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 139 }, // 138
        Op::Const { dst: 0, value: 34, next: 140 }, // 139
        Op::Write { address: 0, value: 3, next: 141 }, // 140
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 142 }, // 141
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 144 }, // 143
        Op::Const { dst: 0, value: 35, next: 145 }, // 144
        Op::Write { address: 0, value: 1, next: 146 }, // 145
        Op::Const { dst: 1, value: 3, next: 147 }, // 146
        Op::Const { dst: 0, value: 16, next: 148 }, // 147
        Op::Write { address: 0, value: 1, next: 149 }, // 148
        Op::Const { dst: 0, value: 10, next: 150 }, // 149
        Op::Const { dst: 1, value: 1, next: 151 }, // 150
        Op::Const { dst: 2, value: 2, next: 152 }, // 151
        Op::Const { dst: 3, value: price, next: 153 }, // 152
        Op::TransferCompute { recipient: 2, amount: 3, next: 154 }, // 153
        Op::Write { address: 0, value: 1, next: 155 }, // 154
        Op::Read { dst: 1, address: 0, next: 156 }, // 155
        Op::Branch { test: 1, nonzero: 155, zero: 157 }, // 156
        Op::Const { dst: 0, value: 11, next: 158 }, // 157
        Op::Read { dst: 1, address: 0, next: 159 }, // 158
        Op::Const { dst: 0, value: 35, next: 160 }, // 159
        Op::Read { dst: 2, address: 0, next: 161 }, // 160
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 162 }, // 161
        Op::Branch { test: 3, nonzero: 238, zero: 163 }, // 162
        Op::Const { dst: 0, value: 34, next: 164 }, // 163
        Op::Read { dst: 3, address: 0, next: 165 }, // 164
        Op::Branch { test: 3, nonzero: 238, zero: 166 }, // 165
        Op::Const { dst: 0, value: 32, next: 167 }, // 166
        Op::Read { dst: 1, address: 0, next: 168 }, // 167
        Op::Const { dst: 0, value: 36, next: 169 }, // 168
        Op::Read { dst: 2, address: 0, next: 170 }, // 169
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 171 }, // 170
        Op::Branch { test: 3, nonzero: 184, zero: 172 }, // 171
        Op::Const { dst: 0, value: 33, next: 173 }, // 172
        Op::Read { dst: 1, address: 0, next: 174 }, // 173
        Op::Const { dst: 0, value: 37, next: 175 }, // 174
        Op::Read { dst: 2, address: 0, next: 176 }, // 175
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 177 }, // 176
        Op::Branch { test: 3, nonzero: 184, zero: 178 }, // 177
        Op::Const { dst: 0, value: 34, next: 179 }, // 178
        Op::Read { dst: 1, address: 0, next: 180 }, // 179
        Op::Const { dst: 0, value: 38, next: 181 }, // 180
        Op::Read { dst: 2, address: 0, next: 182 }, // 181
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 238 }, // 183
        Op::Const { dst: 1, value: 1, next: 185 }, // 184
        Op::Const { dst: 0, value: 30, next: 186 }, // 185
        Op::Write { address: 0, value: 1, next: 187 }, // 186
        Op::Const { dst: 0, value: 32, next: 188 }, // 187
        Op::Read { dst: 1, address: 0, next: 189 }, // 188
        Op::Const { dst: 0, value: 36, next: 190 }, // 189
        Op::Read { dst: 2, address: 0, next: 191 }, // 190
        Op::Const { dst: 0, value: 36, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Const { dst: 0, value: 33, next: 194 }, // 193
        Op::Read { dst: 1, address: 0, next: 195 }, // 194
        Op::Const { dst: 0, value: 37, next: 196 }, // 195
        Op::Read { dst: 2, address: 0, next: 197 }, // 196
        Op::Const { dst: 0, value: 37, next: 198 }, // 197
        Op::Write { address: 0, value: 1, next: 199 }, // 198
        Op::Const { dst: 0, value: 34, next: 200 }, // 199
        Op::Read { dst: 1, address: 0, next: 201 }, // 200
        Op::Const { dst: 0, value: 38, next: 202 }, // 201
        Op::Read { dst: 2, address: 0, next: 203 }, // 202
        Op::Const { dst: 0, value: 38, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 0, value: 34, next: 206 }, // 205
        Op::Read { dst: 3, address: 0, next: 207 }, // 206
        Op::Branch { test: 3, nonzero: 222, zero: 208 }, // 207
        Op::Const { dst: 0, value: 32, next: 209 }, // 208
        Op::Read { dst: 1, address: 0, next: 210 }, // 209
        Op::Const { dst: 0, value: 33, next: 211 }, // 210
        Op::Read { dst: 2, address: 0, next: 212 }, // 211
        Op::Const { dst: 0, value: 100, next: 213 }, // 212
        Op::Read { dst: 3, address: 0, next: 214 }, // 213
        Op::Write { address: 0, value: 1, next: 215 }, // 214
        Op::Const { dst: 3, value: 110, next: 216 }, // 215
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 217 }, // 216
        Op::Branch { test: 3, nonzero: 218, zero: 238 }, // 217
        Op::Const { dst: 3, value: 1, next: 219 }, // 218
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 220 }, // 219
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 221 }, // 220
        Op::Const { dst: 3, value: 0, next: 213 }, // 221
        Op::Const { dst: 0, value: 32, next: 223 }, // 222
        Op::Read { dst: 1, address: 0, next: 224 }, // 223
        Op::Const { dst: 0, value: 33, next: 225 }, // 224
        Op::Read { dst: 2, address: 0, next: 226 }, // 225
        Op::Const { dst: 0, value: 100, next: 227 }, // 226
        Op::Read { dst: 3, address: 0, next: 228 }, // 227
        Op::Write { address: 0, value: 1, next: 229 }, // 228
        Op::Const { dst: 3, value: 110, next: 230 }, // 229
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 231 }, // 230
        Op::Branch { test: 3, nonzero: 232, zero: 238 }, // 231
        Op::Const { dst: 3, value: 1, next: 233 }, // 232
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 234 }, // 233
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 235 }, // 234
        Op::Const { dst: 3, value: 34, next: 236 }, // 235
        Op::Read { dst: 3, address: 3, next: 237 }, // 236
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 227 }, // 237
        Op::Const { dst: 0, value: 12, next: 239 }, // 238
        Op::Read { dst: 1, address: 0, next: 240 }, // 239
        Op::Const { dst: 0, value: 51, next: 241 }, // 240
        Op::Read { dst: 2, address: 0, next: 242 }, // 241
        Op::Const { dst: 0, value: 100, next: 243 }, // 242
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 244 }, // 243
        Op::Write { address: 0, value: 1, next: 245 }, // 244
        Op::Const { dst: 3, value: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 51, next: 247 }, // 246
        Op::Read { dst: 1, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 16, next: 249 }, // 248
        Op::Write { address: 0, value: 1, next: 250 }, // 249
        Op::Const { dst: 0, value: 10, next: 251 }, // 250
        Op::Const { dst: 1, value: 2, next: 252 }, // 251
        Op::Write { address: 0, value: 1, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Branch { test: 1, nonzero: 253, zero: 255 }, // 254
        Op::Const { dst: 0, value: 11, next: 256 }, // 255
        Op::Read { dst: 1, address: 0, next: 257 }, // 256
        Op::Branch { test: 1, nonzero: 258, zero: 52 }, // 257
        Op::Const { dst: 0, value: 12, next: 259 }, // 258
        Op::Read { dst: 1, address: 0, next: 260 }, // 259
        Op::Const { dst: 0, value: 13, next: 261 }, // 260
        Op::Write { address: 0, value: 1, next: 262 }, // 261
        Op::Const { dst: 1, value: 1, next: 263 }, // 262
        Op::Const { dst: 0, value: 14, next: 264 }, // 263
        Op::Write { address: 0, value: 1, next: 265 }, // 264
        Op::Const { dst: 3, value: 0, next: 44 }, // 265
]
