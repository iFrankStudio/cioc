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
]
