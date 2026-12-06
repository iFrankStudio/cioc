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
        Op::Const { dst: 0, value: 51, next: 231 }, // 230
        Op::Read { dst: 1, address: 0, next: 232 }, // 231
        Op::Const { dst: 2, value: 2, next: 233 }, // 232
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 234 }, // 233
        Op::Const { dst: 0, value: 16, next: 235 }, // 234
        Op::Write { address: 0, value: 1, next: 236 }, // 235
        Op::Const { dst: 0, value: 10, next: 237 }, // 236
        Op::Const { dst: 1, value: 1, next: 238 }, // 237
        Op::Const { dst: 2, value: 2, next: 239 }, // 238
        Op::Const { dst: 3, value: price, next: 240 }, // 239
        Op::TransferCompute { recipient: 2, amount: 3, next: 241 }, // 240
        Op::Write { address: 0, value: 1, next: 242 }, // 241
        Op::Read { dst: 1, address: 0, next: 243 }, // 242
        Op::Branch { test: 1, nonzero: 242, zero: 244 }, // 243
        Op::Const { dst: 0, value: 11, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 72, next: 247 }, // 246
        Op::Write { address: 0, value: 1, next: 248 }, // 247
        Op::Const { dst: 0, value: 51, next: 249 }, // 248
        Op::Read { dst: 1, address: 0, next: 250 }, // 249
        Op::Const { dst: 2, value: 1, next: 251 }, // 250
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 252 }, // 251
        Op::Const { dst: 0, value: 16, next: 253 }, // 252
        Op::Write { address: 0, value: 1, next: 254 }, // 253
        Op::Const { dst: 0, value: 10, next: 255 }, // 254
        Op::Const { dst: 1, value: 1, next: 256 }, // 255
        Op::Const { dst: 2, value: 2, next: 257 }, // 256
        Op::Const { dst: 3, value: price, next: 258 }, // 257
        Op::TransferCompute { recipient: 2, amount: 3, next: 259 }, // 258
        Op::Write { address: 0, value: 1, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Branch { test: 1, nonzero: 260, zero: 262 }, // 261
        Op::Const { dst: 0, value: 11, next: 263 }, // 262
        Op::Read { dst: 1, address: 0, next: 264 }, // 263
        Op::Const { dst: 0, value: 73, next: 265 }, // 264
        Op::Write { address: 0, value: 1, next: 266 }, // 265
        Op::Const { dst: 0, value: 12, next: 267 }, // 266
        Op::Read { dst: 1, address: 0, next: 268 }, // 267
        Op::Const { dst: 0, value: 73, next: 269 }, // 268
        Op::Read { dst: 2, address: 0, next: 270 }, // 269
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 271 }, // 270
        Op::Const { dst: 0, value: 72, next: 272 }, // 271
        Op::Read { dst: 1, address: 0, next: 273 }, // 272
        Op::Sub { dst: 2, lhs: 2, rhs: 1, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 34, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 51, next: 278 }, // 277
        Op::Read { dst: 3, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 2, next: 280 }, // 279
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 281 }, // 280
        Op::Branch { test: 3, nonzero: 282, zero: 289 }, // 281
        Op::Const { dst: 0, value: 34, next: 283 }, // 282
        Op::Read { dst: 0, address: 0, next: 284 }, // 283
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 285 }, // 284
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 286 }, // 285
        Op::Const { dst: 0, value: 1, next: 287 }, // 286
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 288 }, // 287
        Op::Branch { test: 3, nonzero: 282, zero: 289 }, // 288
        Op::Const { dst: 0, value: 32, next: 290 }, // 289
        Op::Write { address: 0, value: 1, next: 291 }, // 290
        Op::Const { dst: 0, value: 33, next: 292 }, // 291
        Op::Write { address: 0, value: 2, next: 293 }, // 292
        Op::Const { dst: 1, value: 0, next: 294 }, // 293
        Op::Const { dst: 0, value: 16, next: 295 }, // 294
        Op::Write { address: 0, value: 1, next: 296 }, // 295
        Op::Const { dst: 0, value: 10, next: 297 }, // 296
        Op::Const { dst: 1, value: 1, next: 298 }, // 297
        Op::Const { dst: 2, value: 2, next: 299 }, // 298
        Op::Const { dst: 3, value: price, next: 300 }, // 299
        Op::TransferCompute { recipient: 2, amount: 3, next: 301 }, // 300
        Op::Write { address: 0, value: 1, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Branch { test: 1, nonzero: 302, zero: 304 }, // 303
        Op::Const { dst: 0, value: 11, next: 305 }, // 304
        Op::Read { dst: 1, address: 0, next: 306 }, // 305
        Op::Const { dst: 0, value: 32, next: 307 }, // 306
        Op::Read { dst: 2, address: 0, next: 308 }, // 307
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 309 }, // 308
        Op::Branch { test: 3, nonzero: 310, zero: 68 }, // 309
        Op::Const { dst: 1, value: 1, next: 311 }, // 310
        Op::Const { dst: 0, value: 74, next: 312 }, // 311
        Op::Write { address: 0, value: 1, next: 313 }, // 312
        Op::Const { dst: 3, value: 0, next: 141 }, // 313
]
