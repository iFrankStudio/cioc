//! R25z initial paid response measurement and self-patched task granularity.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const B:u64=300000;
fn producer(mode:&str,price:i64,width:i64)->Vec<Op>{match mode{
"experience_arbitrary_stage_overlap"=>vec![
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
        Op::Const { dst: 0, value: 34, next: 494 }, // 108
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
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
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
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 464 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 458 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 463
        Op::Const { dst: 0, value: 223, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 2, value: 300, next: 467 }, // 466
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 468 }, // 467
        Op::Branch { test: 3, nonzero: 469, zero: 470 }, // 468
        Op::Const { dst: 1, value: 300, next: 471 }, // 469
        Op::Const { dst: 1, value: 100, next: 471 }, // 470
        Op::Const { dst: 0, value: 224, next: 472 }, // 471
        Op::Write { address: 0, value: 1, next: 473 }, // 472
        Op::Const { dst: 2, value: 3+width, next: 474 }, // 473
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 475 }, // 474
        Op::Const { dst: 0, value: 484, next: 476 }, // 475
        Op::PatchConst { node: 0, value: 2, next: 477 }, // 476
        Op::Const { dst: 0, value: 32, next: 478 }, // 477
        Op::Read { dst: 1, address: 0, next: 479 }, // 478
        Op::Const { dst: 0, value: 33, next: 480 }, // 479
        Op::Read { dst: 2, address: 0, next: 481 }, // 480
        Op::Const { dst: 0, value: 224, next: 482 }, // 481
        Op::Read { dst: 0, address: 0, next: 483 }, // 482
        Op::Write { address: 0, value: 1, next: 484 }, // 483
        Op::Const { dst: 3, value: 0, next: 485 }, // 484
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 486 }, // 485
        Op::Branch { test: 3, nonzero: 487, zero: 493 }, // 486
        Op::Const { dst: 3, value: 1, next: 488 }, // 487
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 489 }, // 488
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 490 }, // 489
        Op::Const { dst: 3, value: 34, next: 491 }, // 490
        Op::Read { dst: 3, address: 3, next: 492 }, // 491
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 483 }, // 492
        Op::Const { dst: 0, value: 10, next: 443 }, // 493
        Op::Const { dst: 0, value: 224, next: 495 }, // 494
        Op::Read { dst: 1, address: 0, next: 496 }, // 495
        Op::Const { dst: 0, value: 223, next: 497 }, // 496
        Op::Write { address: 0, value: 1, next: 498 }, // 497
        Op::Const { dst: 0, value: 46, next: 499 }, // 498
        Op::PatchConst { node: 0, value: 1, next: 500 }, // 499
        Op::Const { dst: 0, value: 145, next: 501 }, // 500
        Op::PatchConst { node: 0, value: 1, next: 141 }, // 501
],
"experience_arbitrary_stage_block"=>vec![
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
        Op::Const { dst: 0, value: 34, next: 494 }, // 108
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
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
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
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 464 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 458 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 463
        Op::Const { dst: 0, value: 223, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 2, value: 300, next: 467 }, // 466
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 468 }, // 467
        Op::Branch { test: 3, nonzero: 469, zero: 470 }, // 468
        Op::Const { dst: 1, value: 300, next: 471 }, // 469
        Op::Const { dst: 1, value: 100, next: 471 }, // 470
        Op::Const { dst: 0, value: 224, next: 472 }, // 471
        Op::Write { address: 0, value: 1, next: 473 }, // 472
        Op::Const { dst: 2, value: (3+width)/2, next: 474 }, // 473
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 475 }, // 474
        Op::Const { dst: 0, value: 484, next: 476 }, // 475
        Op::PatchConst { node: 0, value: 2, next: 502 }, // 476
        Op::Const { dst: 0, value: 32, next: 478 }, // 477
        Op::Read { dst: 1, address: 0, next: 479 }, // 478
        Op::Const { dst: 0, value: 33, next: 480 }, // 479
        Op::Read { dst: 2, address: 0, next: 481 }, // 480
        Op::Const { dst: 0, value: 224, next: 482 }, // 481
        Op::Read { dst: 0, address: 0, next: 483 }, // 482
        Op::Write { address: 0, value: 1, next: 484 }, // 483
        Op::Const { dst: 3, value: 0, next: 485 }, // 484
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 486 }, // 485
        Op::Branch { test: 3, nonzero: 487, zero: 505 }, // 486
        Op::Const { dst: 3, value: 1, next: 488 }, // 487
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 489 }, // 488
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 490 }, // 489
        Op::Const { dst: 3, value: 34, next: 491 }, // 490
        Op::Read { dst: 3, address: 3, next: 492 }, // 491
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 483 }, // 492
        Op::Const { dst: 0, value: 10, next: 443 }, // 493
        Op::Const { dst: 0, value: 224, next: 495 }, // 494
        Op::Read { dst: 1, address: 0, next: 496 }, // 495
        Op::Const { dst: 0, value: 223, next: 497 }, // 496
        Op::Write { address: 0, value: 1, next: 498 }, // 497
        Op::Const { dst: 0, value: 46, next: 499 }, // 498
        Op::PatchConst { node: 0, value: 1, next: 500 }, // 499
        Op::Const { dst: 0, value: 145, next: 501 }, // 500
        Op::PatchConst { node: 0, value: 1, next: 141 }, // 501
        Op::Const { dst: 0, value: 505, next: 503 }, // 502
        Op::Const { dst: 3, value: 506, next: 504 }, // 503
        Op::PatchNext { node: 0, target: 3, next: 477 }, // 504
        Op::Const { dst: 3, value: 0, next: 506 }, // 505
        Op::Const { dst: 3, value: 10, next: 507 }, // 506
        Op::Read { dst: 3, address: 3, next: 508 }, // 507
        Op::Branch { test: 3, nonzero: 509, zero: 509 }, // 508
        Op::Const { dst: 3, value: 226, next: 510 }, // 509
        Op::Write { address: 3, value: 0, next: 511 }, // 510
        Op::Const { dst: 3, value: 227, next: 512 }, // 511
        Op::Write { address: 3, value: 1, next: 513 }, // 512
        Op::Const { dst: 3, value: 228, next: 514 }, // 513
        Op::Write { address: 3, value: 2, next: 515 }, // 514
        Op::Const { dst: 0, value: 10, next: 516 }, // 515
        Op::Read { dst: 3, address: 0, next: 517 }, // 516
        Op::Branch { test: 3, nonzero: 524, zero: 518 }, // 517
        Op::Const { dst: 0, value: 11, next: 519 }, // 518
        Op::Read { dst: 1, address: 0, next: 520 }, // 519
        Op::Const { dst: 0, value: 32, next: 521 }, // 520
        Op::Read { dst: 2, address: 0, next: 522 }, // 521
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 523 }, // 522
        Op::Branch { test: 3, nonzero: 539, zero: 524 }, // 523
        Op::Const { dst: 0, value: 224, next: 525 }, // 524
        Op::Read { dst: 1, address: 0, next: 526 }, // 525
        Op::Const { dst: 2, value: 3+width, next: 527 }, // 526
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 528 }, // 527
        Op::Const { dst: 0, value: 484, next: 529 }, // 528
        Op::PatchConst { node: 0, value: 2, next: 530 }, // 529
        Op::Const { dst: 0, value: 505, next: 531 }, // 530
        Op::Const { dst: 2, value: 493, next: 532 }, // 531
        Op::PatchNext { node: 0, target: 2, next: 533 }, // 532
        Op::Const { dst: 0, value: 226, next: 534 }, // 533
        Op::Read { dst: 0, address: 0, next: 535 }, // 534
        Op::Const { dst: 3, value: 227, next: 536 }, // 535
        Op::Read { dst: 1, address: 3, next: 537 }, // 536
        Op::Const { dst: 3, value: 228, next: 538 }, // 537
        Op::Read { dst: 2, address: 3, next: 487 }, // 538
        Op::Const { dst: 0, value: 10, next: 443 }, // 539
],
"experience_arbitrary_stage_block_adapt_sham"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 540 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 541 }, // 10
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
        Op::Const { dst: 0, value: 34, next: 494 }, // 108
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
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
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
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 464 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 458 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 463
        Op::Const { dst: 0, value: 223, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 2, value: 300, next: 467 }, // 466
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 468 }, // 467
        Op::Branch { test: 3, nonzero: 469, zero: 470 }, // 468
        Op::Const { dst: 1, value: 300, next: 471 }, // 469
        Op::Const { dst: 1, value: 100, next: 471 }, // 470
        Op::Const { dst: 0, value: 224, next: 472 }, // 471
        Op::Write { address: 0, value: 1, next: 473 }, // 472
        Op::Const { dst: 2, value: (3+width)/2, next: 474 }, // 473
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 475 }, // 474
        Op::Const { dst: 0, value: 484, next: 476 }, // 475
        Op::PatchConst { node: 0, value: 2, next: 502 }, // 476
        Op::Const { dst: 0, value: 32, next: 478 }, // 477
        Op::Read { dst: 1, address: 0, next: 479 }, // 478
        Op::Const { dst: 0, value: 33, next: 480 }, // 479
        Op::Read { dst: 2, address: 0, next: 481 }, // 480
        Op::Const { dst: 0, value: 224, next: 482 }, // 481
        Op::Read { dst: 0, address: 0, next: 483 }, // 482
        Op::Write { address: 0, value: 1, next: 484 }, // 483
        Op::Const { dst: 3, value: 0, next: 485 }, // 484
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 486 }, // 485
        Op::Branch { test: 3, nonzero: 487, zero: 505 }, // 486
        Op::Const { dst: 3, value: 1, next: 488 }, // 487
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 489 }, // 488
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 490 }, // 489
        Op::Const { dst: 3, value: 34, next: 491 }, // 490
        Op::Read { dst: 3, address: 3, next: 492 }, // 491
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 483 }, // 492
        Op::Const { dst: 0, value: 10, next: 443 }, // 493
        Op::Const { dst: 0, value: 224, next: 495 }, // 494
        Op::Read { dst: 1, address: 0, next: 496 }, // 495
        Op::Const { dst: 0, value: 223, next: 497 }, // 496
        Op::Write { address: 0, value: 1, next: 498 }, // 497
        Op::Const { dst: 0, value: 46, next: 499 }, // 498
        Op::PatchConst { node: 0, value: 1, next: 500 }, // 499
        Op::Const { dst: 0, value: 145, next: 501 }, // 500
        Op::PatchConst { node: 0, value: 1, next: 141 }, // 501
        Op::Const { dst: 0, value: 505, next: 503 }, // 502
        Op::Const { dst: 3, value: 506, next: 504 }, // 503
        Op::PatchNext { node: 0, target: 3, next: 477 }, // 504
        Op::Const { dst: 3, value: 0, next: 506 }, // 505
        Op::Const { dst: 3, value: 10, next: 507 }, // 506
        Op::Read { dst: 3, address: 3, next: 508 }, // 507
        Op::Branch { test: 3, nonzero: 509, zero: 509 }, // 508
        Op::Const { dst: 3, value: 226, next: 510 }, // 509
        Op::Write { address: 3, value: 0, next: 511 }, // 510
        Op::Const { dst: 3, value: 227, next: 512 }, // 511
        Op::Write { address: 3, value: 1, next: 513 }, // 512
        Op::Const { dst: 3, value: 228, next: 514 }, // 513
        Op::Write { address: 3, value: 2, next: 515 }, // 514
        Op::Const { dst: 0, value: 10, next: 516 }, // 515
        Op::Read { dst: 3, address: 0, next: 517 }, // 516
        Op::Branch { test: 3, nonzero: 524, zero: 518 }, // 517
        Op::Const { dst: 0, value: 11, next: 519 }, // 518
        Op::Read { dst: 1, address: 0, next: 520 }, // 519
        Op::Const { dst: 0, value: 32, next: 521 }, // 520
        Op::Read { dst: 2, address: 0, next: 522 }, // 521
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 523 }, // 522
        Op::Branch { test: 3, nonzero: 539, zero: 524 }, // 523
        Op::Const { dst: 0, value: 224, next: 525 }, // 524
        Op::Read { dst: 1, address: 0, next: 526 }, // 525
        Op::Const { dst: 2, value: 3+width, next: 527 }, // 526
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 528 }, // 527
        Op::Const { dst: 0, value: 484, next: 529 }, // 528
        Op::PatchConst { node: 0, value: 2, next: 530 }, // 529
        Op::Const { dst: 0, value: 505, next: 531 }, // 530
        Op::Const { dst: 2, value: 493, next: 532 }, // 531
        Op::PatchNext { node: 0, target: 2, next: 533 }, // 532
        Op::Const { dst: 0, value: 226, next: 534 }, // 533
        Op::Read { dst: 0, address: 0, next: 535 }, // 534
        Op::Const { dst: 3, value: 227, next: 536 }, // 535
        Op::Read { dst: 1, address: 3, next: 537 }, // 536
        Op::Const { dst: 3, value: 228, next: 538 }, // 537
        Op::Read { dst: 2, address: 3, next: 487 }, // 538
        Op::Const { dst: 0, value: 10, next: 443 }, // 539
        Op::SenseOwnCredits { dst: 2, next: 9 }, // 540
        Op::SenseOwnCredits { dst: 3, next: 542 }, // 541
        Op::Sub { dst: 3, lhs: 2, rhs: 3, next: 543 }, // 542
        Op::Const { dst: 2, value: 128, next: 544 }, // 543
        Op::LessThan { dst: 3, lhs: 3, rhs: 2, next: 545 }, // 544
        Op::Branch { test: 3, nonzero: 546, zero: 548 }, // 545
        Op::Const { dst: 1, value: (3+width)/2, next: 547 }, // 546
        Op::Const { dst: 2, value: 506, next: 550 }, // 547
        Op::Const { dst: 1, value: (3+width)/2, next: 549 }, // 548
        Op::Const { dst: 2, value: 506, next: 550 }, // 549
        Op::Const { dst: 0, value: 473, next: 551 }, // 550
        Op::PatchConst { node: 0, value: 1, next: 552 }, // 551
        Op::Const { dst: 0, value: 503, next: 553 }, // 552
        Op::PatchConst { node: 0, value: 2, next: 11 }, // 553
],
"experience_arbitrary_stage_block_adapt"=>vec![
        Op::Const { dst: 1, value: 0, next: 1 }, // 0
        Op::Const { dst: 0, value: 16, next: 2 }, // 1
        Op::Write { address: 0, value: 1, next: 3 }, // 2
        Op::Const { dst: 0, value: 10, next: 4 }, // 3
        Op::Const { dst: 1, value: 1, next: 5 }, // 4
        Op::Const { dst: 2, value: 2, next: 6 }, // 5
        Op::Const { dst: 3, value: price, next: 7 }, // 6
        Op::TransferCompute { recipient: 2, amount: 3, next: 8 }, // 7
        Op::Write { address: 0, value: 1, next: 540 }, // 8
        Op::Read { dst: 1, address: 0, next: 10 }, // 9
        Op::Branch { test: 1, nonzero: 9, zero: 541 }, // 10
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
        Op::Const { dst: 0, value: 34, next: 494 }, // 108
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
        Op::Branch { test: 2, nonzero: 181, zero: 456 }, // 180
        Op::Const { dst: 0, value: 201, next: 182 }, // 181
        Op::Read { dst: 3, address: 0, next: 183 }, // 182
        Op::Branch { test: 3, nonzero: 184, zero: 456 }, // 183
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 185 }, // 184
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 186 }, // 185
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 187 }, // 186
        Op::Branch { test: 3, nonzero: 456, zero: 459 }, // 187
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
        Op::Branch { test: 3, nonzero: 412, zero: 221 }, // 220
        Op::Const { dst: 3, value: 202, next: 222 }, // 221
        Op::Read { dst: 1, address: 3, next: 223 }, // 222
        Op::Const { dst: 2, value: -2048, next: 224 }, // 223
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 225 }, // 224
        Op::Branch { test: 0, nonzero: 412, zero: 226 }, // 225
        Op::Const { dst: 2, value: 2048, next: 227 }, // 226
        Op::LessThan { dst: 0, lhs: 2, rhs: 1, next: 228 }, // 227
        Op::Branch { test: 0, nonzero: 412, zero: 229 }, // 228
        Op::Const { dst: 0, value: 2, next: 230 }, // 229
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 231 }, // 230
        Op::Const { dst: 0, value: 208, next: 232 }, // 231
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 233 }, // 232
        Op::Branch { test: 0, nonzero: 222, zero: 234 }, // 233
        Op::Const { dst: 0, value: 201, next: 235 }, // 234
        Op::Read { dst: 1, address: 0, next: 236 }, // 235
        Op::Const { dst: 0, value: 205, next: 237 }, // 236
        Op::Read { dst: 2, address: 0, next: 238 }, // 237
        Op::LessThan { dst: 3, lhs: 2, rhs: 1, next: 239 }, // 238
        Op::Branch { test: 3, nonzero: 240, zero: 252 }, // 239
        Op::Const { dst: 0, value: 201, next: 241 }, // 240
        Op::Write { address: 0, value: 2, next: 242 }, // 241
        Op::Const { dst: 0, value: 205, next: 243 }, // 242
        Op::Write { address: 0, value: 1, next: 244 }, // 243
        Op::Const { dst: 0, value: 202, next: 245 }, // 244
        Op::Read { dst: 1, address: 0, next: 246 }, // 245
        Op::Const { dst: 0, value: 206, next: 247 }, // 246
        Op::Read { dst: 2, address: 0, next: 248 }, // 247
        Op::Const { dst: 0, value: 202, next: 249 }, // 248
        Op::Write { address: 0, value: 2, next: 250 }, // 249
        Op::Const { dst: 0, value: 206, next: 251 }, // 250
        Op::Write { address: 0, value: 1, next: 252 }, // 251
        Op::Const { dst: 0, value: 203, next: 253 }, // 252
        Op::Read { dst: 1, address: 0, next: 254 }, // 253
        Op::Const { dst: 0, value: 201, next: 255 }, // 254
        Op::Read { dst: 2, address: 0, next: 256 }, // 255
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 257 }, // 256
        Op::Const { dst: 0, value: 208, next: 258 }, // 257
        Op::Write { address: 0, value: 3, next: 259 }, // 258
        Op::Const { dst: 0, value: 208, next: 260 }, // 259
        Op::Read { dst: 1, address: 0, next: 261 }, // 260
        Op::Const { dst: 0, value: 208, next: 262 }, // 261
        Op::Read { dst: 2, address: 0, next: 263 }, // 262
        Op::Const { dst: 3, value: 0, next: 264 }, // 263
        Op::Add { dst: 3, lhs: 3, rhs: 1, next: 265 }, // 264
        Op::Const { dst: 0, value: 1, next: 266 }, // 265
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 267 }, // 266
        Op::Branch { test: 2, nonzero: 264, zero: 268 }, // 267
        Op::Const { dst: 0, value: 210, next: 269 }, // 268
        Op::Write { address: 0, value: 3, next: 270 }, // 269
        Op::Const { dst: 0, value: 206, next: 271 }, // 270
        Op::Read { dst: 1, address: 0, next: 272 }, // 271
        Op::Const { dst: 0, value: 204, next: 273 }, // 272
        Op::Read { dst: 2, address: 0, next: 274 }, // 273
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 275 }, // 274
        Op::Const { dst: 0, value: 211, next: 276 }, // 275
        Op::Write { address: 0, value: 3, next: 277 }, // 276
        Op::Const { dst: 0, value: 204, next: 278 }, // 277
        Op::Read { dst: 1, address: 0, next: 279 }, // 278
        Op::Const { dst: 0, value: 202, next: 280 }, // 279
        Op::Read { dst: 2, address: 0, next: 281 }, // 280
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 282 }, // 281
        Op::Const { dst: 0, value: 212, next: 283 }, // 282
        Op::Write { address: 0, value: 3, next: 284 }, // 283
        Op::Const { dst: 0, value: 211, next: 285 }, // 284
        Op::Read { dst: 1, address: 0, next: 286 }, // 285
        Op::Const { dst: 0, value: 212, next: 287 }, // 286
        Op::Read { dst: 2, address: 0, next: 288 }, // 287
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 289 }, // 288
        Op::Const { dst: 0, value: 213, next: 290 }, // 289
        Op::Write { address: 0, value: 3, next: 291 }, // 290
        Op::Const { dst: 1, value: 0, next: 292 }, // 291
        Op::Const { dst: 0, value: 219, next: 293 }, // 292
        Op::Write { address: 0, value: 1, next: 294 }, // 293
        Op::Const { dst: 0, value: 213, next: 295 }, // 294
        Op::Read { dst: 1, address: 0, next: 296 }, // 295
        Op::Const { dst: 0, value: 210, next: 297 }, // 296
        Op::Read { dst: 2, address: 0, next: 298 }, // 297
        Op::Const { dst: 0, value: 0, next: 353 }, // 298
        Op::Const { dst: 0, value: 215, next: 300 }, // 299
        Op::Write { address: 0, value: 3, next: 301 }, // 300
        Op::Const { dst: 0, value: 208, next: 302 }, // 301
        Op::Read { dst: 1, address: 0, next: 303 }, // 302
        Op::Const { dst: 2, value: 0, next: 304 }, // 303
        Op::Const { dst: 3, value: 0, next: 305 }, // 304
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 306 }, // 305
        Op::Const { dst: 0, value: 215, next: 307 }, // 306
        Op::Read { dst: 0, address: 0, next: 308 }, // 307
        Op::Add { dst: 2, lhs: 2, rhs: 0, next: 309 }, // 308
        Op::Const { dst: 0, value: 1, next: 310 }, // 309
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 311 }, // 310
        Op::Branch { test: 1, nonzero: 305, zero: 312 }, // 311
        Op::Const { dst: 0, value: 216, next: 313 }, // 312
        Op::Write { address: 0, value: 3, next: 314 }, // 313
        Op::Const { dst: 0, value: 212, next: 315 }, // 314
        Op::Read { dst: 1, address: 0, next: 316 }, // 315
        Op::Const { dst: 0, value: 216, next: 317 }, // 316
        Op::Read { dst: 2, address: 0, next: 318 }, // 317
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 319 }, // 318
        Op::Const { dst: 0, value: 217, next: 320 }, // 319
        Op::Write { address: 0, value: 3, next: 321 }, // 320
        Op::Const { dst: 1, value: 1, next: 322 }, // 321
        Op::Const { dst: 0, value: 219, next: 323 }, // 322
        Op::Write { address: 0, value: 1, next: 324 }, // 323
        Op::Const { dst: 0, value: 217, next: 325 }, // 324
        Op::Read { dst: 1, address: 0, next: 326 }, // 325
        Op::Const { dst: 0, value: 208, next: 327 }, // 326
        Op::Read { dst: 2, address: 0, next: 328 }, // 327
        Op::Const { dst: 0, value: 0, next: 353 }, // 328
        Op::Const { dst: 0, value: 218, next: 330 }, // 329
        Op::Write { address: 0, value: 3, next: 331 }, // 330
        Op::Const { dst: 0, value: 202, next: 332 }, // 331
        Op::Read { dst: 1, address: 0, next: 333 }, // 332
        Op::Const { dst: 0, value: 218, next: 334 }, // 333
        Op::Read { dst: 2, address: 0, next: 335 }, // 334
        Op::Const { dst: 0, value: 201, next: 336 }, // 335
        Op::Read { dst: 3, address: 0, next: 337 }, // 336
        Op::Const { dst: 0, value: 215, next: 338 }, // 337
        Op::Read { dst: 0, address: 0, next: 339 }, // 338
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 340 }, // 339
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 341 }, // 340
        Op::Const { dst: 0, value: 1, next: 342 }, // 341
        Op::Sub { dst: 3, lhs: 3, rhs: 0, next: 343 }, // 342
        Op::Branch { test: 3, nonzero: 337, zero: 344 }, // 343
        Op::Const { dst: 0, value: 32, next: 345 }, // 344
        Op::Write { address: 0, value: 1, next: 346 }, // 345
        Op::Const { dst: 0, value: 33, next: 347 }, // 346
        Op::Write { address: 0, value: 2, next: 348 }, // 347
        Op::Const { dst: 0, value: 215, next: 349 }, // 348
        Op::Read { dst: 1, address: 0, next: 350 }, // 349
        Op::Const { dst: 0, value: 34, next: 351 }, // 350
        Op::Write { address: 0, value: 1, next: 352 }, // 351
        Op::Const { dst: 0, value: 0, next: 423 }, // 352
        Op::Const { dst: 3, value: 1, next: 354 }, // 353
        Op::Sub { dst: 0, lhs: 2, rhs: 3, next: 355 }, // 354
        Op::Branch { test: 0, nonzero: 359, zero: 356 }, // 355
        Op::Const { dst: 3, value: 0, next: 357 }, // 356
        Op::Add { dst: 3, lhs: 1, rhs: 3, next: 358 }, // 357
        Op::Const { dst: 0, value: 0, next: 397 }, // 358
        Op::Const { dst: 3, value: 0, next: 360 }, // 359
        Op::LessThan { dst: 0, lhs: 1, rhs: 3, next: 361 }, // 360
        Op::Branch { test: 0, nonzero: 362, zero: 365 }, // 361
        Op::Sub { dst: 1, lhs: 3, rhs: 1, next: 363 }, // 362
        Op::Const { dst: 3, value: 1, next: 364 }, // 363
        Op::Const { dst: 0, value: 0, next: 366 }, // 364
        Op::Const { dst: 3, value: 0, next: 366 }, // 365
        Op::Const { dst: 0, value: 214, next: 367 }, // 366
        Op::Write { address: 0, value: 3, next: 368 }, // 367
        Op::Const { dst: 3, value: 0, next: 369 }, // 368
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 370 }, // 369
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 371 }, // 370
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 372 }, // 371
        Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 373 }, // 372
        Op::Branch { test: 0, nonzero: 383, zero: 374 }, // 373
        Op::Add { dst: 0, lhs: 2, rhs: 2, next: 375 }, // 374
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 376 }, // 375
        Op::Add { dst: 0, lhs: 0, rhs: 0, next: 377 }, // 376
        Op::Sub { dst: 1, lhs: 1, rhs: 0, next: 378 }, // 377
        Op::Const { dst: 0, value: 8, next: 379 }, // 378
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 380 }, // 379
        Op::Const { dst: 0, value: 257, next: 381 }, // 380
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 382 }, // 381
        Op::Branch { test: 0, nonzero: 369, zero: 412 }, // 382
        Op::LessThan { dst: 0, lhs: 1, rhs: 2, next: 384 }, // 383
        Op::Branch { test: 0, nonzero: 391, zero: 385 }, // 384
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 386 }, // 385
        Op::Const { dst: 0, value: 1, next: 387 }, // 386
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 388 }, // 387
        Op::Const { dst: 0, value: 257, next: 389 }, // 388
        Op::LessThan { dst: 0, lhs: 3, rhs: 0, next: 390 }, // 389
        Op::Branch { test: 0, nonzero: 383, zero: 412 }, // 390
        Op::Branch { test: 1, nonzero: 412, zero: 392 }, // 391
        Op::Const { dst: 0, value: 214, next: 393 }, // 392
        Op::Read { dst: 1, address: 0, next: 394 }, // 393
        Op::Branch { test: 1, nonzero: 395, zero: 397 }, // 394
        Op::Const { dst: 0, value: 0, next: 396 }, // 395
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 397 }, // 396
        Op::Const { dst: 0, value: 219, next: 398 }, // 397
        Op::Read { dst: 1, address: 0, next: 399 }, // 398
        Op::Branch { test: 1, nonzero: 406, zero: 400 }, // 399
        Op::Const { dst: 2, value: -64, next: 401 }, // 400
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 402 }, // 401
        Op::Branch { test: 0, nonzero: 412, zero: 403 }, // 402
        Op::Const { dst: 2, value: 64, next: 404 }, // 403
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 405 }, // 404
        Op::Branch { test: 0, nonzero: 412, zero: 299 }, // 405
        Op::Const { dst: 2, value: -256, next: 407 }, // 406
        Op::LessThan { dst: 0, lhs: 3, rhs: 2, next: 408 }, // 407
        Op::Branch { test: 0, nonzero: 412, zero: 409 }, // 408
        Op::Const { dst: 2, value: 256, next: 410 }, // 409
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 411 }, // 410
        Op::Branch { test: 0, nonzero: 412, zero: 329 }, // 411
        Op::Const { dst: 0, value: 0, next: 413 }, // 412
        Op::Const { dst: 1, value: 1, next: 414 }, // 413
        Op::Const { dst: 0, value: 78, next: 415 }, // 414
        Op::Write { address: 0, value: 1, next: 416 }, // 415
        Op::Const { dst: 1, value: 0, next: 417 }, // 416
        Op::Const { dst: 0, value: 201, next: 418 }, // 417
        Op::Write { address: 0, value: 1, next: 419 }, // 418
        Op::Const { dst: 1, value: 0, next: 420 }, // 419
        Op::Const { dst: 0, value: 203, next: 421 }, // 420
        Op::Write { address: 0, value: 1, next: 422 }, // 421
        Op::Const { dst: 0, value: 0, next: 141 }, // 422
        Op::Const { dst: 1, value: 0, next: 424 }, // 423
        Op::Const { dst: 0, value: 201, next: 425 }, // 424
        Op::Write { address: 0, value: 1, next: 426 }, // 425
        Op::Const { dst: 1, value: 0, next: 427 }, // 426
        Op::Const { dst: 0, value: 203, next: 428 }, // 427
        Op::Write { address: 0, value: 1, next: 429 }, // 428
        Op::Const { dst: 1, value: 1, next: 430 }, // 429
        Op::Const { dst: 0, value: 75, next: 431 }, // 430
        Op::Write { address: 0, value: 1, next: 432 }, // 431
        Op::Const { dst: 1, value: 2, next: 433 }, // 432
        Op::Const { dst: 0, value: 76, next: 434 }, // 433
        Op::Write { address: 0, value: 1, next: 455 }, // 434
        Op::Const { dst: 0, value: 16, next: 436 }, // 435
        Op::Write { address: 0, value: 1, next: 437 }, // 436
        Op::Const { dst: 0, value: 10, next: 438 }, // 437
        Op::Const { dst: 1, value: 1, next: 439 }, // 438
        Op::Const { dst: 2, value: 2, next: 440 }, // 439
        Op::Const { dst: 3, value: price, next: 441 }, // 440
        Op::TransferCompute { recipient: 2, amount: 3, next: 442 }, // 441
        Op::Write { address: 0, value: 1, next: 464 }, // 442
        Op::Read { dst: 1, address: 0, next: 444 }, // 443
        Op::Branch { test: 1, nonzero: 443, zero: 445 }, // 444
        Op::Const { dst: 0, value: 11, next: 446 }, // 445
        Op::Read { dst: 1, address: 0, next: 447 }, // 446
        Op::Const { dst: 0, value: 32, next: 448 }, // 447
        Op::Read { dst: 2, address: 0, next: 449 }, // 448
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 450 }, // 449
        Op::Branch { test: 3, nonzero: 451, zero: 68 }, // 450
        Op::Const { dst: 1, value: 1, next: 452 }, // 451
        Op::Const { dst: 0, value: 74, next: 453 }, // 452
        Op::Write { address: 0, value: 1, next: 454 }, // 453
        Op::Const { dst: 3, value: 0, next: 141 }, // 454
        Op::Const { dst: 1, value: 0, next: 435 }, // 455
        Op::SenseOwnCredits { dst: 1, next: 457 }, // 456
        Op::Const { dst: 0, value: 220, next: 458 }, // 457
        Op::Write { address: 0, value: 1, next: 188 }, // 458
        Op::SenseOwnCredits { dst: 1, next: 460 }, // 459
        Op::Const { dst: 0, value: 220, next: 461 }, // 460
        Op::Read { dst: 2, address: 0, next: 462 }, // 461
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 463 }, // 462
        Op::Branch { test: 3, nonzero: 205, zero: 456 }, // 463
        Op::Const { dst: 0, value: 223, next: 465 }, // 464
        Op::Read { dst: 1, address: 0, next: 466 }, // 465
        Op::Const { dst: 2, value: 300, next: 467 }, // 466
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 468 }, // 467
        Op::Branch { test: 3, nonzero: 469, zero: 470 }, // 468
        Op::Const { dst: 1, value: 300, next: 471 }, // 469
        Op::Const { dst: 1, value: 100, next: 471 }, // 470
        Op::Const { dst: 0, value: 224, next: 472 }, // 471
        Op::Write { address: 0, value: 1, next: 473 }, // 472
        Op::Const { dst: 2, value: (3+width)/2, next: 474 }, // 473
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 475 }, // 474
        Op::Const { dst: 0, value: 484, next: 476 }, // 475
        Op::PatchConst { node: 0, value: 2, next: 502 }, // 476
        Op::Const { dst: 0, value: 32, next: 478 }, // 477
        Op::Read { dst: 1, address: 0, next: 479 }, // 478
        Op::Const { dst: 0, value: 33, next: 480 }, // 479
        Op::Read { dst: 2, address: 0, next: 481 }, // 480
        Op::Const { dst: 0, value: 224, next: 482 }, // 481
        Op::Read { dst: 0, address: 0, next: 483 }, // 482
        Op::Write { address: 0, value: 1, next: 484 }, // 483
        Op::Const { dst: 3, value: 0, next: 485 }, // 484
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 486 }, // 485
        Op::Branch { test: 3, nonzero: 487, zero: 505 }, // 486
        Op::Const { dst: 3, value: 1, next: 488 }, // 487
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 489 }, // 488
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 490 }, // 489
        Op::Const { dst: 3, value: 34, next: 491 }, // 490
        Op::Read { dst: 3, address: 3, next: 492 }, // 491
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 483 }, // 492
        Op::Const { dst: 0, value: 10, next: 443 }, // 493
        Op::Const { dst: 0, value: 224, next: 495 }, // 494
        Op::Read { dst: 1, address: 0, next: 496 }, // 495
        Op::Const { dst: 0, value: 223, next: 497 }, // 496
        Op::Write { address: 0, value: 1, next: 498 }, // 497
        Op::Const { dst: 0, value: 46, next: 499 }, // 498
        Op::PatchConst { node: 0, value: 1, next: 500 }, // 499
        Op::Const { dst: 0, value: 145, next: 501 }, // 500
        Op::PatchConst { node: 0, value: 1, next: 141 }, // 501
        Op::Const { dst: 0, value: 505, next: 503 }, // 502
        Op::Const { dst: 3, value: 506, next: 504 }, // 503
        Op::PatchNext { node: 0, target: 3, next: 477 }, // 504
        Op::Const { dst: 3, value: 0, next: 506 }, // 505
        Op::Const { dst: 3, value: 10, next: 507 }, // 506
        Op::Read { dst: 3, address: 3, next: 508 }, // 507
        Op::Branch { test: 3, nonzero: 509, zero: 509 }, // 508
        Op::Const { dst: 3, value: 226, next: 510 }, // 509
        Op::Write { address: 3, value: 0, next: 511 }, // 510
        Op::Const { dst: 3, value: 227, next: 512 }, // 511
        Op::Write { address: 3, value: 1, next: 513 }, // 512
        Op::Const { dst: 3, value: 228, next: 514 }, // 513
        Op::Write { address: 3, value: 2, next: 515 }, // 514
        Op::Const { dst: 0, value: 10, next: 516 }, // 515
        Op::Read { dst: 3, address: 0, next: 517 }, // 516
        Op::Branch { test: 3, nonzero: 524, zero: 518 }, // 517
        Op::Const { dst: 0, value: 11, next: 519 }, // 518
        Op::Read { dst: 1, address: 0, next: 520 }, // 519
        Op::Const { dst: 0, value: 32, next: 521 }, // 520
        Op::Read { dst: 2, address: 0, next: 522 }, // 521
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 523 }, // 522
        Op::Branch { test: 3, nonzero: 539, zero: 524 }, // 523
        Op::Const { dst: 0, value: 224, next: 525 }, // 524
        Op::Read { dst: 1, address: 0, next: 526 }, // 525
        Op::Const { dst: 2, value: 3+width, next: 527 }, // 526
        Op::Add { dst: 2, lhs: 1, rhs: 2, next: 528 }, // 527
        Op::Const { dst: 0, value: 484, next: 529 }, // 528
        Op::PatchConst { node: 0, value: 2, next: 530 }, // 529
        Op::Const { dst: 0, value: 505, next: 531 }, // 530
        Op::Const { dst: 2, value: 493, next: 532 }, // 531
        Op::PatchNext { node: 0, target: 2, next: 533 }, // 532
        Op::Const { dst: 0, value: 226, next: 534 }, // 533
        Op::Read { dst: 0, address: 0, next: 535 }, // 534
        Op::Const { dst: 3, value: 227, next: 536 }, // 535
        Op::Read { dst: 1, address: 3, next: 537 }, // 536
        Op::Const { dst: 3, value: 228, next: 538 }, // 537
        Op::Read { dst: 2, address: 3, next: 487 }, // 538
        Op::Const { dst: 0, value: 10, next: 443 }, // 539
        Op::SenseOwnCredits { dst: 2, next: 9 }, // 540
        Op::SenseOwnCredits { dst: 3, next: 542 }, // 541
        Op::Sub { dst: 3, lhs: 2, rhs: 3, next: 543 }, // 542
        Op::Const { dst: 2, value: 128, next: 544 }, // 543
        Op::LessThan { dst: 3, lhs: 3, rhs: 2, next: 545 }, // 544
        Op::Branch { test: 3, nonzero: 546, zero: 548 }, // 545
        Op::Const { dst: 1, value: (3+width)/2, next: 547 }, // 546
        Op::Const { dst: 2, value: 506, next: 550 }, // 547
        Op::Const { dst: 1, value: 3+width, next: 549 }, // 548
        Op::Const { dst: 2, value: 493, next: 550 }, // 549
        Op::Const { dst: 0, value: 473, next: 551 }, // 550
        Op::PatchConst { node: 0, value: 1, next: 552 }, // 551
        Op::Const { dst: 0, value: 503, next: 553 }, // 552
        Op::PatchConst { node: 0, value: 2, next: 11 }, // 553
],
_=>unreachable!()
}}
fn buyer(intercept:i64,reward:i64,latency:i64)->Vec<Op>{
    let mut g=vec![
        Op::Const { dst: 0, value: 10, next: 1 }, // 0
        Op::Read { dst: 1, address: 0, next: 2 }, // 1
        Op::Branch { test: 1, nonzero: 3, zero: 1 }, // 2
        Op::Const { dst: 0, value: 16, next: 4 }, // 3
        Op::Read { dst: 2, address: 0, next: 5 }, // 4
        Op::Const { dst: 1, value: intercept, next: 6 }, // 5
        Op::Const { dst: 0, value: 53, next: 46 }, // 6
        Op::Branch { test: 2, nonzero: 8, zero: 12 }, // 7
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 47 }, // 8
        Op::Const { dst: 0, value: 1, next: 10 }, // 9
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 11 }, // 10
        Op::Branch { test: 2, nonzero: 8, zero: 12 }, // 11
        Op::Const { dst: 0, value: 16, next: 60 }, // 12
        Op::Read { dst: 2, address: 0, next: 14 }, // 13
        Op::Const { dst: 0, value: 50, next: 42 }, // 14
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 16 }, // 15
        Op::Branch { test: 2, nonzero: 43, zero: 17 }, // 16
        Op::Const { dst: 3, value: 7, next: 18 }, // 17
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 43 }, // 18
        Op::Const { dst: 0, value: 10, next: 20 }, // 19
        Op::Read { dst: 2, address: 0, next: 21 }, // 20
        Op::Const { dst: 3, value: 1, next: 22 }, // 21
        Op::Sub { dst: 2, lhs: 2, rhs: 3, next: 23 }, // 22
        Op::Branch { test: 2, nonzero: 27, zero: 24 }, // 23
        Op::Const { dst: 0, value: 11, next: 25 }, // 24
        Op::Write { address: 0, value: 1, next: 26 }, // 25
        Op::Const { dst: 3, value: 0, next: 39 }, // 26
        Op::Const { dst: 0, value: 12, next: 28 }, // 27
        Op::Read { dst: 2, address: 0, next: 29 }, // 28
        Op::Sub { dst: 2, lhs: 1, rhs: 2, next: 30 }, // 29
        Op::Branch { test: 2, nonzero: 36, zero: 31 }, // 30
        Op::Const { dst: 2, value: 1, next: 32 }, // 31
        Op::Const { dst: 3, value: reward, next: 33 }, // 32
        Op::TransferCompute { recipient: 2, amount: 3, next: 34 }, // 33
        Op::Const { dst: 1, value: 1, next: 35 }, // 34
        Op::Const { dst: 3, value: 0, next: 37 }, // 35
        Op::Const { dst: 1, value: 0, next: 37 }, // 36
        Op::Const { dst: 0, value: 11, next: 38 }, // 37
        Op::Write { address: 0, value: 1, next: 39 }, // 38
        Op::Const { dst: 0, value: 10, next: 40 }, // 39
        Op::Const { dst: 1, value: 0, next: 41 }, // 40
        Op::Write { address: 0, value: 1, next: 1 }, // 41
        Op::Read { dst: 3, address: 0, next: 15 }, // 42
        Op::Const { dst: 0, value: 52, next: 44 }, // 43
        Op::Read { dst: 3, address: 0, next: 45 }, // 44
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 50 }, // 45
        Op::Read { dst: 3, address: 0, next: 7 }, // 46
        Op::Const { dst: 0, value: 54, next: 48 }, // 47
        Op::Read { dst: 0, address: 0, next: 49 }, // 48
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 9 }, // 49
        Op::Const { dst: 0, value: 55, next: 51 },
        Op::Read { dst: 3, address: 0, next: 52 },
        Op::Branch { test: 3, nonzero: 53, zero: 19 },
        Op::Const { dst: 0, value: 16, next: 54 },
        Op::Read { dst: 2, address: 0, next: 55 },
        Op::Const { dst: 3, value: 9, next: 56 },
        Op::LessThan { dst: 0, lhs: 2, rhs: 3, next: 57 },
        Op::Branch { test: 0, nonzero: 19, zero: 58 },
        Op::Const { dst: 3, value: 11, next: 59 },
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 19 },
        // Exactly 32 total recurrence/padding iterations, seven paid ops per iteration.
        Op::Read { dst: 2, address: 0, next: 61 }, // 60
        Op::Const { dst: 3, value: 32, next: 62 },
        Op::Sub { dst: 2, lhs: 3, rhs: 2, next: 63 },
        Op::Branch { test: 2, nonzero: 64, zero: 71 },
        Op::Const { dst: 0, value: 1, next: 65 },
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 66 },
        Op::Const { dst: 3, value: 0, next: 67 },
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 68 },
        Op::Const { dst: 3, value: 0, next: 69 },
        Op::Add { dst: 3, lhs: 3, rhs: 0, next: 70 },
        Op::Branch { test: 2, nonzero: 64, zero: 71 },
        Op::Const { dst: 0, value: 16, next: 13 }, // 71
    ];if latency==0{g[12]=Op::Const{dst:0,value:16,next:13};}else{g[61]=Op::Const{dst:3,value:latency,next:62};}g
}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
fn state(reg:&str,i:usize,a:i64)->(i64,i64,i64,i64){
    let phase=match reg{"slow"|"alias"=>(i/42)%3,"fast"=>(i/8)%3,"irregular"=>[5,17,23,47,56,73].iter().filter(|&&k|i>=k).count()%3,_=>0};
    match reg{
        "affine"=>(-1,0,a,0),"quadratic"=>(-1,0,a,2),
        "slow"|"fast"|"irregular"|"alias"=>(-1,[0,5,-3][phase],[a,-a,a+1][phase],[0,2,-2][phase]),
        "local"=>(if i>=42{7}else{-1},0,a,0),
        _=>unreachable!()
    }
}
fn target(x:i64,a:i64,b:i64,reg:&str,i:usize)->i64{let(e,d,s,c)=state(reg,i,a);s*x+b+d+c*x*(x-1)/2+(if x==e{7}else{0})+(if reg=="alias"&&i>=42&&x>=9{11}else{0})}

#[derive(Debug)]
struct Row{steps:u64,probes:u64,sales:u64,rejected:u64,correct:usize,peak:usize,producer:u64,buyer:u64,trap:bool,data_peak:usize,diagnostics:u64,rebuilds:u64,bad:u64,distinct:usize,query_service:u64,verify_service:u64,own_steps:u64,skips:u64,permits:u64,blocks:u64,reused:u64,failed:u64,domain_bad:u64,arithmetic:u64,arithmetic_reject:u64,recovery_opportunities:u64,recovery_blocks:u64,density_opportunities:u64,density_blocks:u64,span_opportunities:u64,span_blocks:u64,span_disagree:u64,budget_opportunities:u64,budget_blocks:u64,budget_deficit:u64,cache_hits:u64,cache_misses:u64,cache_deletes:u64,broad_writes:u64,retained_hits:u64,retained_correct:u64,stale_hits:u64,scope_patches:u64,scope_writes:u64,scope_narrow:u64,rollback_events:u64,recovered_refresh:u64,rollback_world:u64,reopen_events:u64,retrials:u64,rerollback:u64,memory_events:u64,memory_expands:u64,memory_constrained:u64,attributions:u64,attribution_match:u64,attribution_mismatch:u64,attribution_blocked:u64,attribution_steps:u64,poll_steps:u64,stage_steps:u64,stage_writes:u64,overlap_steps:u64,stage_count:u64,bank_commits:u64,interrupt_checks:u64,interrupt_aborts:u64,aborted_entries:u64,checkpoints:u64,measured:u64,full_policy:u64,policy_patches:u64}
fn trial(mode:&str,a:i64,b:i64,reg:&str,price:i64,reward:i64,initial:u64,width:i64,horizon:usize,schedule:&str,latency:i64)->Row{
    let mut w=World::with_strict_capacity(128,576,768);
    let p0=producer(mode,price,width);
    w.load(Process::new(1,p0.clone(),initial)).unwrap();
    w.load(Process::new(2,buyer(b,reward,latency),B)).unwrap();
    for k in [10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55]{set(&mut w,k,0)}
    let xs:Vec<i64>=(0..horizon).map(|i|{let i=i as i64;let n=(width-1)/2+1;match schedule{
        "spread"=>4+i%width,"grouped"=>4+i/(horizon as i64/width),"burst"=>4+((i/4*5+i%2)%width),"stride2"=>4+2*(i%n),"stride3"=>4+3*(i%((width-1)/3+1)),
        "reverse"=>3+width-i%width,"reverse2"=>4+2*(n-1-i%n),
        "alternating"=>4+if (i/width)%2==0{i%width}else{width-1-i%width},
        "sparse_burst"=>4+2*((i/3)%n),
        "shift_asc_sparse"=>if i<42{4+i%width}else{4+2*((i-42)%n)},
        "shift_sparse_repeat"=>if i<42{4+2*(i%n)}else{4+2*(((i-42)/3)%n)},
        "shift_reverse_repeat"=>if i<28{3+width-i%width}else if i<56{4+((i-28)/4)%width}else{4+2*((i-56)%n)},_=>unreachable!()
    }}).collect();
    assert!(xs.iter().all(|x|*x>=4&&*x<=31));
    let mut distinct=0;let mut seen=std::collections::BTreeSet::new();for (i,x) in xs.iter().enumerate(){if i>0&&state(reg,i,a)!=state(reg,i-1,a){distinct+=seen.len();seen.clear();}seen.insert(*x);}distinct+=seen.len();
    let(e,d,s,c)=state(reg,0,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,51,xs[0]);
    let(mut steps,mut probes,mut sales,mut rejected,mut correct)=(0_u64,0,0,0,0_usize);
    let(mut diagnostics,mut rebuilds,mut bad)=(0_u64,0_u64,0_u64);let mut trap=false;
    let(mut service,mut query_service,mut verify_service,mut own_steps)=(0_u64,0_u64,0_u64,0_u64);
    let mut request=0_i64;let(mut skips,mut permits,mut blocks)=(0_u64,0_u64,0_u64);
    let(mut reused,mut failed,mut domain_bad)=(0_u64,0_u64,0_u64);
    let(mut arithmetic,mut arithmetic_reject)=(0_u64,0_u64);
    let(mut recovery_opportunities,mut recovery_blocks)=(0_u64,0_u64);
    let(mut density_opportunities,mut density_blocks)=(0_u64,0_u64);let(mut older,mut newer)=(-1_i64,-1_i64);
    let(mut span_opportunities,mut span_blocks,mut span_disagree)=(0_u64,0_u64,0_u64);let(mut prior_balance,mut latest_balance)=(0_i64,0_i64);
    let(mut budget_opportunities,mut budget_blocks,mut budget_deficit)=(0_u64,0_u64,0_u64);let mut budget_state=0_i64;let mut last_budget_block=false;
    let(mut cache_hits,mut cache_misses,mut cache_deletes)=(0_u64,0_u64,0_u64);
    let(mut broad_writes,mut retained_hits,mut retained_correct,mut stale_hits,mut generation)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut write_generation=std::collections::BTreeMap::<i64,u64>::new();
    let(mut scope_patches,mut scope_writes,mut scope_narrow)=(0_u64,0_u64,0_u64);
    let(mut rollback_events,mut recovered_refresh)=(0_u64,0_u64);let mut floor=0_i64;let(mut memory_events,mut memory_expands,mut memory_constrained)=(0_u64,0_u64,0_u64);let mut rolled=false;let mut ever_rolled=false;let mut full=false;let mut after_reopen=false;let(mut reopen_events,mut retrials,mut rerollback)=(0_u64,0_u64,0_u64);
    let(mut attributions,mut attribution_match,mut attribution_mismatch,mut attribution_blocked,mut attribution_steps)=(0_u64,0_u64,0_u64,0_u64,0_u64);
    let(mut poll_steps,mut stage_steps,mut stage_writes,mut overlap_steps,mut stage_count,mut bank_commits)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);let(mut interrupt_checks,mut interrupt_aborts,mut aborted_entries,mut stage_entries)=(0_u64,0_u64,0_u64,0_u64);let mut checkpoints=0_u64;let(mut measured,mut full_policy,mut policy_patches)=(0_u64,0_u64,0_u64);let mut active_bank=100_i64;let mut anchor_accepted=false;
    let mut peak=w.occupied_units();let mut data_peak=w.used_cells();
    while correct<xs.len()&&w.process(1).unwrap().credits>0{
        let pp=w.process(1).unwrap();let bp=w.process(2).unwrap();let(pc,bc,pc0,bc0)=(pp.credits,bp.credits,pp.pc,bp.pc);
        assert!(w.step());steps+=1;assert!(steps<600000);
        let p=w.process(1).unwrap();let q=w.process(2).unwrap();assert!(!q.stopped);
        assert_eq!(w.total_compute_inventory(),Some(initial+B-steps));assert_eq!(w.available_compute_pool(),0);
        peak=peak.max(w.occupied_units());data_peak=data_peak.max(w.used_cells());assert!(peak<=768);
        let ev=w.events().last().unwrap();
        if ev.process==1{own_steps+=1;if [9,10,24,25,62,63,156,157,443,444].contains(&pc0){poll_steps+=1;}if mode.contains("_stage"){if pc0==450{anchor_accepted=p.registers[3]==0;}if (464..494).contains(&pc0)||mode.contains("_block")&&(502..540).contains(&pc0){stage_steps+=1;if w.cell(10)==Some(1){overlap_steps+=1;}if pc0==464{stage_count+=1;stage_entries=0;anchor_accepted=false;}}if pc0==483{if let EventKind::CellWritten{key,value}= &ev.kind {let bank=w.cell(224).unwrap();assert_ne!(bank,active_bank);assert!((bank..=bank+3+width).contains(key));let x=*key-bank;assert_eq!(*value,w.cell(32).unwrap()+w.cell(33).unwrap()*x+w.cell(34).unwrap()*x*(x-1)/2);stage_writes+=1;stage_entries+=1;}else{panic!("missing staged write");}}if mode.contains("_adapt")&&pc0==542{assert!(p.registers[3]>=0);measured=p.registers[3] as u64;}if mode.contains("_adapt")&&pc0==545{assert_eq!(p.registers[3]!=0,measured<128);full_policy=u64::from(mode.ends_with("_adapt")&&measured>=128);}if mode.contains("_adapt")&&(pc0==551||pc0==553){let idx=if pc0==551{473}else{503};let value=if idx==473{if full_policy==1{3+width}else{(3+width)/2}}else if full_policy==1{493}else{506};match p.code.nodes[idx]{Op::Const{value:v,..}=>assert_eq!(v,value),_=>panic!("invalid policy patch")};policy_patches+=1;}if mode.contains("_block")&&pc0==517{assert_eq!(full_policy,0);checkpoints+=1;assert_eq!(stage_entries,((3+width)/2+1) as u64);}if mode.contains("_block")&&pc0==523{assert_eq!(w.cell(10),Some(0));assert_eq!(p.registers[3],w.cell(11).unwrap()-w.cell(32).unwrap());interrupt_checks+=1;if p.pc==539{interrupt_aborts+=1;aborted_entries+=stage_entries;}}if let EventKind::CellWritten{key:223,value}= &ev.kind {assert!(anchor_accepted);assert_eq!(stage_entries,(width+4) as u64);assert_ne!(*value,active_bank);assert_eq!(Some(*value),w.cell(224));active_bank=*value;bank_commits+=1;}}if mode.contains("_attribution")&&pc0>=507{attribution_steps+=1;}if mode.contains("_attribution")&&pc0==523{let x=xs[correct];let prediction=w.cell(36).unwrap_or(0)+w.cell(37).unwrap_or(0)*x+w.cell(38).unwrap_or(0)*x*(x-1)/2;assert_eq!(w.cell(12),Some(target(x,a,b,reg,correct)));assert_eq!(p.registers[3],prediction-w.cell(12).unwrap());attributions+=1;if p.registers[3]==0{attribution_match+=1;}else{attribution_mismatch+=1;if p.pc==169{attribution_blocked+=1;}}}if mode.starts_with("experience_arbitrary_scope")&&pc0==481{full=rolled&&!mode.contains("_memory");}if mode.contains("_memory")&&pc0==if mode.contains("_attribution"){529}else{505}{assert!(w.cell(221).unwrap_or(0)>0&&100+xs[correct]>w.cell(221).unwrap());let v=100+xs[correct];assert_eq!(w.cell(222),Some(v));assert!(v>=floor);if v>floor{memory_expands+=1;}floor=v;memory_events+=1;}if mode.starts_with("experience_arbitrary_scope")&&pc0==497{assert!(w.cell(221).unwrap_or(0)>0&&100+xs[correct]>w.cell(221).unwrap());let v=1;assert_eq!(p.code.nodes[481],Op::Const{dst:3,value:v,next:482});rollback_events+=1;if after_reopen&&!rolled{rerollback+=1;after_reopen=false;}rolled=true;ever_rolled=true;}if mode.contains("_reopen")&&pc0==500{assert!(full&&rolled);let v=if mode.ends_with("_reopen"){0}else{1};assert_eq!(p.code.nodes[481],Op::Const{dst:3,value:v,next:482});reopen_events+=1;rolled=v==1;if !rolled{after_reopen=true;}}if mode.starts_with("experience_arbitrary_scope")&&(pc0==477||pc0==479){let idx=if pc0==477{118}else{132};let proposed=100+(w.cell(205).unwrap()+w.cell(208).unwrap()).min(3+width);let bound=if full{103+width}else{proposed.max(floor)};assert_eq!(w.cell(221),Some(bound));assert!((104..=103+width).contains(&bound));assert_eq!(p.code.nodes[idx],Op::Const{dst:3,value:bound,next:idx+1});scope_patches+=1;if idx==132{if floor>proposed{memory_constrained+=1;}if full{recovered_refresh+=1;}if after_reopen&&!full&&bound<103+width{retrials+=1;}scope_writes+=(bound-103) as u64;if bound<103+width{scope_narrow+=1;}}}let sparse=mode=="experience_arbitrary_lazy"||mode=="experience_arbitrary_retain";if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){generation+=1;}if let EventKind::CellWritten{key,..}= &ev.kind {if *key>=104&&*key<=103+width{write_generation.insert(*key,generation);if !sparse&&(pc0==117||pc0==131){broad_writes+=1;}}}if matches!(p0[pc0],Op::Delete{..}){write_generation.remove(&p.registers[0]);}if ((!sparse&&pc0==48)||(sparse&&pc0==420&&p.registers[1]!=0))&&generation>0&&write_generation.get(&p.registers[0]).copied().unwrap_or(0)<generation{retained_hits+=1;let v=p.registers[1]-if sparse{1000000}else{0};if v==target(xs[correct],a,b,reg,correct){retained_correct+=1;}else{stale_hits+=1;}}if mode=="experience_arbitrary_lazy"||mode=="experience_arbitrary_retain"{let lookup=if mode.ends_with("_lazy"){420}else{420};if pc0==lookup{if p.registers[1]!=0{cache_hits+=1;}else{cache_misses+=1;}}if matches!(p0[pc0],Op::Delete{..}){cache_deletes+=1;}if let EventKind::CellWritten{key,value}= &ev.kind {if *key>=104&&*key<=103+width{assert!(*value>0&&*value<2000000);}}}if mode.starts_with("experience_arbitrary_budget"){if let EventKind::CellWritten{key:221,value}= &ev.kind {match pc0{460=>budget_state-=1,465=>budget_state+=1,473=>budget_state=2,476=>budget_state=0,_=>panic!("unexpected budget write")};assert_eq!(*value,budget_state);}if pc0==470{budget_opportunities+=1;assert_eq!(p.registers[3]!=0,budget_state>0);if budget_state>0{budget_deficit+=1;}let block=p.pc==474;assert!(!(last_budget_block&&block));if block{budget_blocks+=1;}last_budget_block=block;}}if mode.starts_with("experience_arbitrary_span"){if pc0==458{prior_balance=latest_balance;latest_balance=w.cell(220).unwrap();assert_eq!(w.cell(221),Some(prior_balance));}if pc0==470{span_opportunities+=1;assert_eq!(p.registers[2]!=0,p.registers[1]<prior_balance);assert_eq!(p.registers[3]!=0,p.registers[1]<latest_balance);if p.registers[2]!=p.registers[3]{span_disagree+=1;}if p.pc==456{span_blocks+=1;}}}if mode.starts_with("experience_arbitrary_density"){if pc0==203{older=newer;newer=correct as i64;}if pc0==471{density_opportunities+=1;assert_eq!(w.cell(222),Some(correct as i64));assert_eq!(w.cell(221),Some(older));assert_eq!(w.cell(220),Some(newer));assert_eq!(p.registers[3]!=0,correct as i64-older<=4);if p.pc==456{density_blocks+=1;}}}if mode.starts_with("experience_arbitrary_recovery")&&pc0==466{recovery_opportunities+=1;if p.pc==469{recovery_blocks+=1;}}}
        if ev.process==2{
            if bc0==3{service=0;request=w.cell(10).unwrap();}
            if bc0>=3{service+=1;}
            if bc0==41{
                if request==1{if query_service!=0&&latency!=0&&reg!="local"&&reg!="alias"{assert_eq!(service,query_service);}query_service=service;}
                else if w.cell(11)==Some(1){if verify_service!=0&&latency!=0&&reg!="local"&&reg!="alias"{assert_eq!(service,verify_service);}verify_service=service;}
            }
        }
        if ev.process==1&&mode.starts_with("experience"){
            if matches!(&ev.kind,EventKind::CellWritten{key:77,value:1}){arithmetic+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:78,value:1}){arithmetic_reject+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:75,value:1}){permits+=1;diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:74,value:1}){failed+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:76,value:2}){reused+=2;}
        }
        if p.stopped{assert_eq!(ev.process,1);assert!(matches!(&ev.kind,EventKind::Trapped(s) if s=="insufficient process compute"));trap=true;break;}
        if ev.process==1&&matches!(p0[pc0],Op::TransferCompute{..}){if pc0==441{assert_eq!(w.cell(16),Some(0),"holdout must query f(0)");}probes+=1;assert_eq!(pc-p.credits,price as u64+1);assert_eq!(q.credits-bc,price as u64);}
        if ev.process==2&&matches!(q.code.nodes[bc0],Op::TransferCompute{..}){sales+=1;assert_eq!(bc-q.credits,reward as u64+1);assert_eq!(p.credits-pc,reward as u64);}
        if ev.process==2&&matches!(&ev.kind,EventKind::CellWritten{key:11,value:0})&&w.cell(10)==Some(2){rejected+=1;}
        if (mode=="cheap_cool"||mode.starts_with("experience"))&&ev.process==1{
            if mode=="cheap_cool"&&matches!(&ev.kind,EventKind::CellWritten{key:21,value:0}){diagnostics+=1;}
            if matches!(&ev.kind,EventKind::CellWritten{key:30,value:1}){rebuilds+=1;let(_,d,s,c)=state(reg,correct,a);if w.cell(32)!=Some(b+d)||w.cell(33)!=Some(s)||w.cell(34).unwrap_or(0)!=c{bad+=1;}let(b0,d0,c0)=(w.cell(32).unwrap(),w.cell(33).unwrap(),w.cell(34).unwrap_or(0));if (4..=3+width).any(|x|b0+d0*x+c0*x*(x-1)/2!=target(x,a,b,reg,correct)){domain_bad+=1;}}
        }
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:13,..}){assert_eq!(w.cell(11),Some(1));assert_eq!(w.cell(13),Some(target(xs[correct],a,b,reg,correct)));}
        if ev.process==1&&matches!(&ev.kind,EventKind::CellWritten{key:14,value:1}){correct+=1;if correct<xs.len(){set(&mut w,51,xs[correct]);set(&mut w,14,0);let(e,d,s,c)=state(reg,correct,a);set(&mut w,50,e);set(&mut w,52,d);set(&mut w,53,s);set(&mut w,54,c);set(&mut w,55,i64::from(reg=="alias"&&correct>=42));}}
    }
    assert!(sales>=correct as u64&&sales<=correct as u64+1);let mut actual=w.process(1).unwrap().code.nodes.clone();if mode.starts_with("experience_arbitrary_scope"){for idx in [118,132]{match actual[idx]{Op::Const{dst:3,value,next}=>{assert!((104..=103+width).contains(&value));assert_eq!(next,idx+1);},_=>panic!("unexpected patch")};actual[idx]=p0[idx].clone();}}if mode=="experience_arbitrary_scope_rollback"{assert_eq!(actual[481],Op::Const{dst:3,value:i64::from(rolled),next:482});actual[481]=p0[481].clone();}if mode.contains("_stage"){for idx in [46,145,484]{match actual[idx]{Op::Const{value,..}=>{if idx!=484{assert_eq!(value,active_bank);}else{assert!(value==0||value==103+width||value==303+width||mode.contains("_block")&&(value==100+(3+width)/2||value==300+(3+width)/2));}},_=>panic!("invalid patch")};actual[idx]=p0[idx].clone();}}if mode.contains("_block"){match actual[505]{Op::Const{dst:3,value:0,next}=>assert!(next==493||next==506),_=>panic!("invalid trampoline")};actual[505]=p0[505].clone();}if mode.contains("_adapt"){for idx in [473,503]{let value=if idx==473{if full_policy==1{3+width}else{(3+width)/2}}else if full_policy==1{493}else{506};match actual[idx]{Op::Const{value:v,..}=>assert_eq!(v,value),_=>panic!("invalid policy")};actual[idx]=p0[idx].clone();}}assert_eq!(actual,p0);
    Row{steps,probes,sales,rejected,correct,peak,producer:w.process(1).unwrap().credits,buyer:w.process(2).unwrap().credits,trap,data_peak,diagnostics,rebuilds,bad,distinct,query_service,verify_service,own_steps,skips,permits,blocks,reused,failed,domain_bad,arithmetic,arithmetic_reject,recovery_opportunities,recovery_blocks,density_opportunities,density_blocks,span_opportunities,span_blocks,span_disagree,budget_opportunities,budget_blocks,budget_deficit,cache_hits,cache_misses,cache_deletes,broad_writes,retained_hits,retained_correct,stale_hits,scope_patches,scope_writes,scope_narrow,rollback_events,recovered_refresh,rollback_world:u64::from(ever_rolled),reopen_events,retrials,rerollback,memory_events,memory_expands,memory_constrained,attributions,attribution_match,attribution_mismatch,attribution_blocked,attribution_steps,poll_steps,stage_steps,stage_writes,overlap_steps,stage_count,bank_commits,interrupt_checks,interrupt_aborts,aborted_entries,checkpoints,measured,full_policy,policy_patches}
}




#[test]
fn c38_r25z_native_calibration(){
    for latency in [0,32,48]{for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast","irregular","local","alias"]{
            for width in [7,28]{for price in [6,100]{
                for schedule in ["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst","shift_asc_sparse","shift_sparse_repeat","shift_reverse_repeat"]{let horizon=84;let reward=480;let initial=100000;
                    for mode in ["experience_arbitrary_stage_overlap","experience_arbitrary_stage_block","experience_arbitrary_stage_block_adapt_sham","experience_arbitrary_stage_block_adapt"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon,schedule,latency);
                        assert_eq!(r.correct,horizon);
                        if latency!=0&&reg!="local"&&reg!="alias"{assert_eq!(r.query_service,258+7*(latency as u64-32));assert_eq!(r.verify_service,266+7*(latency as u64-32));}
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if mode.starts_with("experience"){assert!(r.rebuilds+r.failed<=r.diagnostics);assert_eq!(r.probes,2+r.rejected+r.diagnostics*(if mode=="experience_refresh"{3}else{1}));}
                        if mode=="experience_refresh"{assert_eq!(r.reused,0);}
                        if mode!="experience_refresh"&&mode.starts_with("experience"){assert_eq!(r.reused,2*r.diagnostics);}
                        if mode.starts_with("experience_arbitrary"){assert_eq!(r.arithmetic,r.arithmetic_reject+r.diagnostics);}
                        if mode.starts_with("experience_arbitrary_recovery"){assert_eq!(r.recovery_opportunities,r.arithmetic+r.recovery_blocks);}
                        if mode.starts_with("experience_arbitrary_density"){assert_eq!(r.density_opportunities,r.arithmetic+r.density_blocks);}
                        if mode.starts_with("experience_arbitrary_span"){assert_eq!(r.span_opportunities,r.arithmetic+r.span_blocks);}
                        if mode.starts_with("experience_arbitrary_budget"){assert_eq!(r.budget_opportunities,r.arithmetic+r.budget_blocks);}
                        if mode=="experience_arbitrary_lazy"||mode=="experience_arbitrary_retain"{assert_eq!(r.cache_hits+r.cache_misses,horizon as u64);assert_eq!(r.cache_deletes,if mode.ends_with("_lazy"){width as u64*r.rebuilds}else{0});}
                        if mode=="experience_arbitrary_gate"||mode=="experience_arbitrary_partial"{assert_eq!(r.broad_writes,(if mode.ends_with("_partial"){(width+1)/2}else{width}) as u64*r.rebuilds);}
                        if mode.starts_with("experience_arbitrary_scope"){assert_eq!(r.scope_patches,2*r.rebuilds);assert_eq!(r.scope_writes,r.broad_writes);if mode.contains("_reopen"){assert_eq!(r.reopen_events,r.recovered_refresh);if mode.ends_with("_sham"){assert_eq!(r.retrials,0);assert_eq!(r.rerollback,0);}}}
                        if mode.contains("_attribution"){assert_eq!(r.attributions,r.attribution_match+r.attribution_mismatch);assert_eq!(r.attributions,r.memory_events+r.attribution_blocked);if mode.ends_with("_sham"){assert_eq!(r.attribution_blocked,0);}else{assert_eq!(r.attribution_blocked,r.attribution_mismatch);}}assert!(r.memory_expands<=r.memory_events);assert_eq!(r.retained_hits,r.retained_correct+r.stale_hits);
                        if reg=="affine"&&mode.starts_with("experience"){assert_eq!(r.probes,2);assert_eq!(r.diagnostics,0);}
                        if mode.contains("_stage"){assert_eq!(r.stage_count,r.diagnostics);assert_eq!(r.stage_writes,(width+4) as u64*(r.diagnostics-r.interrupt_aborts)+r.aborted_entries);if mode.ends_with("_sham")&&!mode.contains("_adapt"){assert_eq!(r.interrupt_aborts,0);}assert!(r.interrupt_aborts<=r.failed);if mode.contains("_block"){assert_eq!(r.checkpoints,r.diagnostics*(1-r.full_policy));if mode.contains("_adapt"){assert_eq!(r.policy_patches,2);assert_eq!(r.full_policy,u64::from(mode.ends_with("_adapt")&&r.measured>=128));}}assert_eq!(r.bank_commits,r.rebuilds);if mode.ends_with("_serial"){assert_eq!(r.overlap_steps,0);}}
                        println!("latency={latency} a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}
        }
    }
}
}
