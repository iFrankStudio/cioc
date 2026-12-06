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
]
