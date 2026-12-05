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
        Op::Const { dst: 3, value: 0, next: 394 }, // 51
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
        Op::Branch { test: 3, nonzero: 74, zero: 386 }, // 73
        Op::Branch { test: 1, nonzero: 78, zero: 75 }, // 74
        Op::Const { dst: 0, value: 21, next: 76 }, // 75
        Op::Write { address: 0, value: 2, next: 77 }, // 76
        Op::Const { dst: 3, value: 0, next: 386 }, // 77
        Op::SenseOwnCredits { dst: 1, next: 79 }, // 78
        Op::Const { dst: 2, value: 350+10*price, next: 80 }, // 79
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 81 }, // 80
        Op::Branch { test: 3, nonzero: 386, zero: 82 }, // 81
        Op::Const { dst: 1, value: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 21, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 39, next: 86 }, // 85
        Op::Write { address: 0, value: 1, next: 87 }, // 86
        Op::Const { dst: 1, value: 0, next: 88 }, // 87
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
        Op::Const { dst: 0, value: 32, next: 101 }, // 100
        Op::Write { address: 0, value: 1, next: 102 }, // 101
        Op::Const { dst: 1, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 16, next: 104 }, // 103
        Op::Write { address: 0, value: 1, next: 105 }, // 104
        Op::Const { dst: 0, value: 10, next: 106 }, // 105
        Op::Const { dst: 1, value: 1, next: 107 }, // 106
        Op::Const { dst: 2, value: 2, next: 108 }, // 107
        Op::Const { dst: 3, value: price, next: 109 }, // 108
        Op::TransferCompute { recipient: 2, amount: 3, next: 110 }, // 109
        Op::Write { address: 0, value: 1, next: 111 }, // 110
        Op::Read { dst: 1, address: 0, next: 112 }, // 111
        Op::Branch { test: 1, nonzero: 111, zero: 113 }, // 112
        Op::Const { dst: 0, value: 11, next: 114 }, // 113
        Op::Read { dst: 1, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 32, next: 116 }, // 115
        Op::Read { dst: 2, address: 0, next: 117 }, // 116
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 118 }, // 117
        Op::Const { dst: 0, value: 33, next: 119 }, // 118
        Op::Write { address: 0, value: 3, next: 120 }, // 119
        Op::Const { dst: 0, value: 35, next: 121 }, // 120
        Op::Write { address: 0, value: 1, next: 122 }, // 121
        Op::Const { dst: 1, value: 2, next: 123 }, // 122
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
        Op::Const { dst: 0, value: 33, next: 139 }, // 138
        Op::Read { dst: 2, address: 0, next: 140 }, // 139
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 141 }, // 140
        Op::Const { dst: 0, value: 34, next: 142 }, // 141
        Op::Write { address: 0, value: 3, next: 143 }, // 142
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 144 }, // 143
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 145 }, // 144
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 146 }, // 145
        Op::Const { dst: 0, value: 35, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 1, value: 3, next: 149 }, // 148
        Op::Const { dst: 0, value: 16, next: 150 }, // 149
        Op::Write { address: 0, value: 1, next: 151 }, // 150
        Op::Const { dst: 0, value: 10, next: 152 }, // 151
        Op::Const { dst: 1, value: 1, next: 153 }, // 152
        Op::Const { dst: 2, value: 2, next: 154 }, // 153
        Op::Const { dst: 3, value: price, next: 155 }, // 154
        Op::TransferCompute { recipient: 2, amount: 3, next: 156 }, // 155
        Op::Write { address: 0, value: 1, next: 157 }, // 156
        Op::Read { dst: 1, address: 0, next: 158 }, // 157
        Op::Branch { test: 1, nonzero: 157, zero: 159 }, // 158
        Op::Const { dst: 0, value: 11, next: 160 }, // 159
        Op::Read { dst: 1, address: 0, next: 161 }, // 160
        Op::Const { dst: 0, value: 35, next: 162 }, // 161
        Op::Read { dst: 2, address: 0, next: 163 }, // 162
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 164 }, // 163
        Op::Branch { test: 3, nonzero: 166, zero: 165 }, // 164
        Op::Const { dst: 3, value: 0, next: 266 }, // 165
        Op::Const { dst: 1, value: 1, next: 167 }, // 166
        Op::Const { dst: 0, value: 39, next: 168 }, // 167
        Op::Write { address: 0, value: 1, next: 169 }, // 168
        Op::Const { dst: 1, value: 4, next: 170 }, // 169
        Op::Const { dst: 0, value: 16, next: 171 }, // 170
        Op::Write { address: 0, value: 1, next: 172 }, // 171
        Op::Const { dst: 0, value: 10, next: 173 }, // 172
        Op::Const { dst: 1, value: 1, next: 174 }, // 173
        Op::Const { dst: 2, value: 2, next: 175 }, // 174
        Op::Const { dst: 3, value: price, next: 176 }, // 175
        Op::TransferCompute { recipient: 2, amount: 3, next: 177 }, // 176
        Op::Write { address: 0, value: 1, next: 178 }, // 177
        Op::Read { dst: 1, address: 0, next: 179 }, // 178
        Op::Branch { test: 1, nonzero: 178, zero: 180 }, // 179
        Op::Const { dst: 0, value: 11, next: 181 }, // 180
        Op::Read { dst: 1, address: 0, next: 182 }, // 181
        Op::Const { dst: 0, value: 32, next: 183 }, // 182
        Op::Write { address: 0, value: 1, next: 184 }, // 183
        Op::Const { dst: 1, value: 5, next: 185 }, // 184
        Op::Const { dst: 0, value: 16, next: 186 }, // 185
        Op::Write { address: 0, value: 1, next: 187 }, // 186
        Op::Const { dst: 0, value: 10, next: 188 }, // 187
        Op::Const { dst: 1, value: 1, next: 189 }, // 188
        Op::Const { dst: 2, value: 2, next: 190 }, // 189
        Op::Const { dst: 3, value: price, next: 191 }, // 190
        Op::TransferCompute { recipient: 2, amount: 3, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Branch { test: 1, nonzero: 193, zero: 195 }, // 194
        Op::Const { dst: 0, value: 11, next: 196 }, // 195
        Op::Read { dst: 1, address: 0, next: 197 }, // 196
        Op::Const { dst: 0, value: 32, next: 198 }, // 197
        Op::Read { dst: 2, address: 0, next: 199 }, // 198
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 200 }, // 199
        Op::Const { dst: 0, value: 33, next: 201 }, // 200
        Op::Write { address: 0, value: 3, next: 202 }, // 201
        Op::Const { dst: 0, value: 35, next: 203 }, // 202
        Op::Write { address: 0, value: 1, next: 204 }, // 203
        Op::Const { dst: 1, value: 6, next: 205 }, // 204
        Op::Const { dst: 0, value: 16, next: 206 }, // 205
        Op::Write { address: 0, value: 1, next: 207 }, // 206
        Op::Const { dst: 0, value: 10, next: 208 }, // 207
        Op::Const { dst: 1, value: 1, next: 209 }, // 208
        Op::Const { dst: 2, value: 2, next: 210 }, // 209
        Op::Const { dst: 3, value: price, next: 211 }, // 210
        Op::TransferCompute { recipient: 2, amount: 3, next: 212 }, // 211
        Op::Write { address: 0, value: 1, next: 213 }, // 212
        Op::Read { dst: 1, address: 0, next: 214 }, // 213
        Op::Branch { test: 1, nonzero: 213, zero: 215 }, // 214
        Op::Const { dst: 0, value: 11, next: 216 }, // 215
        Op::Read { dst: 1, address: 0, next: 217 }, // 216
        Op::Const { dst: 0, value: 35, next: 218 }, // 217
        Op::Read { dst: 2, address: 0, next: 219 }, // 218
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 220 }, // 219
        Op::Const { dst: 0, value: 33, next: 221 }, // 220
        Op::Read { dst: 2, address: 0, next: 222 }, // 221
        Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 223 }, // 222
        Op::Const { dst: 0, value: 34, next: 224 }, // 223
        Op::Write { address: 0, value: 3, next: 225 }, // 224
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 226 }, // 225
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 227 }, // 226
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 228 }, // 227
        Op::Const { dst: 0, value: 35, next: 229 }, // 228
        Op::Write { address: 0, value: 1, next: 230 }, // 229
        Op::Const { dst: 1, value: 7, next: 231 }, // 230
        Op::Const { dst: 0, value: 16, next: 232 }, // 231
        Op::Write { address: 0, value: 1, next: 233 }, // 232
        Op::Const { dst: 0, value: 10, next: 234 }, // 233
        Op::Const { dst: 1, value: 1, next: 235 }, // 234
        Op::Const { dst: 2, value: 2, next: 236 }, // 235
        Op::Const { dst: 3, value: price, next: 237 }, // 236
        Op::TransferCompute { recipient: 2, amount: 3, next: 238 }, // 237
        Op::Write { address: 0, value: 1, next: 239 }, // 238
        Op::Read { dst: 1, address: 0, next: 240 }, // 239
        Op::Branch { test: 1, nonzero: 239, zero: 241 }, // 240
        Op::Const { dst: 0, value: 11, next: 242 }, // 241
        Op::Read { dst: 1, address: 0, next: 243 }, // 242
        Op::Const { dst: 0, value: 35, next: 244 }, // 243
        Op::Read { dst: 2, address: 0, next: 245 }, // 244
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 246 }, // 245
        Op::Branch { test: 3, nonzero: 382, zero: 247 }, // 246
        Op::Const { dst: 0, value: 32, next: 248 }, // 247
        Op::Read { dst: 1, address: 0, next: 249 }, // 248
        Op::Const { dst: 0, value: 33, next: 250 }, // 249
        Op::Read { dst: 2, address: 0, next: 251 }, // 250
        Op::Const { dst: 0, value: 34, next: 252 }, // 251
        Op::Read { dst: 3, address: 0, next: 253 }, // 252
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 254 }, // 253
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 255 }, // 254
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 256 }, // 255
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 258 }, // 257
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 259 }, // 258
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 260 }, // 259
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 261 }, // 260
        Op::Const { dst: 0, value: 32, next: 262 }, // 261
        Op::Write { address: 0, value: 1, next: 263 }, // 262
        Op::Const { dst: 0, value: 33, next: 264 }, // 263
        Op::Write { address: 0, value: 2, next: 265 }, // 264
        Op::Const { dst: 3, value: 0, next: 266 }, // 265
        Op::Const { dst: 0, value: 32, next: 267 }, // 266
        Op::Read { dst: 1, address: 0, next: 268 }, // 267
        Op::Const { dst: 0, value: 33, next: 269 }, // 268
        Op::Read { dst: 2, address: 0, next: 270 }, // 269
        Op::Const { dst: 0, value: 34, next: 271 }, // 270
        Op::Read { dst: 3, address: 0, next: 272 }, // 271
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 273 }, // 272
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 274 }, // 273
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 276 }, // 275
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 277 }, // 276
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 278 }, // 277
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 279 }, // 278
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 280 }, // 279
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 281 }, // 280
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 282 }, // 281
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 283 }, // 282
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 284 }, // 283
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 285 }, // 284
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 286 }, // 285
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 287 }, // 286
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 288 }, // 287
        Op::Const { dst: 0, value: 35, next: 289 }, // 288
        Op::Write { address: 0, value: 1, next: 290 }, // 289
        Op::Const { dst: 1, value: 8, next: 291 }, // 290
        Op::Const { dst: 0, value: 16, next: 292 }, // 291
        Op::Write { address: 0, value: 1, next: 293 }, // 292
        Op::Const { dst: 0, value: 10, next: 294 }, // 293
        Op::Const { dst: 1, value: 1, next: 295 }, // 294
        Op::Const { dst: 2, value: 2, next: 296 }, // 295
        Op::Const { dst: 3, value: price, next: 297 }, // 296
        Op::TransferCompute { recipient: 2, amount: 3, next: 298 }, // 297
        Op::Write { address: 0, value: 1, next: 299 }, // 298
        Op::Read { dst: 1, address: 0, next: 300 }, // 299
        Op::Branch { test: 1, nonzero: 299, zero: 301 }, // 300
        Op::Const { dst: 0, value: 11, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 0, value: 35, next: 304 }, // 303
        Op::Read { dst: 2, address: 0, next: 305 }, // 304
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 306 }, // 305
        Op::Branch { test: 3, nonzero: 307, zero: 310 }, // 306
        Op::Const { dst: 0, value: 39, next: 308 }, // 307
        Op::Read { dst: 1, address: 0, next: 309 }, // 308
        Op::Branch { test: 1, nonzero: 382, zero: 166 }, // 309
        Op::Const { dst: 0, value: 32, next: 311 }, // 310
        Op::Read { dst: 1, address: 0, next: 312 }, // 311
        Op::Const { dst: 0, value: 36, next: 313 }, // 312
        Op::Read { dst: 2, address: 0, next: 314 }, // 313
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 315 }, // 314
        Op::Branch { test: 3, nonzero: 328, zero: 316 }, // 315
        Op::Const { dst: 0, value: 33, next: 317 }, // 316
        Op::Read { dst: 1, address: 0, next: 318 }, // 317
        Op::Const { dst: 0, value: 37, next: 319 }, // 318
        Op::Read { dst: 2, address: 0, next: 320 }, // 319
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 321 }, // 320
        Op::Branch { test: 3, nonzero: 328, zero: 322 }, // 321
        Op::Const { dst: 0, value: 34, next: 323 }, // 322
        Op::Read { dst: 1, address: 0, next: 324 }, // 323
        Op::Const { dst: 0, value: 38, next: 325 }, // 324
        Op::Read { dst: 2, address: 0, next: 326 }, // 325
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 327 }, // 326
        Op::Branch { test: 3, nonzero: 328, zero: 386 }, // 327
        Op::Const { dst: 1, value: 1, next: 329 }, // 328
        Op::Const { dst: 0, value: 30, next: 330 }, // 329
        Op::Write { address: 0, value: 1, next: 331 }, // 330
        Op::Const { dst: 0, value: 32, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 36, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 36, next: 336 }, // 335
        Op::Write { address: 0, value: 1, next: 337 }, // 336
        Op::Const { dst: 0, value: 33, next: 338 }, // 337
        Op::Read { dst: 1, address: 0, next: 339 }, // 338
        Op::Const { dst: 0, value: 37, next: 340 }, // 339
        Op::Read { dst: 2, address: 0, next: 341 }, // 340
        Op::Const { dst: 0, value: 37, next: 342 }, // 341
        Op::Write { address: 0, value: 1, next: 343 }, // 342
        Op::Const { dst: 0, value: 34, next: 344 }, // 343
        Op::Read { dst: 1, address: 0, next: 345 }, // 344
        Op::Const { dst: 0, value: 38, next: 346 }, // 345
        Op::Read { dst: 2, address: 0, next: 347 }, // 346
        Op::Const { dst: 0, value: 38, next: 348 }, // 347
        Op::Write { address: 0, value: 1, next: 349 }, // 348
        Op::Const { dst: 0, value: 34, next: 350 }, // 349
        Op::Read { dst: 3, address: 0, next: 351 }, // 350
        Op::Branch { test: 3, nonzero: 366, zero: 352 }, // 351
        Op::Const { dst: 0, value: 32, next: 353 }, // 352
        Op::Read { dst: 1, address: 0, next: 354 }, // 353
        Op::Const { dst: 0, value: 33, next: 355 }, // 354
        Op::Read { dst: 2, address: 0, next: 356 }, // 355
        Op::Const { dst: 0, value: 100, next: 357 }, // 356
        Op::Read { dst: 3, address: 0, next: 358 }, // 357
        Op::Write { address: 0, value: 1, next: 359 }, // 358
        Op::Const { dst: 3, value: 110, next: 360 }, // 359
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 3, nonzero: 362, zero: 386 }, // 361
        Op::Const { dst: 3, value: 1, next: 363 }, // 362
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 364 }, // 363
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 365 }, // 364
        Op::Const { dst: 3, value: 0, next: 357 }, // 365
        Op::Const { dst: 0, value: 32, next: 367 }, // 366
        Op::Read { dst: 1, address: 0, next: 368 }, // 367
        Op::Const { dst: 0, value: 33, next: 369 }, // 368
        Op::Read { dst: 2, address: 0, next: 370 }, // 369
        Op::Const { dst: 0, value: 100, next: 371 }, // 370
        Op::Read { dst: 3, address: 0, next: 372 }, // 371
        Op::Write { address: 0, value: 1, next: 373 }, // 372
        Op::Const { dst: 3, value: 110, next: 374 }, // 373
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 375 }, // 374
        Op::Branch { test: 3, nonzero: 376, zero: 386 }, // 375
        Op::Const { dst: 3, value: 1, next: 377 }, // 376
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 378 }, // 377
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 379 }, // 378
        Op::Const { dst: 3, value: 34, next: 380 }, // 379
        Op::Read { dst: 3, address: 3, next: 381 }, // 380
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 371 }, // 381
        Op::Const { dst: 1, value: 1, next: 383 }, // 382
        Op::Const { dst: 0, value: 41, next: 384 }, // 383
        Op::Write { address: 0, value: 1, next: 385 }, // 384
        Op::Const { dst: 3, value: 0, next: 386 }, // 385
        Op::Const { dst: 0, value: 12, next: 387 }, // 386
        Op::Read { dst: 1, address: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 51, next: 389 }, // 388
        Op::Read { dst: 2, address: 0, next: 390 }, // 389
        Op::Const { dst: 0, value: 100, next: 391 }, // 390
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 392 }, // 391
        Op::Write { address: 0, value: 1, next: 393 }, // 392
        Op::Const { dst: 3, value: 0, next: 394 }, // 393
        Op::Const { dst: 0, value: 51, next: 395 }, // 394
        Op::Read { dst: 1, address: 0, next: 396 }, // 395
        Op::Const { dst: 0, value: 16, next: 397 }, // 396
        Op::Write { address: 0, value: 1, next: 398 }, // 397
        Op::Const { dst: 0, value: 10, next: 399 }, // 398
        Op::Const { dst: 1, value: 2, next: 400 }, // 399
        Op::Write { address: 0, value: 1, next: 401 }, // 400
        Op::Read { dst: 1, address: 0, next: 402 }, // 401
        Op::Branch { test: 1, nonzero: 401, zero: 403 }, // 402
        Op::Const { dst: 0, value: 11, next: 404 }, // 403
        Op::Read { dst: 1, address: 0, next: 405 }, // 404
        Op::Branch { test: 1, nonzero: 406, zero: 52 }, // 405
        Op::Const { dst: 0, value: 12, next: 407 }, // 406
        Op::Read { dst: 1, address: 0, next: 408 }, // 407
        Op::Const { dst: 0, value: 13, next: 409 }, // 408
        Op::Write { address: 0, value: 1, next: 410 }, // 409
        Op::Const { dst: 1, value: 1, next: 411 }, // 410
        Op::Const { dst: 0, value: 14, next: 412 }, // 411
        Op::Write { address: 0, value: 1, next: 413 }, // 412
        Op::Const { dst: 3, value: 0, next: 44 }, // 413
]
