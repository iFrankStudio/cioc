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
        Op::Branch { test: 3, nonzero: 40, zero: 277 }, // 39
        Op::Const { dst: 3, value: 1, next: 41 }, // 40
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 42 }, // 41
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 36 }, // 42
        Op::Const { dst: 0, value: 51, next: 44 }, // 43
        Op::Read { dst: 2, address: 0, next: 45 }, // 44
        Op::Const { dst: 0, value: 100, next: 46 }, // 45
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 47 }, // 46
        Op::Read { dst: 1, address: 0, next: 48 }, // 47
        Op::Const { dst: 0, value: 12, next: 49 }, // 48
        Op::Write { address: 0, value: 1, next: 50 }, // 49
        Op::Const { dst: 3, value: 0, next: 248 }, // 50
        Op::Const { dst: 0, value: 51, next: 52 }, // 51
        Op::Read { dst: 1, address: 0, next: 53 }, // 52
        Op::Const { dst: 0, value: 16, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Const { dst: 0, value: 10, next: 56 }, // 55
        Op::Const { dst: 1, value: 1, next: 57 }, // 56
        Op::Const { dst: 2, value: 2, next: 58 }, // 57
        Op::Const { dst: 3, value: price, next: 59 }, // 58
        Op::TransferCompute { recipient: 2, amount: 3, next: 60 }, // 59
        Op::Write { address: 0, value: 1, next: 61 }, // 60
        Op::Read { dst: 1, address: 0, next: 62 }, // 61
        Op::Branch { test: 1, nonzero: 61, zero: 63 }, // 62
        Op::Const { dst: 0, value: 11, next: 64 }, // 63
        Op::Read { dst: 1, address: 0, next: 65 }, // 64
        Op::Const { dst: 0, value: 12, next: 66 }, // 65
        Op::Write { address: 0, value: 1, next: 358 }, // 66
        Op::Const { dst: 0, value: 40, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 70, zero: 75 }, // 69
        Op::Const { dst: 3, value: 1, next: 71 }, // 70
        Op::Sub { dst: 1, lhs: 1, rhs: 3, next: 72 }, // 71
        Op::Const { dst: 0, value: 40, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 3, value: 0, next: 240 }, // 74
        Op::Const { dst: 0, value: 21, next: 76 }, // 75
        Op::Read { dst: 1, address: 0, next: 77 }, // 76
        Op::Const { dst: 0, value: 51, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 81, zero: 240 }, // 80
        Op::Branch { test: 1, nonzero: 85, zero: 82 }, // 81
        Op::Const { dst: 0, value: 21, next: 83 }, // 82
        Op::Write { address: 0, value: 2, next: 84 }, // 83
        Op::Const { dst: 3, value: 0, next: 240 }, // 84
        Op::SenseOwnCredits { dst: 1, next: 86 }, // 85
        Op::Const { dst: 2, value: 350+10*price, next: 87 }, // 86
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 88 }, // 87
        Op::Branch { test: 3, nonzero: 240, zero: 89 }, // 88
        Op::Const { dst: 1, value: 0, next: 90 }, // 89
        Op::Const { dst: 0, value: 21, next: 91 }, // 90
        Op::Write { address: 0, value: 1, next: 92 }, // 91
        Op::Const { dst: 0, value: 43, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Const { dst: 1, value: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 42, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 42, next: 98 }, // 97
        Op::Read { dst: 1, address: 0, next: 99 }, // 98
        Op::Const { dst: 0, value: 43, next: 100 }, // 99
        Op::Read { dst: 2, address: 0, next: 101 }, // 100
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 102 }, // 101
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
        Op::Const { dst: 0, value: 42, next: 115 }, // 114
        Op::Read { dst: 2, address: 0, next: 116 }, // 115
        Op::Const { dst: 0, value: 60, next: 117 }, // 116
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 118 }, // 117
        Op::Write { address: 0, value: 1, next: 119 }, // 118
        Op::Const { dst: 3, value: 1, next: 120 }, // 119
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 121 }, // 120
        Op::Const { dst: 0, value: 42, next: 122 }, // 121
        Op::Write { address: 0, value: 2, next: 123 }, // 122
        Op::Const { dst: 3, value: 4, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 2, rhs: 3, next: 125 }, // 124
        Op::Branch { test: 3, nonzero: 97, zero: 126 }, // 125
        Op::Const { dst: 0, value: 60, next: 127 }, // 126
        Op::Read { dst: 1, address: 0, next: 128 }, // 127
        Op::Const { dst: 0, value: 32, next: 129 }, // 128
        Op::Write { address: 0, value: 1, next: 130 }, // 129
        Op::Const { dst: 0, value: 61, next: 131 }, // 130
        Op::Read { dst: 2, address: 0, next: 132 }, // 131
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 133 }, // 132
        Op::Const { dst: 0, value: 33, next: 134 }, // 133
        Op::Write { address: 0, value: 3, next: 135 }, // 134
        Op::Const { dst: 0, value: 62, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 138 }, // 137
        Op::Sub { dst: 3, lhs: 2, rhs: 3, next: 139 }, // 138
        Op::Const { dst: 0, value: 34, next: 140 }, // 139
        Op::Write { address: 0, value: 3, next: 141 }, // 140
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 142 }, // 141
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Const { dst: 0, value: 63, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 146 }, // 145
        Op::Branch { test: 3, nonzero: 168, zero: 147 }, // 146
        Op::Const { dst: 0, value: 32, next: 148 }, // 147
        Op::Read { dst: 1, address: 0, next: 149 }, // 148
        Op::Const { dst: 0, value: 33, next: 150 }, // 149
        Op::Read { dst: 2, address: 0, next: 151 }, // 150
        Op::Const { dst: 0, value: 34, next: 152 }, // 151
        Op::Read { dst: 3, address: 0, next: 153 }, // 152
        Op::Const { dst: 0, value: 43, next: 154 }, // 153
        Op::Read { dst: 0, address: 0, next: 155 }, // 154
        Op::Branch { test: 0, nonzero: 156, zero: 164 }, // 155
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 157 }, // 156
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 158 }, // 157
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 159 }, // 158
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 160 }, // 159
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 161 }, // 160
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 162 }, // 161
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 163 }, // 162
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 164 }, // 163
        Op::Const { dst: 0, value: 32, next: 165 }, // 164
        Op::Write { address: 0, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 33, next: 167 }, // 166
        Op::Write { address: 0, value: 2, next: 178 }, // 167
        Op::Const { dst: 0, value: 43, next: 169 }, // 168
        Op::Read { dst: 1, address: 0, next: 170 }, // 169
        Op::Branch { test: 1, nonzero: 233, zero: 171 }, // 170
        Op::Const { dst: 1, value: 4, next: 172 }, // 171
        Op::Const { dst: 0, value: 43, next: 173 }, // 172
        Op::Write { address: 0, value: 1, next: 174 }, // 173
        Op::Const { dst: 1, value: 1, next: 175 }, // 174
        Op::Const { dst: 0, value: 39, next: 176 }, // 175
        Op::Write { address: 0, value: 1, next: 177 }, // 176
        Op::Const { dst: 3, value: 0, next: 94 }, // 177
        Op::Const { dst: 0, value: 32, next: 179 }, // 178
        Op::Read { dst: 1, address: 0, next: 180 }, // 179
        Op::Const { dst: 0, value: 36, next: 181 }, // 180
        Op::Read { dst: 2, address: 0, next: 182 }, // 181
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 268, zero: 184 }, // 183
        Op::Const { dst: 0, value: 33, next: 185 }, // 184
        Op::Read { dst: 1, address: 0, next: 186 }, // 185
        Op::Const { dst: 0, value: 37, next: 187 }, // 186
        Op::Read { dst: 2, address: 0, next: 188 }, // 187
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 189 }, // 188
        Op::Branch { test: 3, nonzero: 268, zero: 190 }, // 189
        Op::Const { dst: 0, value: 34, next: 191 }, // 190
        Op::Read { dst: 1, address: 0, next: 192 }, // 191
        Op::Const { dst: 0, value: 38, next: 193 }, // 192
        Op::Read { dst: 2, address: 0, next: 194 }, // 193
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 195 }, // 194
        Op::Branch { test: 3, nonzero: 268, zero: 240 }, // 195
        Op::Const { dst: 1, value: 1, next: 197 }, // 196
        Op::Const { dst: 0, value: 30, next: 198 }, // 197
        Op::Write { address: 0, value: 1, next: 199 }, // 198
        Op::Const { dst: 0, value: 32, next: 200 }, // 199
        Op::Read { dst: 1, address: 0, next: 201 }, // 200
        Op::Const { dst: 0, value: 36, next: 202 }, // 201
        Op::Read { dst: 2, address: 0, next: 203 }, // 202
        Op::Const { dst: 0, value: 36, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 0, value: 33, next: 206 }, // 205
        Op::Read { dst: 1, address: 0, next: 207 }, // 206
        Op::Const { dst: 0, value: 37, next: 208 }, // 207
        Op::Read { dst: 2, address: 0, next: 209 }, // 208
        Op::Const { dst: 0, value: 37, next: 210 }, // 209
        Op::Write { address: 0, value: 1, next: 211 }, // 210
        Op::Const { dst: 0, value: 34, next: 212 }, // 211
        Op::Read { dst: 1, address: 0, next: 213 }, // 212
        Op::Const { dst: 0, value: 38, next: 214 }, // 213
        Op::Read { dst: 2, address: 0, next: 215 }, // 214
        Op::Const { dst: 0, value: 38, next: 216 }, // 215
        Op::Write { address: 0, value: 1, next: 217 }, // 216
        Op::Const { dst: 0, value: 32, next: 218 }, // 217
        Op::Read { dst: 1, address: 0, next: 219 }, // 218
        Op::Const { dst: 0, value: 33, next: 220 }, // 219
        Op::Read { dst: 2, address: 0, next: 221 }, // 220
        Op::Const { dst: 0, value: 100, next: 222 }, // 221
        Op::Read { dst: 3, address: 0, next: 223 }, // 222
        Op::Write { address: 0, value: 1, next: 224 }, // 223
        Op::Const { dst: 3, value: 110, next: 225 }, // 224
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 226 }, // 225
        Op::Branch { test: 3, nonzero: 227, zero: 260 }, // 226
        Op::Const { dst: 3, value: 1, next: 228 }, // 227
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 229 }, // 228
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 230 }, // 229
        Op::Const { dst: 3, value: 34, next: 231 }, // 230
        Op::Read { dst: 3, address: 3, next: 232 }, // 231
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 222 }, // 232
        Op::Const { dst: 1, value: 1, next: 234 }, // 233
        Op::Const { dst: 0, value: 41, next: 235 }, // 234
        Op::Write { address: 0, value: 1, next: 236 }, // 235
        Op::Const { dst: 1, value: 3, next: 237 }, // 236
        Op::Const { dst: 0, value: 40, next: 238 }, // 237
        Op::Write { address: 0, value: 1, next: 239 }, // 238
        Op::Const { dst: 3, value: 0, next: 240 }, // 239
        Op::Const { dst: 0, value: 12, next: 241 }, // 240
        Op::Read { dst: 1, address: 0, next: 242 }, // 241
        Op::Const { dst: 0, value: 51, next: 243 }, // 242
        Op::Read { dst: 2, address: 0, next: 244 }, // 243
        Op::Const { dst: 0, value: 100, next: 245 }, // 244
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 246 }, // 245
        Op::Write { address: 0, value: 1, next: 247 }, // 246
        Op::Const { dst: 3, value: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 51, next: 249 }, // 248
        Op::Read { dst: 1, address: 0, next: 250 }, // 249
        Op::Const { dst: 0, value: 16, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 10, next: 253 }, // 252
        Op::Const { dst: 1, value: 2, next: 254 }, // 253
        Op::Write { address: 0, value: 1, next: 255 }, // 254
        Op::Read { dst: 1, address: 0, next: 256 }, // 255
        Op::Branch { test: 1, nonzero: 255, zero: 257 }, // 256
        Op::Const { dst: 0, value: 11, next: 258 }, // 257
        Op::Read { dst: 1, address: 0, next: 259 }, // 258
        Op::Branch { test: 1, nonzero: 310, zero: 343 }, // 259
        Op::Const { dst: 0, value: 12, next: 261 }, // 260
        Op::Read { dst: 1, address: 0, next: 262 }, // 261
        Op::Const { dst: 0, value: 13, next: 263 }, // 262
        Op::Write { address: 0, value: 1, next: 264 }, // 263
        Op::Const { dst: 1, value: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 14, next: 266 }, // 265
        Op::Write { address: 0, value: 1, next: 267 }, // 266
        Op::Const { dst: 3, value: 0, next: 277 }, // 267
        Op::Const { dst: 1, value: 1, next: 269 }, // 268
        Op::Const { dst: 0, value: 44, next: 270 }, // 269
        Op::Write { address: 0, value: 1, next: 271 }, // 270
        Op::Const { dst: 1, value: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 45, next: 273 }, // 272
        Op::Write { address: 0, value: 1, next: 274 }, // 273
        Op::Const { dst: 0, value: 47, next: 275 }, // 274
        Op::Write { address: 0, value: 1, next: 276 }, // 275
        Op::Const { dst: 3, value: 0, next: 240 }, // 276
        Op::Const { dst: 1, value: 0, next: 278 }, // 277
        Op::Const { dst: 0, value: 46, next: 279 }, // 278
        Op::Write { address: 0, value: 1, next: 280 }, // 279
        Op::Const { dst: 0, value: 44, next: 281 }, // 280
        Op::Read { dst: 1, address: 0, next: 282 }, // 281
        Op::Branch { test: 1, nonzero: 283, zero: 43 }, // 282
        Op::Const { dst: 0, value: 43, next: 284 }, // 283
        Op::Read { dst: 1, address: 0, next: 285 }, // 284
        Op::Branch { test: 1, nonzero: 286, zero: 291 }, // 285
        Op::Const { dst: 0, value: 51, next: 287 }, // 286
        Op::Read { dst: 1, address: 0, next: 288 }, // 287
        Op::Const { dst: 2, value: 8, next: 289 }, // 288
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 290 }, // 289
        Op::Branch { test: 3, nonzero: 43, zero: 291 }, // 290
        Op::Const { dst: 0, value: 32, next: 292 }, // 291
        Op::Read { dst: 1, address: 0, next: 293 }, // 292
        Op::Const { dst: 0, value: 33, next: 294 }, // 293
        Op::Read { dst: 2, address: 0, next: 295 }, // 294
        Op::Const { dst: 0, value: 51, next: 296 }, // 295
        Op::Read { dst: 3, address: 0, next: 297 }, // 296
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 298 }, // 297
        Op::Const { dst: 0, value: 34, next: 299 }, // 298
        Op::Read { dst: 0, address: 0, next: 300 }, // 299
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 301 }, // 300
        Op::Const { dst: 0, value: 1, next: 302 }, // 301
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 303 }, // 302
        Op::Branch { test: 3, nonzero: 297, zero: 304 }, // 303
        Op::Const { dst: 0, value: 12, next: 305 }, // 304
        Op::Write { address: 0, value: 1, next: 306 }, // 305
        Op::Const { dst: 1, value: 1, next: 307 }, // 306
        Op::Const { dst: 0, value: 46, next: 308 }, // 307
        Op::Write { address: 0, value: 1, next: 309 }, // 308
        Op::Const { dst: 3, value: 0, next: 248 }, // 309
        Op::Const { dst: 0, value: 46, next: 311 }, // 310
        Op::Read { dst: 1, address: 0, next: 312 }, // 311
        Op::Branch { test: 1, nonzero: 313, zero: 260 }, // 312
        Op::Const { dst: 0, value: 51, next: 314 }, // 313
        Op::Read { dst: 2, address: 0, next: 315 }, // 314
        Op::Const { dst: 0, value: 100, next: 316 }, // 315
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 317 }, // 316
        Op::Read { dst: 1, address: 0, next: 318 }, // 317
        Op::Const { dst: 0, value: 12, next: 319 }, // 318
        Op::Read { dst: 2, address: 0, next: 320 }, // 319
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 321 }, // 320
        Op::Branch { test: 3, nonzero: 322, zero: 260 }, // 321
        Op::Const { dst: 0, value: 45, next: 323 }, // 322
        Op::Read { dst: 1, address: 0, next: 324 }, // 323
        Op::Const { dst: 0, value: 51, next: 325 }, // 324
        Op::Read { dst: 2, address: 0, next: 326 }, // 325
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 327 }, // 326
        Op::Branch { test: 3, nonzero: 328, zero: 260 }, // 327
        Op::Const { dst: 0, value: 45, next: 329 }, // 328
        Op::Write { address: 0, value: 2, next: 330 }, // 329
        Op::Const { dst: 0, value: 47, next: 331 }, // 330
        Op::Read { dst: 1, address: 0, next: 332 }, // 331
        Op::Const { dst: 3, value: 1, next: 333 }, // 332
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 334 }, // 333
        Op::Const { dst: 0, value: 47, next: 335 }, // 334
        Op::Write { address: 0, value: 1, next: 336 }, // 335
        Op::Const { dst: 3, value: 2, next: 337 }, // 336
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 338 }, // 337
        Op::Branch { test: 3, nonzero: 260, zero: 339 }, // 338
        Op::Const { dst: 1, value: 0, next: 340 }, // 339
        Op::Const { dst: 0, value: 44, next: 341 }, // 340
        Op::Write { address: 0, value: 1, next: 342 }, // 341
        Op::Const { dst: 3, value: 0, next: 196 }, // 342
        Op::Const { dst: 0, value: 46, next: 344 }, // 343
        Op::Read { dst: 1, address: 0, next: 345 }, // 344
        Op::Branch { test: 1, nonzero: 346, zero: 51 }, // 345
        Op::Const { dst: 1, value: 0, next: 347 }, // 346
        Op::Const { dst: 0, value: 44, next: 348 }, // 347
        Op::Write { address: 0, value: 1, next: 349 }, // 348
        Op::Const { dst: 0, value: 46, next: 350 }, // 349
        Op::Write { address: 0, value: 1, next: 351 }, // 350
        Op::Const { dst: 1, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 41, next: 353 }, // 352
        Op::Write { address: 0, value: 1, next: 354 }, // 353
        Op::Const { dst: 1, value: 3, next: 355 }, // 354
        Op::Const { dst: 0, value: 40, next: 356 }, // 355
        Op::Write { address: 0, value: 1, next: 357 }, // 356
        Op::Const { dst: 3, value: 0, next: 51 }, // 357
        Op::Const { dst: 0, value: 44, next: 359 }, // 358
        Op::Read { dst: 1, address: 0, next: 360 }, // 359
        Op::Branch { test: 1, nonzero: 240, zero: 67 }, // 360
]
