[
        Op::SenseOwnCredits { dst: 1, next: 1 }, // 0
        Op::Const { dst: 2, value: 450+2*price, next: 2 }, // 1
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 3 }, // 2
        Op::Branch { test: 3, nonzero: 15, zero: 102 }, // 3
        Op::SenseOwnCredits { dst: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 450+2*price, next: 6 }, // 5
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 7 }, // 6
        Op::Branch { test: 3, nonzero: 15, zero: 8 }, // 7
        Op::Const { dst: 0, value: 203, next: 9 }, // 8
        Op::Delete { address: 0, next: 10 }, // 9
        Op::Const { dst: 3, value: 210, next: 11 }, // 10
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 12 }, // 11
        Op::Branch { test: 3, nonzero: 13, zero: 102 }, // 12
        Op::Const { dst: 3, value: 1, next: 14 }, // 13
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 9 }, // 14
        Op::Const { dst: 0, value: 51, next: 16 }, // 15
        Op::Read { dst: 2, address: 0, next: 17 }, // 16
        Op::Const { dst: 0, value: 200, next: 18 }, // 17
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 19 }, // 18
        Op::Read { dst: 1, address: 0, next: 20 }, // 19
        Op::Branch { test: 1, nonzero: 21, zero: 27 }, // 20
        Op::Const { dst: 0, value: 51, next: 22 }, // 21
        Op::Read { dst: 2, address: 0, next: 23 }, // 22
        Op::Const { dst: 0, value: 100, next: 24 }, // 23
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 25 }, // 24
        Op::Read { dst: 1, address: 0, next: 26 }, // 25
        Op::Const { dst: 3, value: 0, next: 57 }, // 26
        Op::Const { dst: 0, value: 51, next: 28 }, // 27
        Op::Read { dst: 1, address: 0, next: 29 }, // 28
        Op::Const { dst: 0, value: 16, next: 30 }, // 29
        Op::Write { address: 0, value: 1, next: 31 }, // 30
        Op::Const { dst: 0, value: 10, next: 32 }, // 31
        Op::Const { dst: 1, value: 1, next: 33 }, // 32
        Op::Const { dst: 2, value: 2, next: 34 }, // 33
        Op::Const { dst: 3, value: price, next: 35 }, // 34
        Op::TransferCompute { recipient: 2, amount: 3, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Read { dst: 1, address: 0, next: 38 }, // 37
        Op::Branch { test: 1, nonzero: 37, zero: 39 }, // 38
        Op::Const { dst: 0, value: 11, next: 40 }, // 39
        Op::Read { dst: 1, address: 0, next: 41 }, // 40
        Op::Const { dst: 3, value: 0, next: 42 }, // 41
        Op::Const { dst: 0, value: 51, next: 43 }, // 42
        Op::Read { dst: 2, address: 0, next: 44 }, // 43
        Op::Const { dst: 0, value: 100, next: 45 }, // 44
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 46 }, // 45
        Op::Write { address: 0, value: 1, next: 47 }, // 46
        Op::Const { dst: 0, value: 12, next: 48 }, // 47
        Op::Write { address: 0, value: 1, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Const { dst: 1, value: 1, next: 54 }, // 53
        Op::Write { address: 0, value: 1, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Read { dst: 1, address: 0, next: 57 }, // 56
        Op::Const { dst: 0, value: 12, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Const { dst: 3, value: 0, next: 82 }, // 59
        Op::Const { dst: 0, value: 51, next: 61 }, // 60
        Op::Read { dst: 1, address: 0, next: 62 }, // 61
        Op::Const { dst: 0, value: 16, next: 63 }, // 62
        Op::Write { address: 0, value: 1, next: 64 }, // 63
        Op::Const { dst: 0, value: 10, next: 65 }, // 64
        Op::Const { dst: 1, value: 1, next: 66 }, // 65
        Op::Const { dst: 2, value: 2, next: 67 }, // 66
        Op::Const { dst: 3, value: price, next: 68 }, // 67
        Op::TransferCompute { recipient: 2, amount: 3, next: 69 }, // 68
        Op::Write { address: 0, value: 1, next: 70 }, // 69
        Op::Read { dst: 1, address: 0, next: 71 }, // 70
        Op::Branch { test: 1, nonzero: 70, zero: 72 }, // 71
        Op::Const { dst: 0, value: 11, next: 73 }, // 72
        Op::Read { dst: 1, address: 0, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 2, address: 0, next: 79 }, // 78
        Op::Write { address: 0, value: 1, next: 80 }, // 79
        Op::Const { dst: 0, value: 12, next: 81 }, // 80
        Op::Write { address: 0, value: 1, next: 82 }, // 81
        Op::Const { dst: 0, value: 51, next: 83 }, // 82
        Op::Read { dst: 1, address: 0, next: 84 }, // 83
        Op::Const { dst: 0, value: 16, next: 85 }, // 84
        Op::Write { address: 0, value: 1, next: 86 }, // 85
        Op::Const { dst: 0, value: 10, next: 87 }, // 86
        Op::Const { dst: 1, value: 2, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Read { dst: 1, address: 0, next: 90 }, // 89
        Op::Branch { test: 1, nonzero: 89, zero: 91 }, // 90
        Op::Const { dst: 0, value: 11, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Branch { test: 1, nonzero: 94, zero: 60 }, // 93
        Op::Const { dst: 0, value: 12, next: 95 }, // 94
        Op::Read { dst: 1, address: 0, next: 96 }, // 95
        Op::Const { dst: 0, value: 13, next: 97 }, // 96
        Op::Write { address: 0, value: 1, next: 98 }, // 97
        Op::Const { dst: 1, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 14, next: 100 }, // 99
        Op::Write { address: 0, value: 1, next: 101 }, // 100
        Op::Const { dst: 3, value: 0, next: 4 }, // 101
        Op::Const { dst: 1, value: 0, next: 103 }, // 102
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
        Op::Const { dst: 0, value: 15, next: 116 }, // 115
        Op::Write { address: 0, value: 1, next: 117 }, // 116
        Op::Const { dst: 1, value: 1, next: 118 }, // 117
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
        Op::Const { dst: 0, value: 15, next: 131 }, // 130
        Op::Read { dst: 2, address: 0, next: 132 }, // 131
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 133 }, // 132
        Op::Const { dst: 0, value: 15, next: 134 }, // 133
        Op::Read { dst: 1, address: 0, next: 135 }, // 134
        Op::Const { dst: 0, value: 100, next: 136 }, // 135
        Op::Write { address: 0, value: 1, next: 137 }, // 136
        Op::Const { dst: 3, value: 110, next: 138 }, // 137
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 139 }, // 138
        Op::Branch { test: 3, nonzero: 140, zero: 301 }, // 139
        Op::Const { dst: 3, value: 1, next: 141 }, // 140
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 142 }, // 141
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 136 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 147 }, // 146
        Op::Read { dst: 1, address: 0, next: 148 }, // 147
        Op::Const { dst: 0, value: 24, next: 149 }, // 148
        Op::Read { dst: 3, address: 0, next: 150 }, // 149
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 151 }, // 150
        Op::Const { dst: 0, value: 51, next: 152 }, // 151
        Op::Read { dst: 2, address: 0, next: 153 }, // 152
        Op::Const { dst: 0, value: 200, next: 154 }, // 153
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 155 }, // 154
        Op::Read { dst: 2, address: 0, next: 156 }, // 155
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 157 }, // 156
        Op::Const { dst: 0, value: 12, next: 158 }, // 157
        Op::Write { address: 0, value: 1, next: 159 }, // 158
        Op::Const { dst: 3, value: 0, next: 281 }, // 159
        Op::Const { dst: 0, value: 51, next: 161 }, // 160
        Op::Read { dst: 1, address: 0, next: 162 }, // 161
        Op::Const { dst: 0, value: 16, next: 163 }, // 162
        Op::Write { address: 0, value: 1, next: 164 }, // 163
        Op::Const { dst: 0, value: 10, next: 165 }, // 164
        Op::Const { dst: 1, value: 1, next: 166 }, // 165
        Op::Const { dst: 2, value: 2, next: 167 }, // 166
        Op::Const { dst: 3, value: price, next: 168 }, // 167
        Op::TransferCompute { recipient: 2, amount: 3, next: 169 }, // 168
        Op::Write { address: 0, value: 1, next: 170 }, // 169
        Op::Read { dst: 1, address: 0, next: 171 }, // 170
        Op::Branch { test: 1, nonzero: 170, zero: 172 }, // 171
        Op::Const { dst: 0, value: 11, next: 173 }, // 172
        Op::Read { dst: 1, address: 0, next: 174 }, // 173
        Op::Const { dst: 0, value: 12, next: 175 }, // 174
        Op::Write { address: 0, value: 1, next: 176 }, // 175
        Op::Const { dst: 0, value: 51, next: 177 }, // 176
        Op::Read { dst: 2, address: 0, next: 178 }, // 177
        Op::Const { dst: 0, value: 100, next: 179 }, // 178
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 180 }, // 179
        Op::Read { dst: 1, address: 0, next: 181 }, // 180
        Op::Const { dst: 0, value: 24, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 184 }, // 183
        Op::Const { dst: 0, value: 12, next: 185 }, // 184
        Op::Read { dst: 2, address: 0, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 187 }, // 186
        Op::Const { dst: 0, value: 22, next: 188 }, // 187
        Op::Write { address: 0, value: 3, next: 189 }, // 188
        Op::Branch { test: 3, nonzero: 331, zero: 264 }, // 189
        Op::Const { dst: 1, value: 0, next: 191 }, // 190
        Op::Const { dst: 0, value: 21, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Const { dst: 1, value: 0, next: 194 }, // 193
        Op::Const { dst: 0, value: 26, next: 195 }, // 194
        Op::Write { address: 0, value: 1, next: 196 }, // 195
        Op::Const { dst: 1, value: 0, next: 197 }, // 196
        Op::Const { dst: 0, value: 27, next: 198 }, // 197
        Op::Write { address: 0, value: 1, next: 199 }, // 198
        Op::Const { dst: 0, value: 28, next: 200 }, // 199
        Op::Write { address: 0, value: 1, next: 201 }, // 200
        Op::Const { dst: 0, value: 26, next: 202 }, // 201
        Op::Read { dst: 1, address: 0, next: 203 }, // 202
        Op::Const { dst: 0, value: 16, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 0, value: 10, next: 206 }, // 205
        Op::Const { dst: 1, value: 1, next: 207 }, // 206
        Op::Const { dst: 2, value: 2, next: 208 }, // 207
        Op::Const { dst: 3, value: price, next: 209 }, // 208
        Op::TransferCompute { recipient: 2, amount: 3, next: 210 }, // 209
        Op::Write { address: 0, value: 1, next: 211 }, // 210
        Op::Read { dst: 1, address: 0, next: 212 }, // 211
        Op::Branch { test: 1, nonzero: 211, zero: 213 }, // 212
        Op::Const { dst: 0, value: 11, next: 214 }, // 213
        Op::Read { dst: 1, address: 0, next: 215 }, // 214
        Op::Const { dst: 0, value: 26, next: 216 }, // 215
        Op::Read { dst: 2, address: 0, next: 217 }, // 216
        Op::Const { dst: 0, value: 100, next: 218 }, // 217
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 219 }, // 218
        Op::Read { dst: 2, address: 0, next: 220 }, // 219
        Op::Const { dst: 0, value: 24, next: 221 }, // 220
        Op::Read { dst: 3, address: 0, next: 222 }, // 221
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 223 }, // 222
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 224 }, // 223
        Op::Const { dst: 0, value: 22, next: 225 }, // 224
        Op::Read { dst: 2, address: 0, next: 226 }, // 225
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 227 }, // 226
        Op::Branch { test: 3, nonzero: 237, zero: 228 }, // 227
        Op::Const { dst: 0, value: 27, next: 229 }, // 228
        Op::Read { dst: 1, address: 0, next: 230 }, // 229
        Op::Const { dst: 3, value: 1, next: 231 }, // 230
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 232 }, // 231
        Op::Const { dst: 0, value: 27, next: 233 }, // 232
        Op::Write { address: 0, value: 1, next: 234 }, // 233
        Op::Const { dst: 3, value: 2, next: 235 }, // 234
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 236 }, // 235
        Op::Branch { test: 3, nonzero: 237, zero: 257 }, // 236
        Op::Const { dst: 0, value: 28, next: 238 }, // 237
        Op::Read { dst: 1, address: 0, next: 239 }, // 238
        Op::Const { dst: 3, value: 1, next: 240 }, // 239
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 241 }, // 240
        Op::Const { dst: 0, value: 28, next: 242 }, // 241
        Op::Write { address: 0, value: 1, next: 243 }, // 242
        Op::Const { dst: 3, value: 3, next: 244 }, // 243
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 245 }, // 244
        Op::Branch { test: 3, nonzero: 246, zero: 264 }, // 245
        Op::Const { dst: 0, value: 26, next: 247 }, // 246
        Op::Read { dst: 1, address: 0, next: 248 }, // 247
        Op::Const { dst: 3, value: 1, next: 249 }, // 248
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 250 }, // 249
        Op::Const { dst: 3, value: 3, next: 251 }, // 250
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 252 }, // 251
        Op::Branch { test: 3, nonzero: 254, zero: 253 }, // 252
        Op::Const { dst: 1, value: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 26, next: 255 }, // 254
        Op::Write { address: 0, value: 1, next: 256 }, // 255
        Op::Const { dst: 3, value: 0, next: 201 }, // 256
        Op::Const { dst: 0, value: 24, next: 258 }, // 257
        Op::Read { dst: 1, address: 0, next: 259 }, // 258
        Op::Const { dst: 0, value: 22, next: 260 }, // 259
        Op::Read { dst: 2, address: 0, next: 261 }, // 260
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 262 }, // 261
        Op::Const { dst: 0, value: 24, next: 263 }, // 262
        Op::Write { address: 0, value: 3, next: 264 }, // 263
        Op::Const { dst: 0, value: 51, next: 265 }, // 264
        Op::Read { dst: 2, address: 0, next: 266 }, // 265
        Op::Const { dst: 0, value: 100, next: 267 }, // 266
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 268 }, // 267
        Op::Read { dst: 1, address: 0, next: 269 }, // 268
        Op::Const { dst: 0, value: 24, next: 270 }, // 269
        Op::Read { dst: 3, address: 0, next: 271 }, // 270
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 272 }, // 271
        Op::Const { dst: 0, value: 12, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 275 }, // 274
        Op::Const { dst: 0, value: 51, next: 276 }, // 275
        Op::Read { dst: 2, address: 0, next: 277 }, // 276
        Op::Const { dst: 0, value: 200, next: 278 }, // 277
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 279 }, // 278
        Op::Write { address: 0, value: 3, next: 280 }, // 279
        Op::Const { dst: 3, value: 0, next: 327 }, // 280
        Op::Const { dst: 0, value: 51, next: 282 }, // 281
        Op::Read { dst: 1, address: 0, next: 283 }, // 282
        Op::Const { dst: 0, value: 16, next: 284 }, // 283
        Op::Write { address: 0, value: 1, next: 285 }, // 284
        Op::Const { dst: 0, value: 10, next: 286 }, // 285
        Op::Const { dst: 1, value: 2, next: 287 }, // 286
        Op::Write { address: 0, value: 1, next: 288 }, // 287
        Op::Read { dst: 1, address: 0, next: 289 }, // 288
        Op::Branch { test: 1, nonzero: 288, zero: 290 }, // 289
        Op::Const { dst: 0, value: 11, next: 291 }, // 290
        Op::Read { dst: 1, address: 0, next: 292 }, // 291
        Op::Branch { test: 1, nonzero: 293, zero: 160 }, // 292
        Op::Const { dst: 0, value: 12, next: 294 }, // 293
        Op::Read { dst: 1, address: 0, next: 295 }, // 294
        Op::Const { dst: 0, value: 13, next: 296 }, // 295
        Op::Write { address: 0, value: 1, next: 297 }, // 296
        Op::Const { dst: 1, value: 1, next: 298 }, // 297
        Op::Const { dst: 0, value: 14, next: 299 }, // 298
        Op::Write { address: 0, value: 1, next: 300 }, // 299
        Op::Const { dst: 3, value: 0, next: 301 }, // 300
        Op::Const { dst: 0, value: 29, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Branch { test: 1, nonzero: 312, zero: 304 }, // 303
        Op::Const { dst: 0, value: 51, next: 305 }, // 304
        Op::Read { dst: 2, address: 0, next: 306 }, // 305
        Op::Const { dst: 0, value: 100, next: 307 }, // 306
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 308 }, // 307
        Op::Read { dst: 1, address: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 12, next: 310 }, // 309
        Op::Write { address: 0, value: 1, next: 311 }, // 310
        Op::Const { dst: 3, value: 0, next: 281 }, // 311
        Op::Const { dst: 0, value: 51, next: 313 }, // 312
        Op::Read { dst: 2, address: 0, next: 314 }, // 313
        Op::Const { dst: 0, value: 100, next: 315 }, // 314
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 316 }, // 315
        Op::Read { dst: 1, address: 0, next: 317 }, // 316
        Op::Const { dst: 0, value: 24, next: 318 }, // 317
        Op::Read { dst: 3, address: 0, next: 319 }, // 318
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 320 }, // 319
        Op::Const { dst: 0, value: 200, next: 321 }, // 320
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 322 }, // 321
        Op::Read { dst: 2, address: 0, next: 323 }, // 322
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 324 }, // 323
        Op::Const { dst: 0, value: 12, next: 325 }, // 324
        Op::Write { address: 0, value: 1, next: 326 }, // 325
        Op::Const { dst: 3, value: 0, next: 281 }, // 326
        Op::Const { dst: 1, value: 1, next: 328 }, // 327
        Op::Const { dst: 0, value: 29, next: 329 }, // 328
        Op::Write { address: 0, value: 1, next: 330 }, // 329
        Op::Const { dst: 3, value: 0, next: 281 }, // 330
        Op::SenseOwnCredits { dst: 1, next: 332 }, // 331
        Op::Const { dst: 2, value: 220+3*price, next: 333 }, // 332
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 334 }, // 333
        Op::Branch { test: 3, nonzero: 264, zero: 190 }, // 334
]
