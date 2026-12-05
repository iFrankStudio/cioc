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
        Op::Const { dst: 3, value: 0, next: 405 }, // 51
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
        Op::Const { dst: 3, value: 0, next: 397 }, // 75
        Op::Const { dst: 0, value: 21, next: 77 }, // 76
        Op::Read { dst: 1, address: 0, next: 78 }, // 77
        Op::Const { dst: 0, value: 51, next: 79 }, // 78
        Op::Read { dst: 2, address: 0, next: 80 }, // 79
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 81 }, // 80
        Op::Branch { test: 3, nonzero: 82, zero: 397 }, // 81
        Op::Branch { test: 1, nonzero: 86, zero: 83 }, // 82
        Op::Const { dst: 0, value: 21, next: 84 }, // 83
        Op::Write { address: 0, value: 2, next: 85 }, // 84
        Op::Const { dst: 3, value: 0, next: 397 }, // 85
        Op::SenseOwnCredits { dst: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 350+10*price, next: 88 }, // 87
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 89 }, // 88
        Op::Branch { test: 3, nonzero: 397, zero: 90 }, // 89
        Op::Const { dst: 1, value: 0, next: 91 }, // 90
        Op::Const { dst: 0, value: 21, next: 92 }, // 91
        Op::Write { address: 0, value: 1, next: 93 }, // 92
        Op::Const { dst: 0, value: 39, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 1, value: 0, next: 96 }, // 95
        Op::Const { dst: 0, value: 16, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 10, next: 99 }, // 98
        Op::Const { dst: 1, value: 1, next: 100 }, // 99
        Op::Const { dst: 2, value: 2, next: 101 }, // 100
        Op::Const { dst: 3, value: price, next: 102 }, // 101
        Op::TransferCompute { recipient: 2, amount: 3, next: 103 }, // 102
        Op::Write { address: 0, value: 1, next: 104 }, // 103
        Op::Read { dst: 1, address: 0, next: 105 }, // 104
        Op::Branch { test: 1, nonzero: 104, zero: 106 }, // 105
        Op::Const { dst: 0, value: 11, next: 107 }, // 106
        Op::Read { dst: 1, address: 0, next: 108 }, // 107
        Op::Const { dst: 0, value: 32, next: 109 }, // 108
        Op::Write { address: 0, value: 1, next: 110 }, // 109
        Op::Const { dst: 1, value: 1, next: 111 }, // 110
        Op::Const { dst: 0, value: 16, next: 112 }, // 111
        Op::Write { address: 0, value: 1, next: 113 }, // 112
        Op::Const { dst: 0, value: 10, next: 114 }, // 113
        Op::Const { dst: 1, value: 1, next: 115 }, // 114
        Op::Const { dst: 2, value: 2, next: 116 }, // 115
        Op::Const { dst: 3, value: price, next: 117 }, // 116
        Op::TransferCompute { recipient: 2, amount: 3, next: 118 }, // 117
        Op::Write { address: 0, value: 1, next: 119 }, // 118
        Op::Read { dst: 1, address: 0, next: 120 }, // 119
        Op::Branch { test: 1, nonzero: 119, zero: 121 }, // 120
        Op::Const { dst: 0, value: 11, next: 122 }, // 121
        Op::Read { dst: 1, address: 0, next: 123 }, // 122
        Op::Const { dst: 0, value: 32, next: 124 }, // 123
        Op::Read { dst: 2, address: 0, next: 125 }, // 124
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 126 }, // 125
        Op::Const { dst: 0, value: 33, next: 127 }, // 126
        Op::Write { address: 0, value: 3, next: 128 }, // 127
        Op::Const { dst: 0, value: 35, next: 129 }, // 128
        Op::Write { address: 0, value: 1, next: 130 }, // 129
        Op::Const { dst: 1, value: 2, next: 131 }, // 130
        Op::Const { dst: 0, value: 16, next: 132 }, // 131
        Op::Write { address: 0, value: 1, next: 133 }, // 132
        Op::Const { dst: 0, value: 10, next: 134 }, // 133
        Op::Const { dst: 1, value: 1, next: 135 }, // 134
        Op::Const { dst: 2, value: 2, next: 136 }, // 135
        Op::Const { dst: 3, value: price, next: 137 }, // 136
        Op::TransferCompute { recipient: 2, amount: 3, next: 138 }, // 137
        Op::Write { address: 0, value: 1, next: 139 }, // 138
        Op::Read { dst: 1, address: 0, next: 140 }, // 139
        Op::Branch { test: 1, nonzero: 139, zero: 141 }, // 140
        Op::Const { dst: 0, value: 11, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 35, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 146 }, // 145
        Op::Const { dst: 0, value: 33, next: 147 }, // 146
        Op::Read { dst: 2, address: 0, next: 148 }, // 147
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 149 }, // 148
        Op::Const { dst: 0, value: 34, next: 150 }, // 149
        Op::Write { address: 0, value: 3, next: 151 }, // 150
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 152 }, // 151
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 153 }, // 152
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 154 }, // 153
        Op::Const { dst: 0, value: 35, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Const { dst: 1, value: 3, next: 157 }, // 156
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
        Op::Read { dst: 2, address: 0, next: 171 }, // 170
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 172 }, // 171
        Op::Branch { test: 3, nonzero: 174, zero: 173 }, // 172
        Op::Const { dst: 3, value: 0, next: 274 }, // 173
        Op::Const { dst: 1, value: 1, next: 175 }, // 174
        Op::Const { dst: 0, value: 39, next: 176 }, // 175
        Op::Write { address: 0, value: 1, next: 177 }, // 176
        Op::Const { dst: 1, value: 4, next: 178 }, // 177
        Op::Const { dst: 0, value: 16, next: 179 }, // 178
        Op::Write { address: 0, value: 1, next: 180 }, // 179
        Op::Const { dst: 0, value: 10, next: 181 }, // 180
        Op::Const { dst: 1, value: 1, next: 182 }, // 181
        Op::Const { dst: 2, value: 2, next: 183 }, // 182
        Op::Const { dst: 3, value: price, next: 184 }, // 183
        Op::TransferCompute { recipient: 2, amount: 3, next: 185 }, // 184
        Op::Write { address: 0, value: 1, next: 186 }, // 185
        Op::Read { dst: 1, address: 0, next: 187 }, // 186
        Op::Branch { test: 1, nonzero: 186, zero: 188 }, // 187
        Op::Const { dst: 0, value: 11, next: 189 }, // 188
        Op::Read { dst: 1, address: 0, next: 190 }, // 189
        Op::Const { dst: 0, value: 32, next: 191 }, // 190
        Op::Write { address: 0, value: 1, next: 192 }, // 191
        Op::Const { dst: 1, value: 5, next: 193 }, // 192
        Op::Const { dst: 0, value: 16, next: 194 }, // 193
        Op::Write { address: 0, value: 1, next: 195 }, // 194
        Op::Const { dst: 0, value: 10, next: 196 }, // 195
        Op::Const { dst: 1, value: 1, next: 197 }, // 196
        Op::Const { dst: 2, value: 2, next: 198 }, // 197
        Op::Const { dst: 3, value: price, next: 199 }, // 198
        Op::TransferCompute { recipient: 2, amount: 3, next: 200 }, // 199
        Op::Write { address: 0, value: 1, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Branch { test: 1, nonzero: 201, zero: 203 }, // 202
        Op::Const { dst: 0, value: 11, next: 204 }, // 203
        Op::Read { dst: 1, address: 0, next: 205 }, // 204
        Op::Const { dst: 0, value: 32, next: 206 }, // 205
        Op::Read { dst: 2, address: 0, next: 207 }, // 206
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 208 }, // 207
        Op::Const { dst: 0, value: 33, next: 209 }, // 208
        Op::Write { address: 0, value: 3, next: 210 }, // 209
        Op::Const { dst: 0, value: 35, next: 211 }, // 210
        Op::Write { address: 0, value: 1, next: 212 }, // 211
        Op::Const { dst: 1, value: 6, next: 213 }, // 212
        Op::Const { dst: 0, value: 16, next: 214 }, // 213
        Op::Write { address: 0, value: 1, next: 215 }, // 214
        Op::Const { dst: 0, value: 10, next: 216 }, // 215
        Op::Const { dst: 1, value: 1, next: 217 }, // 216
        Op::Const { dst: 2, value: 2, next: 218 }, // 217
        Op::Const { dst: 3, value: price, next: 219 }, // 218
        Op::TransferCompute { recipient: 2, amount: 3, next: 220 }, // 219
        Op::Write { address: 0, value: 1, next: 221 }, // 220
        Op::Read { dst: 1, address: 0, next: 222 }, // 221
        Op::Branch { test: 1, nonzero: 221, zero: 223 }, // 222
        Op::Const { dst: 0, value: 11, next: 224 }, // 223
        Op::Read { dst: 1, address: 0, next: 225 }, // 224
        Op::Const { dst: 0, value: 35, next: 226 }, // 225
        Op::Read { dst: 2, address: 0, next: 227 }, // 226
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 228 }, // 227
        Op::Const { dst: 0, value: 33, next: 229 }, // 228
        Op::Read { dst: 2, address: 0, next: 230 }, // 229
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 231 }, // 230
        Op::Const { dst: 0, value: 34, next: 232 }, // 231
        Op::Write { address: 0, value: 3, next: 233 }, // 232
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 234 }, // 233
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 235 }, // 234
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 236 }, // 235
        Op::Const { dst: 0, value: 35, next: 237 }, // 236
        Op::Write { address: 0, value: 1, next: 238 }, // 237
        Op::Const { dst: 1, value: 7, next: 239 }, // 238
        Op::Const { dst: 0, value: 16, next: 240 }, // 239
        Op::Write { address: 0, value: 1, next: 241 }, // 240
        Op::Const { dst: 0, value: 10, next: 242 }, // 241
        Op::Const { dst: 1, value: 1, next: 243 }, // 242
        Op::Const { dst: 2, value: 2, next: 244 }, // 243
        Op::Const { dst: 3, value: price, next: 245 }, // 244
        Op::TransferCompute { recipient: 2, amount: 3, next: 246 }, // 245
        Op::Write { address: 0, value: 1, next: 247 }, // 246
        Op::Read { dst: 1, address: 0, next: 248 }, // 247
        Op::Branch { test: 1, nonzero: 247, zero: 249 }, // 248
        Op::Const { dst: 0, value: 11, next: 250 }, // 249
        Op::Read { dst: 1, address: 0, next: 251 }, // 250
        Op::Const { dst: 0, value: 35, next: 252 }, // 251
        Op::Read { dst: 2, address: 0, next: 253 }, // 252
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 254 }, // 253
        Op::Branch { test: 3, nonzero: 390, zero: 255 }, // 254
        Op::Const { dst: 0, value: 32, next: 256 }, // 255
        Op::Read { dst: 1, address: 0, next: 257 }, // 256
        Op::Const { dst: 0, value: 33, next: 258 }, // 257
        Op::Read { dst: 2, address: 0, next: 259 }, // 258
        Op::Const { dst: 0, value: 34, next: 260 }, // 259
        Op::Read { dst: 3, address: 0, next: 261 }, // 260
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 262 }, // 261
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 263 }, // 262
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 264 }, // 263
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 265 }, // 264
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 266 }, // 265
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 267 }, // 266
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 268 }, // 267
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 269 }, // 268
        Op::Const { dst: 0, value: 32, next: 270 }, // 269
        Op::Write { address: 0, value: 1, next: 271 }, // 270
        Op::Const { dst: 0, value: 33, next: 272 }, // 271
        Op::Write { address: 0, value: 2, next: 273 }, // 272
        Op::Const { dst: 3, value: 0, next: 274 }, // 273
        Op::Const { dst: 0, value: 32, next: 275 }, // 274
        Op::Read { dst: 1, address: 0, next: 276 }, // 275
        Op::Const { dst: 0, value: 33, next: 277 }, // 276
        Op::Read { dst: 2, address: 0, next: 278 }, // 277
        Op::Const { dst: 0, value: 34, next: 279 }, // 278
        Op::Read { dst: 3, address: 0, next: 280 }, // 279
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 281 }, // 280
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 282 }, // 281
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 283 }, // 282
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 284 }, // 283
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 285 }, // 284
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 286 }, // 285
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 287 }, // 286
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 288 }, // 287
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 290 }, // 289
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 291 }, // 290
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 292 }, // 291
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 293 }, // 292
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 294 }, // 293
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 295 }, // 294
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 296 }, // 295
        Op::Const { dst: 0, value: 35, next: 297 }, // 296
        Op::Write { address: 0, value: 1, next: 298 }, // 297
        Op::Const { dst: 1, value: 8, next: 299 }, // 298
        Op::Const { dst: 0, value: 16, next: 300 }, // 299
        Op::Write { address: 0, value: 1, next: 301 }, // 300
        Op::Const { dst: 0, value: 10, next: 302 }, // 301
        Op::Const { dst: 1, value: 1, next: 303 }, // 302
        Op::Const { dst: 2, value: 2, next: 304 }, // 303
        Op::Const { dst: 3, value: price, next: 305 }, // 304
        Op::TransferCompute { recipient: 2, amount: 3, next: 306 }, // 305
        Op::Write { address: 0, value: 1, next: 307 }, // 306
        Op::Read { dst: 1, address: 0, next: 308 }, // 307
        Op::Branch { test: 1, nonzero: 307, zero: 309 }, // 308
        Op::Const { dst: 0, value: 11, next: 310 }, // 309
        Op::Read { dst: 1, address: 0, next: 311 }, // 310
        Op::Const { dst: 0, value: 35, next: 312 }, // 311
        Op::Read { dst: 2, address: 0, next: 313 }, // 312
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 314 }, // 313
        Op::Branch { test: 3, nonzero: 315, zero: 318 }, // 314
        Op::Const { dst: 0, value: 39, next: 316 }, // 315
        Op::Read { dst: 1, address: 0, next: 317 }, // 316
        Op::Branch { test: 1, nonzero: 390, zero: 174 }, // 317
        Op::Const { dst: 0, value: 32, next: 319 }, // 318
        Op::Read { dst: 1, address: 0, next: 320 }, // 319
        Op::Const { dst: 0, value: 36, next: 321 }, // 320
        Op::Read { dst: 2, address: 0, next: 322 }, // 321
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 323 }, // 322
        Op::Branch { test: 3, nonzero: 336, zero: 324 }, // 323
        Op::Const { dst: 0, value: 33, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 37, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 329 }, // 328
        Op::Branch { test: 3, nonzero: 336, zero: 330 }, // 329
        Op::Const { dst: 0, value: 34, next: 331 }, // 330
        Op::Read { dst: 1, address: 0, next: 332 }, // 331
        Op::Const { dst: 0, value: 38, next: 333 }, // 332
        Op::Read { dst: 2, address: 0, next: 334 }, // 333
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 335 }, // 334
        Op::Branch { test: 3, nonzero: 336, zero: 397 }, // 335
        Op::Const { dst: 1, value: 1, next: 337 }, // 336
        Op::Const { dst: 0, value: 30, next: 338 }, // 337
        Op::Write { address: 0, value: 1, next: 339 }, // 338
        Op::Const { dst: 0, value: 32, next: 340 }, // 339
        Op::Read { dst: 1, address: 0, next: 341 }, // 340
        Op::Const { dst: 0, value: 36, next: 342 }, // 341
        Op::Read { dst: 2, address: 0, next: 343 }, // 342
        Op::Const { dst: 0, value: 36, next: 344 }, // 343
        Op::Write { address: 0, value: 1, next: 345 }, // 344
        Op::Const { dst: 0, value: 33, next: 346 }, // 345
        Op::Read { dst: 1, address: 0, next: 347 }, // 346
        Op::Const { dst: 0, value: 37, next: 348 }, // 347
        Op::Read { dst: 2, address: 0, next: 349 }, // 348
        Op::Const { dst: 0, value: 37, next: 350 }, // 349
        Op::Write { address: 0, value: 1, next: 351 }, // 350
        Op::Const { dst: 0, value: 34, next: 352 }, // 351
        Op::Read { dst: 1, address: 0, next: 353 }, // 352
        Op::Const { dst: 0, value: 38, next: 354 }, // 353
        Op::Read { dst: 2, address: 0, next: 355 }, // 354
        Op::Const { dst: 0, value: 38, next: 356 }, // 355
        Op::Write { address: 0, value: 1, next: 357 }, // 356
        Op::Const { dst: 0, value: 34, next: 358 }, // 357
        Op::Read { dst: 3, address: 0, next: 359 }, // 358
        Op::Branch { test: 3, nonzero: 374, zero: 360 }, // 359
        Op::Const { dst: 0, value: 32, next: 361 }, // 360
        Op::Read { dst: 1, address: 0, next: 362 }, // 361
        Op::Const { dst: 0, value: 33, next: 363 }, // 362
        Op::Read { dst: 2, address: 0, next: 364 }, // 363
        Op::Const { dst: 0, value: 100, next: 365 }, // 364
        Op::Read { dst: 3, address: 0, next: 366 }, // 365
        Op::Write { address: 0, value: 1, next: 367 }, // 366
        Op::Const { dst: 3, value: 110, next: 368 }, // 367
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 369 }, // 368
        Op::Branch { test: 3, nonzero: 370, zero: 397 }, // 369
        Op::Const { dst: 3, value: 1, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 372 }, // 371
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 373 }, // 372
        Op::Const { dst: 3, value: 0, next: 365 }, // 373
        Op::Const { dst: 0, value: 32, next: 375 }, // 374
        Op::Read { dst: 1, address: 0, next: 376 }, // 375
        Op::Const { dst: 0, value: 33, next: 377 }, // 376
        Op::Read { dst: 2, address: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 100, next: 379 }, // 378
        Op::Read { dst: 3, address: 0, next: 380 }, // 379
        Op::Write { address: 0, value: 1, next: 381 }, // 380
        Op::Const { dst: 3, value: 110, next: 382 }, // 381
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 383 }, // 382
        Op::Branch { test: 3, nonzero: 384, zero: 397 }, // 383
        Op::Const { dst: 3, value: 1, next: 385 }, // 384
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 386 }, // 385
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 387 }, // 386
        Op::Const { dst: 3, value: 34, next: 388 }, // 387
        Op::Read { dst: 3, address: 3, next: 389 }, // 388
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 379 }, // 389
        Op::Const { dst: 1, value: 1, next: 391 }, // 390
        Op::Const { dst: 0, value: 41, next: 392 }, // 391
        Op::Write { address: 0, value: 1, next: 393 }, // 392
        Op::Const { dst: 1, value: 3, next: 394 }, // 393
        Op::Const { dst: 0, value: 40, next: 395 }, // 394
        Op::Write { address: 0, value: 1, next: 396 }, // 395
        Op::Const { dst: 3, value: 0, next: 397 }, // 396
        Op::Const { dst: 0, value: 12, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Const { dst: 0, value: 51, next: 400 }, // 399
        Op::Read { dst: 2, address: 0, next: 401 }, // 400
        Op::Const { dst: 0, value: 100, next: 402 }, // 401
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 403 }, // 402
        Op::Write { address: 0, value: 1, next: 404 }, // 403
        Op::Const { dst: 3, value: 0, next: 405 }, // 404
        Op::Const { dst: 0, value: 51, next: 406 }, // 405
        Op::Read { dst: 1, address: 0, next: 407 }, // 406
        Op::Const { dst: 0, value: 16, next: 408 }, // 407
        Op::Write { address: 0, value: 1, next: 409 }, // 408
        Op::Const { dst: 0, value: 10, next: 410 }, // 409
        Op::Const { dst: 1, value: 2, next: 411 }, // 410
        Op::Write { address: 0, value: 1, next: 412 }, // 411
        Op::Read { dst: 1, address: 0, next: 413 }, // 412
        Op::Branch { test: 1, nonzero: 412, zero: 414 }, // 413
        Op::Const { dst: 0, value: 11, next: 415 }, // 414
        Op::Read { dst: 1, address: 0, next: 416 }, // 415
        Op::Branch { test: 1, nonzero: 417, zero: 52 }, // 416
        Op::Const { dst: 0, value: 12, next: 418 }, // 417
        Op::Read { dst: 1, address: 0, next: 419 }, // 418
        Op::Const { dst: 0, value: 13, next: 420 }, // 419
        Op::Write { address: 0, value: 1, next: 421 }, // 420
        Op::Const { dst: 1, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 14, next: 423 }, // 422
        Op::Write { address: 0, value: 1, next: 424 }, // 423
        Op::Const { dst: 3, value: 0, next: 44 }, // 424
]
