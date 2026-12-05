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
        Op::Const { dst: 0, value: 51, next: 34 }, // 33
        Op::Read { dst: 2, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 37 }, // 36
        Op::Read { dst: 1, address: 0, next: 420 }, // 37
        Op::Const { dst: 0, value: 12, next: 39 }, // 38
        Op::Write { address: 0, value: 1, next: 40 }, // 39
        Op::Const { dst: 3, value: 0, next: 105 }, // 40
        Op::Const { dst: 0, value: 51, next: 42 }, // 41
        Op::Read { dst: 1, address: 0, next: 43 }, // 42
        Op::Const { dst: 0, value: 16, next: 44 }, // 43
        Op::Write { address: 0, value: 1, next: 45 }, // 44
        Op::Const { dst: 0, value: 10, next: 46 }, // 45
        Op::Const { dst: 1, value: 1, next: 47 }, // 46
        Op::Const { dst: 2, value: 2, next: 48 }, // 47
        Op::Const { dst: 3, value: price, next: 49 }, // 48
        Op::TransferCompute { recipient: 2, amount: 3, next: 50 }, // 49
        Op::Write { address: 0, value: 1, next: 51 }, // 50
        Op::Read { dst: 1, address: 0, next: 52 }, // 51
        Op::Branch { test: 1, nonzero: 51, zero: 53 }, // 52
        Op::Const { dst: 0, value: 11, next: 54 }, // 53
        Op::Read { dst: 1, address: 0, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 125 }, // 56
        Op::Const { dst: 3, value: 0, next: 58 }, // 57
        Op::Const { dst: 0, value: 32, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 36, next: 61 }, // 60
        Op::Read { dst: 2, address: 0, next: 62 }, // 61
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 63 }, // 62
        Op::Branch { test: 3, nonzero: 76, zero: 64 }, // 63
        Op::Const { dst: 0, value: 33, next: 65 }, // 64
        Op::Read { dst: 1, address: 0, next: 66 }, // 65
        Op::Const { dst: 0, value: 37, next: 67 }, // 66
        Op::Read { dst: 2, address: 0, next: 68 }, // 67
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 69 }, // 68
        Op::Branch { test: 3, nonzero: 76, zero: 70 }, // 69
        Op::Const { dst: 0, value: 34, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 38, next: 73 }, // 72
        Op::Read { dst: 2, address: 0, next: 74 }, // 73
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 75 }, // 74
        Op::Branch { test: 3, nonzero: 76, zero: 98 }, // 75
        Op::Const { dst: 1, value: 1, next: 77 }, // 76
        Op::Const { dst: 0, value: 30, next: 78 }, // 77
        Op::Write { address: 0, value: 1, next: 79 }, // 78
        Op::Const { dst: 0, value: 32, next: 80 }, // 79
        Op::Read { dst: 1, address: 0, next: 81 }, // 80
        Op::Const { dst: 0, value: 36, next: 82 }, // 81
        Op::Read { dst: 2, address: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 36, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 33, next: 86 }, // 85
        Op::Read { dst: 1, address: 0, next: 87 }, // 86
        Op::Const { dst: 0, value: 37, next: 88 }, // 87
        Op::Read { dst: 2, address: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 37, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 0, value: 34, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 38, next: 94 }, // 93
        Op::Read { dst: 2, address: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 38, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 34, next: 443 }, // 97
        Op::Const { dst: 0, value: 12, next: 99 }, // 98
        Op::Read { dst: 1, address: 0, next: 100 }, // 99
        Op::Const { dst: 0, value: 51, next: 101 }, // 100
        Op::Read { dst: 2, address: 0, next: 102 }, // 101
        Op::Const { dst: 0, value: 100, next: 103 }, // 102
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 450 }, // 103
        Op::Const { dst: 3, value: 0, next: 105 }, // 104
        Op::Const { dst: 0, value: 51, next: 106 }, // 105
        Op::Read { dst: 1, address: 0, next: 107 }, // 106
        Op::Const { dst: 0, value: 16, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Const { dst: 0, value: 10, next: 110 }, // 109
        Op::Const { dst: 1, value: 2, next: 111 }, // 110
        Op::Write { address: 0, value: 1, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Branch { test: 1, nonzero: 112, zero: 114 }, // 113
        Op::Const { dst: 0, value: 11, next: 115 }, // 114
        Op::Read { dst: 1, address: 0, next: 116 }, // 115
        Op::Branch { test: 1, nonzero: 117, zero: 41 }, // 116
        Op::Const { dst: 0, value: 12, next: 118 }, // 117
        Op::Read { dst: 1, address: 0, next: 119 }, // 118
        Op::Const { dst: 0, value: 13, next: 120 }, // 119
        Op::Write { address: 0, value: 1, next: 121 }, // 120
        Op::Const { dst: 1, value: 1, next: 122 }, // 121
        Op::Const { dst: 0, value: 14, next: 123 }, // 122
        Op::Write { address: 0, value: 1, next: 124 }, // 123
        Op::Const { dst: 3, value: 0, next: 33 }, // 124
        Op::Const { dst: 0, value: 51, next: 126 }, // 125
        Op::Read { dst: 1, address: 0, next: 127 }, // 126
        Op::Const { dst: 0, value: 203, next: 128 }, // 127
        Op::Read { dst: 2, address: 0, next: 129 }, // 128
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 130 }, // 129
        Op::Branch { test: 3, nonzero: 136, zero: 131 }, // 130
        Op::Const { dst: 0, value: 12, next: 132 }, // 131
        Op::Read { dst: 1, address: 0, next: 133 }, // 132
        Op::Const { dst: 0, value: 204, next: 134 }, // 133
        Op::Write { address: 0, value: 1, next: 135 }, // 134
        Op::Const { dst: 0, value: 0, next: 98 }, // 135
        Op::Branch { test: 2, nonzero: 137, zero: 412 }, // 136
        Op::Const { dst: 0, value: 201, next: 138 }, // 137
        Op::Read { dst: 3, address: 0, next: 139 }, // 138
        Op::Branch { test: 3, nonzero: 140, zero: 412 }, // 139
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 141 }, // 140
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 142 }, // 141
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 143 }, // 142
        Op::Branch { test: 3, nonzero: 412, zero: 415 }, // 143
        Op::Const { dst: 0, value: 203, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 0, value: 201, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 0, value: 204, next: 149 }, // 148
        Op::Read { dst: 1, address: 0, next: 150 }, // 149
        Op::Const { dst: 0, value: 202, next: 151 }, // 150
        Op::Write { address: 0, value: 1, next: 152 }, // 151
        Op::Const { dst: 0, value: 51, next: 153 }, // 152
        Op::Read { dst: 1, address: 0, next: 154 }, // 153
        Op::Const { dst: 0, value: 203, next: 155 }, // 154
        Op::Write { address: 0, value: 1, next: 156 }, // 155
        Op::Const { dst: 0, value: 12, next: 157 }, // 156
        Op::Read { dst: 1, address: 0, next: 158 }, // 157
        Op::Const { dst: 0, value: 204, next: 159 }, // 158
        Op::Write { address: 0, value: 1, next: 160 }, // 159
        Op::Const { dst: 0, value: 0, next: 98 }, // 160
        Op::Const { dst: 0, value: 51, next: 162 }, // 161
        Op::Read { dst: 1, address: 0, next: 163 }, // 162
        Op::Const { dst: 0, value: 205, next: 164 }, // 163
        Op::Write { address: 0, value: 1, next: 165 }, // 164
        Op::Const { dst: 0, value: 12, next: 166 }, // 165
        Op::Read { dst: 1, address: 0, next: 167 }, // 166
        Op::Const { dst: 0, value: 206, next: 168 }, // 167
        Op::Write { address: 0, value: 1, next: 169 }, // 168
        Op::Const { dst: 1, value: 1, next: 170 }, // 169
        Op::Const { dst: 0, value: 77, next: 171 }, // 170
        Op::Write { address: 0, value: 1, next: 172 }, // 171
        Op::Const { dst: 0, value: 0, next: 173 }, // 172
        Op::SenseOwnCredits { dst: 1, next: 174 }, // 173
        Op::Const { dst: 2, value: 6000, next: 175 }, // 174
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 176 }, // 175
        Op::Branch { test: 3, nonzero: 368, zero: 177 }, // 176
        Op::Const { dst: 3, value: 202, next: 178 }, // 177
        Op::Read { dst: 1, address: 3, next: 179 }, // 178
        Op::Const { dst: 2, value: -2048, next: 180 }, // 179
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 181 }, // 180
        Op::Branch { test: 0, nonzero: 368, zero: 182 }, // 181
        Op::Const { dst: 2, value: 2048, next: 183 }, // 182
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 184 }, // 183
        Op::Branch { test: 0, nonzero: 368, zero: 185 }, // 184
        Op::Const { dst: 0, value: 2, next: 186 }, // 185
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 187 }, // 186
        Op::Const { dst: 0, value: 208, next: 188 }, // 187
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 189 }, // 188
        Op::Branch { test: 0, nonzero: 178, zero: 190 }, // 189
        Op::Const { dst: 0, value: 201, next: 191 }, // 190
        Op::Read { dst: 1, address: 0, next: 192 }, // 191
        Op::Const { dst: 0, value: 205, next: 193 }, // 192
        Op::Read { dst: 2, address: 0, next: 194 }, // 193
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 195 }, // 194
        Op::Branch { test: 3, nonzero: 196, zero: 208 }, // 195
        Op::Const { dst: 0, value: 201, next: 197 }, // 196
        Op::Write { address: 0, value: 2, next: 198 }, // 197
        Op::Const { dst: 0, value: 205, next: 199 }, // 198
        Op::Write { address: 0, value: 1, next: 200 }, // 199
        Op::Const { dst: 0, value: 202, next: 201 }, // 200
        Op::Read { dst: 1, address: 0, next: 202 }, // 201
        Op::Const { dst: 0, value: 206, next: 203 }, // 202
        Op::Read { dst: 2, address: 0, next: 204 }, // 203
        Op::Const { dst: 0, value: 202, next: 205 }, // 204
        Op::Write { address: 0, value: 2, next: 206 }, // 205
        Op::Const { dst: 0, value: 206, next: 207 }, // 206
        Op::Write { address: 0, value: 1, next: 208 }, // 207
        Op::Const { dst: 0, value: 203, next: 209 }, // 208
        Op::Read { dst: 1, address: 0, next: 210 }, // 209
        Op::Const { dst: 0, value: 201, next: 211 }, // 210
        Op::Read { dst: 2, address: 0, next: 212 }, // 211
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 213 }, // 212
        Op::Const { dst: 0, value: 208, next: 214 }, // 213
        Op::Write { address: 0, value: 3, next: 215 }, // 214
        Op::Const { dst: 0, value: 208, next: 216 }, // 215
        Op::Read { dst: 1, address: 0, next: 217 }, // 216
        Op::Const { dst: 0, value: 208, next: 218 }, // 217
        Op::Read { dst: 2, address: 0, next: 219 }, // 218
        Op::Const { dst: 3, value: 0, next: 220 }, // 219
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 221 }, // 220
        Op::Const { dst: 0, value: 1, next: 222 }, // 221
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 223 }, // 222
        Op::Branch { test: 2, nonzero: 220, zero: 224 }, // 223
        Op::Const { dst: 0, value: 210, next: 225 }, // 224
        Op::Write { address: 0, value: 3, next: 226 }, // 225
        Op::Const { dst: 0, value: 206, next: 227 }, // 226
        Op::Read { dst: 1, address: 0, next: 228 }, // 227
        Op::Const { dst: 0, value: 204, next: 229 }, // 228
        Op::Read { dst: 2, address: 0, next: 230 }, // 229
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 231 }, // 230
        Op::Const { dst: 0, value: 211, next: 232 }, // 231
        Op::Write { address: 0, value: 3, next: 233 }, // 232
        Op::Const { dst: 0, value: 204, next: 234 }, // 233
        Op::Read { dst: 1, address: 0, next: 235 }, // 234
        Op::Const { dst: 0, value: 202, next: 236 }, // 235
        Op::Read { dst: 2, address: 0, next: 237 }, // 236
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 238 }, // 237
        Op::Const { dst: 0, value: 212, next: 239 }, // 238
        Op::Write { address: 0, value: 3, next: 240 }, // 239
        Op::Const { dst: 0, value: 211, next: 241 }, // 240
        Op::Read { dst: 1, address: 0, next: 242 }, // 241
        Op::Const { dst: 0, value: 212, next: 243 }, // 242
        Op::Read { dst: 2, address: 0, next: 244 }, // 243
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 245 }, // 244
        Op::Const { dst: 0, value: 213, next: 246 }, // 245
        Op::Write { address: 0, value: 3, next: 247 }, // 246
        Op::Const { dst: 1, value: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 219, next: 249 }, // 248
        Op::Write { address: 0, value: 1, next: 250 }, // 249
        Op::Const { dst: 0, value: 213, next: 251 }, // 250
        Op::Read { dst: 1, address: 0, next: 252 }, // 251
        Op::Const { dst: 0, value: 210, next: 253 }, // 252
        Op::Read { dst: 2, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 0, next: 309 }, // 254
        Op::Const { dst: 0, value: 215, next: 256 }, // 255
        Op::Write { address: 0, value: 3, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Read { dst: 1, address: 0, next: 259 }, // 258
        Op::Const { dst: 2, value: 0, next: 260 }, // 259
        Op::Const { dst: 3, value: 0, next: 261 }, // 260
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 262 }, // 261
        Op::Const { dst: 0, value: 215, next: 263 }, // 262
        Op::Read { dst: 0, address: 0, next: 264 }, // 263
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 1, nonzero: 261, zero: 268 }, // 267
        Op::Const { dst: 0, value: 216, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 212, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 216, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 217, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 1, value: 1, next: 278 }, // 277
        Op::Const { dst: 0, value: 219, next: 279 }, // 278
        Op::Write { address: 0, value: 1, next: 280 }, // 279
        Op::Const { dst: 0, value: 217, next: 281 }, // 280
        Op::Read { dst: 1, address: 0, next: 282 }, // 281
        Op::Const { dst: 0, value: 208, next: 283 }, // 282
        Op::Read { dst: 2, address: 0, next: 284 }, // 283
        Op::Const { dst: 0, value: 0, next: 309 }, // 284
        Op::Const { dst: 0, value: 218, next: 286 }, // 285
        Op::Write { address: 0, value: 3, next: 287 }, // 286
        Op::Const { dst: 0, value: 202, next: 288 }, // 287
        Op::Read { dst: 1, address: 0, next: 289 }, // 288
        Op::Const { dst: 0, value: 218, next: 290 }, // 289
        Op::Read { dst: 2, address: 0, next: 291 }, // 290
        Op::Const { dst: 0, value: 201, next: 292 }, // 291
        Op::Read { dst: 3, address: 0, next: 293 }, // 292
        Op::Const { dst: 0, value: 215, next: 294 }, // 293
        Op::Read { dst: 0, address: 0, next: 295 }, // 294
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 296 }, // 295
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 297 }, // 296
        Op::Const { dst: 0, value: 1, next: 298 }, // 297
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 299 }, // 298
        Op::Branch { test: 3, nonzero: 293, zero: 300 }, // 299
        Op::Const { dst: 0, value: 32, next: 301 }, // 300
        Op::Write { address: 0, value: 1, next: 302 }, // 301
        Op::Const { dst: 0, value: 33, next: 303 }, // 302
        Op::Write { address: 0, value: 2, next: 304 }, // 303
        Op::Const { dst: 0, value: 215, next: 305 }, // 304
        Op::Read { dst: 1, address: 0, next: 306 }, // 305
        Op::Const { dst: 0, value: 34, next: 307 }, // 306
        Op::Write { address: 0, value: 1, next: 308 }, // 307
        Op::Const { dst: 0, value: 0, next: 379 }, // 308
        Op::Const { dst: 3, value: 1, next: 310 }, // 309
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 311 }, // 310
        Op::Branch { test: 0, nonzero: 315, zero: 312 }, // 311
        Op::Const { dst: 3, value: 0, next: 313 }, // 312
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 0, next: 353 }, // 314
        Op::Const { dst: 3, value: 0, next: 316 }, // 315
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 317 }, // 316
        Op::Branch { test: 0, nonzero: 318, zero: 321 }, // 317
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 319 }, // 318
        Op::Const { dst: 3, value: 1, next: 320 }, // 319
        Op::Const { dst: 0, value: 0, next: 322 }, // 320
        Op::Const { dst: 3, value: 0, next: 322 }, // 321
        Op::Const { dst: 0, value: 214, next: 323 }, // 322
        Op::Write { address: 0, value: 3, next: 324 }, // 323
        Op::Const { dst: 3, value: 0, next: 325 }, // 324
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 326 }, // 325
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 327 }, // 326
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 328 }, // 327
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 329 }, // 328
        Op::Branch { test: 0, nonzero: 339, zero: 330 }, // 329
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 331 }, // 330
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 332 }, // 331
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 333 }, // 332
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 334 }, // 333
        Op::Const { dst: 0, value: 8, next: 335 }, // 334
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 336 }, // 335
        Op::Const { dst: 0, value: 257, next: 337 }, // 336
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 338 }, // 337
        Op::Branch { test: 0, nonzero: 325, zero: 368 }, // 338
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 340 }, // 339
        Op::Branch { test: 0, nonzero: 347, zero: 341 }, // 340
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 342 }, // 341
        Op::Const { dst: 0, value: 1, next: 343 }, // 342
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 344 }, // 343
        Op::Const { dst: 0, value: 257, next: 345 }, // 344
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 346 }, // 345
        Op::Branch { test: 0, nonzero: 339, zero: 368 }, // 346
        Op::Branch { test: 1, nonzero: 368, zero: 348 }, // 347
        Op::Const { dst: 0, value: 214, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Branch { test: 1, nonzero: 351, zero: 353 }, // 350
        Op::Const { dst: 0, value: 0, next: 352 }, // 351
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 353 }, // 352
        Op::Const { dst: 0, value: 219, next: 354 }, // 353
        Op::Read { dst: 1, address: 0, next: 355 }, // 354
        Op::Branch { test: 1, nonzero: 362, zero: 356 }, // 355
        Op::Const { dst: 2, value: -64, next: 357 }, // 356
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 358 }, // 357
        Op::Branch { test: 0, nonzero: 368, zero: 359 }, // 358
        Op::Const { dst: 2, value: 64, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 368, zero: 255 }, // 361
        Op::Const { dst: 2, value: -256, next: 363 }, // 362
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 364 }, // 363
        Op::Branch { test: 0, nonzero: 368, zero: 365 }, // 364
        Op::Const { dst: 2, value: 256, next: 366 }, // 365
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 367 }, // 366
        Op::Branch { test: 0, nonzero: 368, zero: 285 }, // 367
        Op::Const { dst: 0, value: 0, next: 369 }, // 368
        Op::Const { dst: 1, value: 1, next: 370 }, // 369
        Op::Const { dst: 0, value: 78, next: 371 }, // 370
        Op::Write { address: 0, value: 1, next: 372 }, // 371
        Op::Const { dst: 1, value: 0, next: 373 }, // 372
        Op::Const { dst: 0, value: 201, next: 374 }, // 373
        Op::Write { address: 0, value: 1, next: 375 }, // 374
        Op::Const { dst: 1, value: 0, next: 376 }, // 375
        Op::Const { dst: 0, value: 203, next: 377 }, // 376
        Op::Write { address: 0, value: 1, next: 378 }, // 377
        Op::Const { dst: 0, value: 0, next: 98 }, // 378
        Op::Const { dst: 1, value: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 201, next: 381 }, // 380
        Op::Write { address: 0, value: 1, next: 382 }, // 381
        Op::Const { dst: 1, value: 0, next: 383 }, // 382
        Op::Const { dst: 0, value: 203, next: 384 }, // 383
        Op::Write { address: 0, value: 1, next: 385 }, // 384
        Op::Const { dst: 1, value: 1, next: 386 }, // 385
        Op::Const { dst: 0, value: 75, next: 387 }, // 386
        Op::Write { address: 0, value: 1, next: 388 }, // 387
        Op::Const { dst: 1, value: 2, next: 389 }, // 388
        Op::Const { dst: 0, value: 76, next: 390 }, // 389
        Op::Write { address: 0, value: 1, next: 411 }, // 390
        Op::Const { dst: 0, value: 16, next: 392 }, // 391
        Op::Write { address: 0, value: 1, next: 393 }, // 392
        Op::Const { dst: 0, value: 10, next: 394 }, // 393
        Op::Const { dst: 1, value: 1, next: 395 }, // 394
        Op::Const { dst: 2, value: 2, next: 396 }, // 395
        Op::Const { dst: 3, value: price, next: 397 }, // 396
        Op::TransferCompute { recipient: 2, amount: 3, next: 398 }, // 397
        Op::Write { address: 0, value: 1, next: 399 }, // 398
        Op::Read { dst: 1, address: 0, next: 400 }, // 399
        Op::Branch { test: 1, nonzero: 399, zero: 401 }, // 400
        Op::Const { dst: 0, value: 11, next: 402 }, // 401
        Op::Read { dst: 1, address: 0, next: 403 }, // 402
        Op::Const { dst: 0, value: 32, next: 404 }, // 403
        Op::Read { dst: 2, address: 0, next: 405 }, // 404
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 406 }, // 405
        Op::Branch { test: 3, nonzero: 407, zero: 57 }, // 406
        Op::Const { dst: 1, value: 1, next: 408 }, // 407
        Op::Const { dst: 0, value: 74, next: 409 }, // 408
        Op::Write { address: 0, value: 1, next: 410 }, // 409
        Op::Const { dst: 3, value: 0, next: 98 }, // 410
        Op::Const { dst: 1, value: 0, next: 391 }, // 411
        Op::SenseOwnCredits { dst: 1, next: 413 }, // 412
        Op::Const { dst: 0, value: 220, next: 414 }, // 413
        Op::Write { address: 0, value: 1, next: 144 }, // 414
        Op::SenseOwnCredits { dst: 1, next: 416 }, // 415
        Op::Const { dst: 0, value: 220, next: 417 }, // 416
        Op::Read { dst: 2, address: 0, next: 418 }, // 417
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 419 }, // 418
        Op::Branch { test: 3, nonzero: 161, zero: 412 }, // 419
        Op::Branch { test: 1, nonzero: 421, zero: 423 }, // 420
        Op::Const { dst: 2, value: 1000000, next: 422 }, // 421
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 38 }, // 422
        Op::Const { dst: 0, value: 36, next: 424 }, // 423
        Op::Read { dst: 1, address: 0, next: 425 }, // 424
        Op::Const { dst: 0, value: 37, next: 426 }, // 425
        Op::Read { dst: 2, address: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 51, next: 428 }, // 427
        Op::Read { dst: 3, address: 0, next: 429 }, // 428
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 430 }, // 429
        Op::Const { dst: 0, value: 38, next: 431 }, // 430
        Op::Read { dst: 0, address: 0, next: 432 }, // 431
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 433 }, // 432
        Op::Const { dst: 0, value: 1, next: 434 }, // 433
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 435 }, // 434
        Op::Branch { test: 3, nonzero: 429, zero: 436 }, // 435
        Op::Const { dst: 0, value: 51, next: 437 }, // 436
        Op::Read { dst: 2, address: 0, next: 438 }, // 437
        Op::Const { dst: 0, value: 100, next: 439 }, // 438
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 440 }, // 439
        Op::Const { dst: 2, value: 1000000, next: 441 }, // 440
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 442 }, // 441
        Op::Write { address: 0, value: 2, next: 38 }, // 442
        Op::Const { dst: 0, value: 104, next: 444 }, // 443
        Op::Const { dst: 2, value: 103+width, next: 445 }, // 444
        Op::Const { dst: 1, value: 1, next: 446 }, // 445
        Op::Delete { address: 0, next: 447 }, // 446
        Op::Sub { dst: 3, lhs: 0, rhs: 2, next: 448 }, // 447
        Op::Branch { test: 3, nonzero: 449, zero: 98 }, // 448
        Op::Add { dst: 0, lhs: 0, rhs: 1, next: 446 }, // 449
]
