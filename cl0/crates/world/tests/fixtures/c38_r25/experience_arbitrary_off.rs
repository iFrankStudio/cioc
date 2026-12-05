vec![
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
    ]
