//! C39-R22b: same-PID recognition evidence memory across task epochs.
use cl0_world::{EventKind,Intervention,Op,Process,World};
const CREDIT:u64=64_000_000;
fn actor()->Vec<Op>{vec![
Op::Const { dst: 3, value: 0, next: 496 },
Op::Const { dst: 3, value: 10, next: 2 },
Op::Write { address: 3, value: 0, next: 346 },
Op::Const { dst: 3, value: 52, next: 4 },
Op::Read { dst: 0, address: 3, next: 5 },
Op::Branch { test: 0, nonzero: 322, zero: 226 },
Op::Const { dst: 0, value: 100, next: 7 },
Op::Const { dst: 3, value: 20, next: 8 },
Op::Write { address: 3, value: 0, next: 9 },
Op::Const { dst: 0, value: 70, next: 10 },
Op::Const { dst: 3, value: 29, next: 11 },
Op::Write { address: 3, value: 0, next: 12 },
Op::Const { dst: 3, value: 0, next: 20 },
Op::Const { dst: 0, value: 110, next: 14 },
Op::Const { dst: 3, value: 20, next: 15 },
Op::Write { address: 3, value: 0, next: 16 },
Op::Const { dst: 0, value: 80, next: 17 },
Op::Const { dst: 3, value: 29, next: 18 },
Op::Write { address: 3, value: 0, next: 19 },
Op::Const { dst: 3, value: 0, next: 20 },
Op::Const { dst: 0, value: 1, next: 21 },
Op::Const { dst: 3, value: 24, next: 22 },
Op::Write { address: 3, value: 0, next: 23 },
Op::Const { dst: 0, value: 0, next: 24 },
Op::Const { dst: 3, value: 23, next: 25 },
Op::Write { address: 3, value: 0, next: 26 },
Op::Const { dst: 3, value: 0, next: 42 },
Op::Const { dst: 0, value: 100, next: 28 },
Op::Const { dst: 3, value: 20, next: 29 },
Op::Write { address: 3, value: 0, next: 30 },
Op::Const { dst: 3, value: 0, next: 35 },
Op::Const { dst: 0, value: 110, next: 32 },
Op::Const { dst: 3, value: 20, next: 33 },
Op::Write { address: 3, value: 0, next: 34 },
Op::Const { dst: 3, value: 0, next: 35 },
Op::Const { dst: 0, value: 0, next: 36 },
Op::Const { dst: 3, value: 24, next: 37 },
Op::Write { address: 3, value: 0, next: 38 },
Op::Const { dst: 3, value: 10, next: 39 },
Op::Read { dst: 0, address: 3, next: 40 },
Op::Const { dst: 3, value: 23, next: 41 },
Op::Write { address: 3, value: 0, next: 42 },
Op::Const { dst: 3, value: 20, next: 43 },
Op::Read { dst: 0, address: 3, next: 44 },
Op::Const { dst: 1, value: 1, next: 45 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 46 },
Op::Read { dst: 0, address: 0, next: 47 },
Op::Const { dst: 3, value: 21, next: 48 },
Op::Write { address: 3, value: 0, next: 49 },
Op::Const { dst: 0, value: 0, next: 50 },
Op::Const { dst: 3, value: 22, next: 51 },
Op::Write { address: 3, value: 0, next: 52 },
Op::Const { dst: 3, value: 22, next: 53 },
Op::Read { dst: 0, address: 3, next: 54 },
Op::Const { dst: 3, value: 21, next: 55 },
Op::Read { dst: 1, address: 3, next: 56 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 57 },
Op::Branch { test: 2, nonzero: 58, zero: 137 },
Op::Const { dst: 3, value: 20, next: 59 },
Op::Read { dst: 1, address: 3, next: 60 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 61 },
Op::Read { dst: 0, address: 0, next: 62 },
Op::Const { dst: 3, value: 27, next: 63 },
Op::Write { address: 3, value: 0, next: 64 },
Op::Const { dst: 1, value: 4, next: 65 },
Op::LessThan { dst: 1, lhs: 0, rhs: 1, next: 66 },
Op::Branch { test: 1, nonzero: 72, zero: 67 },
Op::Const { dst: 3, value: 24, next: 68 },
Op::Read { dst: 0, address: 3, next: 69 },
Op::Const { dst: 1, value: 1, next: 70 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 71 },
Op::Branch { test: 2, nonzero: 72, zero: 108 },
Op::Const { dst: 3, value: 23, next: 73 },
Op::Read { dst: 0, address: 3, next: 74 },
Op::Const { dst: 3, value: 50, next: 75 },
Op::Read { dst: 1, address: 3, next: 76 },
Op::Const { dst: 3, value: 27, next: 77 },
Op::Read { dst: 3, address: 3, next: 78 },
Op::Const { dst: 2, value: 1, next: 79 },
Op::Branch { test: 3, nonzero: 80, zero: 90 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 81 },
Op::Branch { test: 3, nonzero: 82, zero: 91 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 83 },
Op::Branch { test: 3, nonzero: 84, zero: 92 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 85 },
Op::Branch { test: 3, nonzero: 86, zero: 95 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 87 },
Op::Branch { test: 3, nonzero: 88, zero: 98 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 89 },
Op::Const { dst: 3, value: 0, next: 99 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 100 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 100 },
Op::Const { dst: 3, value: 51, next: 93 },
Op::Read { dst: 2, address: 3, next: 94 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 100 },
Op::Const { dst: 3, value: 51, next: 96 },
Op::Read { dst: 2, address: 3, next: 97 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 100 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 100 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 100 },
Op::Const { dst: 3, value: 23, next: 101 },
Op::Write { address: 3, value: 0, next: 102 },
Op::Const { dst: 3, value: 22, next: 103 },
Op::Read { dst: 0, address: 3, next: 104 },
Op::Const { dst: 1, value: 1, next: 105 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 106 },
Op::Const { dst: 3, value: 22, next: 107 },
Op::Write { address: 3, value: 0, next: 52 },
Op::Const { dst: 3, value: 50, next: 109 },
Op::Read { dst: 0, address: 3, next: 110 },
Op::Const { dst: 3, value: 23, next: 111 },
Op::Read { dst: 1, address: 3, next: 112 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 113 },
Op::Const { dst: 3, value: 27, next: 114 },
Op::Read { dst: 1, address: 3, next: 115 },
Op::Const { dst: 2, value: 4, next: 116 },
Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 117 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 118 },
Op::Const { dst: 3, value: 28, next: 119 },
Op::Write { address: 3, value: 0, next: 120 },
Op::Const { dst: 0, value: 1, next: 121 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 122 },
Op::Const { dst: 3, value: 31, next: 123 },
Op::Write { address: 3, value: 0, next: 124 },
Op::Const { dst: 3, value: 23, next: 125 },
Op::Write { address: 3, value: 0, next: 126 },
Op::Const { dst: 3, value: 22, next: 127 },
Op::Read { dst: 0, address: 3, next: 128 },
Op::Const { dst: 1, value: 1, next: 129 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 130 },
Op::Const { dst: 3, value: 22, next: 131 },
Op::Write { address: 3, value: 0, next: 132 },
Op::Const { dst: 3, value: 30, next: 133 },
Op::Write { address: 3, value: 0, next: 134 },
Op::Const { dst: 0, value: 2, next: 135 },
Op::Const { dst: 3, value: 24, next: 136 },
Op::Write { address: 3, value: 0, next: 52 },
Op::Const { dst: 3, value: 24, next: 138 },
Op::Read { dst: 0, address: 3, next: 139 },
Op::Branch { test: 0, nonzero: 140, zero: 213 },
Op::Const { dst: 1, value: 1, next: 141 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 142 },
Op::Branch { test: 0, nonzero: 143, zero: 145 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 144 },
Op::Branch { test: 0, nonzero: 175, zero: 158 },
Op::Const { dst: 0, value: 1, next: 146 },
Op::Const { dst: 3, value: 34, next: 147 },
Op::Write { address: 3, value: 0, next: 148 },
Op::Const { dst: 3, value: 23, next: 149 },
Op::Read { dst: 0, address: 3, next: 150 },
Op::Const { dst: 3, value: 28, next: 151 },
Op::Write { address: 3, value: 0, next: 152 },
Op::Const { dst: 0, value: 0, next: 153 },
Op::Const { dst: 3, value: 32, next: 154 },
Op::Write { address: 3, value: 0, next: 155 },
Op::Const { dst: 0, value: 0, next: 156 },
Op::Const { dst: 3, value: 33, next: 157 },
Op::Write { address: 3, value: 0, next: 182 },
Op::Const { dst: 3, value: 23, next: 159 },
Op::Read { dst: 0, address: 3, next: 160 },
Op::Const { dst: 3, value: 32, next: 161 },
Op::Write { address: 3, value: 0, next: 162 },
Op::Const { dst: 3, value: 31, next: 163 },
Op::Read { dst: 0, address: 3, next: 164 },
Op::Const { dst: 1, value: 1, next: 165 },
Op::Sub { dst: 0, lhs: 1, rhs: 0, next: 166 },
Op::Const { dst: 3, value: 23, next: 167 },
Op::Write { address: 3, value: 0, next: 168 },
Op::Const { dst: 3, value: 30, next: 169 },
Op::Read { dst: 0, address: 3, next: 170 },
Op::Const { dst: 3, value: 22, next: 171 },
Op::Write { address: 3, value: 0, next: 172 },
Op::Const { dst: 0, value: 3, next: 173 },
Op::Const { dst: 3, value: 24, next: 174 },
Op::Write { address: 3, value: 0, next: 52 },
Op::Const { dst: 3, value: 23, next: 176 },
Op::Read { dst: 0, address: 3, next: 177 },
Op::Const { dst: 3, value: 33, next: 178 },
Op::Write { address: 3, value: 0, next: 179 },
Op::Const { dst: 0, value: 0, next: 180 },
Op::Const { dst: 3, value: 34, next: 181 },
Op::Write { address: 3, value: 0, next: 182 },
Op::Const { dst: 3, value: 34, next: 183 },
Op::Read { dst: 0, address: 3, next: 184 },
Op::Const { dst: 3, value: 29, next: 185 },
Op::Read { dst: 1, address: 3, next: 186 },
Op::Write { address: 1, value: 0, next: 187 },
Op::Const { dst: 3, value: 28, next: 188 },
Op::Read { dst: 0, address: 3, next: 189 },
Op::Const { dst: 3, value: 29, next: 190 },
Op::Read { dst: 1, address: 3, next: 191 },
Op::Const { dst: 2, value: 1, next: 192 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 193 },
Op::Write { address: 1, value: 0, next: 194 },
Op::Const { dst: 3, value: 32, next: 195 },
Op::Read { dst: 0, address: 3, next: 196 },
Op::Const { dst: 3, value: 29, next: 197 },
Op::Read { dst: 1, address: 3, next: 198 },
Op::Const { dst: 2, value: 2, next: 199 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 200 },
Op::Write { address: 1, value: 0, next: 201 },
Op::Const { dst: 3, value: 33, next: 202 },
Op::Read { dst: 0, address: 3, next: 203 },
Op::Const { dst: 3, value: 29, next: 204 },
Op::Read { dst: 1, address: 3, next: 205 },
Op::Const { dst: 2, value: 3, next: 206 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 207 },
Op::Write { address: 1, value: 0, next: 208 },
Op::Const { dst: 3, value: 20, next: 209 },
Op::Read { dst: 0, address: 3, next: 210 },
Op::Const { dst: 1, value: 100, next: 211 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 212 },
Op::Branch { test: 0, nonzero: 226, zero: 13 },
Op::Const { dst: 3, value: 0, next: 489 },
Op::Read { dst: 0, address: 3, next: 215 },
Op::Const { dst: 1, value: 100, next: 216 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 217 },
Op::Const { dst: 3, value: 23, next: 218 },
Op::Read { dst: 0, address: 3, next: 219 },
Op::Branch { test: 1, nonzero: 222, zero: 220 },
Op::Const { dst: 3, value: 40, next: 221 },
Op::Write { address: 3, value: 0, next: 31 },
Op::Const { dst: 3, value: 40, next: 223 },
Op::Read { dst: 1, address: 3, next: 224 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 225 },
Op::Branch { test: 0, nonzero: 314, zero: 328 },
Op::Const { dst: 3, value: 10, next: 227 },
Op::Read { dst: 0, address: 3, next: 228 },
Op::Const { dst: 1, value: 5, next: 229 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 230 },
Op::Branch { test: 1, nonzero: 231, zero: 318 },
Op::Const { dst: 3, value: 0, next: 373 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 233 },
Op::Read { dst: 0, address: 0, next: 234 },
Op::Branch { test: 0, nonzero: 493, zero: 308 },
Op::Const { dst: 3, value: 52, next: 236 },
Op::Read { dst: 0, address: 3, next: 237 },
Op::Branch { test: 0, nonzero: 325, zero: 27 },
Op::Const { dst: 3, value: 70, next: 239 },
Op::Read { dst: 0, address: 3, next: 240 },
Op::Branch { test: 0, nonzero: 241, zero: 246 },
Op::Const { dst: 3, value: 10, next: 242 },
Op::Read { dst: 0, address: 3, next: 243 },
Op::Const { dst: 3, value: 71, next: 244 },
Op::Read { dst: 1, address: 3, next: 245 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 256 },
Op::Const { dst: 3, value: 10, next: 247 },
Op::Read { dst: 0, address: 3, next: 248 },
Op::Const { dst: 3, value: 71, next: 249 },
Op::Read { dst: 1, address: 3, next: 250 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 251 },
Op::Branch { test: 0, nonzero: 252, zero: 254 },
Op::Const { dst: 3, value: 72, next: 253 },
Op::Read { dst: 0, address: 3, next: 256 },
Op::Const { dst: 3, value: 73, next: 255 },
Op::Read { dst: 0, address: 3, next: 256 },
Op::Const { dst: 3, value: 40, next: 257 },
Op::Write { address: 3, value: 0, next: 258 },
Op::Const { dst: 3, value: 80, next: 259 },
Op::Read { dst: 0, address: 3, next: 260 },
Op::Branch { test: 0, nonzero: 261, zero: 266 },
Op::Const { dst: 3, value: 10, next: 262 },
Op::Read { dst: 0, address: 3, next: 263 },
Op::Const { dst: 3, value: 81, next: 264 },
Op::Read { dst: 1, address: 3, next: 265 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 276 },
Op::Const { dst: 3, value: 10, next: 267 },
Op::Read { dst: 0, address: 3, next: 268 },
Op::Const { dst: 3, value: 81, next: 269 },
Op::Read { dst: 1, address: 3, next: 270 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 271 },
Op::Branch { test: 0, nonzero: 272, zero: 274 },
Op::Const { dst: 3, value: 82, next: 273 },
Op::Read { dst: 0, address: 3, next: 276 },
Op::Const { dst: 3, value: 83, next: 275 },
Op::Read { dst: 0, address: 3, next: 276 },
Op::Const { dst: 3, value: 40, next: 277 },
Op::Read { dst: 1, address: 3, next: 278 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 279 },
Op::Branch { test: 0, nonzero: 314, zero: 280 },
Op::Const { dst: 3, value: 70, next: 281 },
Op::Read { dst: 0, address: 3, next: 282 },
Op::Const { dst: 3, value: 80, next: 283 },
Op::Read { dst: 1, address: 3, next: 284 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 285 },
Op::Branch { test: 2, nonzero: 308, zero: 286 },
Op::Branch { test: 0, nonzero: 318, zero: 287 },
Op::Const { dst: 0, value: 5, next: 288 },
Op::Const { dst: 3, value: 10, next: 289 },
Op::Read { dst: 1, address: 3, next: 290 },
Op::Const { dst: 3, value: 71, next: 291 },
Op::Read { dst: 2, address: 3, next: 292 },
Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 293 },
Op::Branch { test: 3, nonzero: 294, zero: 298 },
Op::LessThan { dst: 3, lhs: 2, rhs: 0, next: 295 },
Op::Branch { test: 3, nonzero: 296, zero: 298 },
Op::Const { dst: 0, value: 0, next: 297 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 298 },
Op::Const { dst: 3, value: 81, next: 299 },
Op::Read { dst: 2, address: 3, next: 300 },
Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 301 },
Op::Branch { test: 3, nonzero: 302, zero: 306 },
Op::LessThan { dst: 3, lhs: 2, rhs: 0, next: 303 },
Op::Branch { test: 3, nonzero: 304, zero: 306 },
Op::Const { dst: 0, value: 0, next: 305 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 306 },
Op::Const { dst: 3, value: 10, next: 307 },
Op::Write { address: 3, value: 0, next: 226 },
Op::Const { dst: 3, value: 10, next: 309 },
Op::Read { dst: 0, address: 3, next: 310 },
Op::Const { dst: 1, value: 1, next: 311 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 312 },
Op::Const { dst: 3, value: 10, next: 313 },
Op::Write { address: 3, value: 0, next: 226 },
Op::Const { dst: 3, value: 10, next: 315 },
Op::Read { dst: 0, address: 3, next: 316 },
Op::Const { dst: 3, value: 60, next: 317 },
Op::Write { address: 3, value: 0, next: 704 },
Op::Const { dst: 3, value: 0, next: 379 },
Op::Const { dst: 3, value: 60, next: 320 },
Op::Write { address: 3, value: 0, next: 701 },
Op::Halt,
Op::Const { dst: 1, value: 1, next: 323 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 324 },
Op::Branch { test: 0, nonzero: 226, zero: 6 },
Op::Const { dst: 1, value: 1, next: 326 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 327 },
Op::Branch { test: 0, nonzero: 27, zero: 238 },
Op::Const { dst: 3, value: 52, next: 329 },
Op::Read { dst: 0, address: 3, next: 330 },
Op::Branch { test: 0, nonzero: 331, zero: 308 },
Op::Const { dst: 1, value: 1, next: 332 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 333 },
Op::Const { dst: 3, value: 52, next: 334 },
Op::Write { address: 3, value: 0, next: 335 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 336 },
Op::Branch { test: 0, nonzero: 308, zero: 337 },
Op::Const { dst: 3, value: 10, next: 338 },
Op::Read { dst: 0, address: 3, next: 339 },
Op::Const { dst: 1, value: 1, next: 340 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 341 },
Op::Const { dst: 3, value: 10, next: 342 },
Op::Write { address: 3, value: 0, next: 343 },
Op::Const { dst: 1, value: 5, next: 344 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 345 },
Op::Branch { test: 0, nonzero: 6, zero: 318 },
Op::Const { dst: 0, value: 1000, next: 347 },
Op::Const { dst: 3, value: 55, next: 348 },
Op::Write { address: 3, value: 0, next: 349 },
Op::Const { dst: 0, value: 0, next: 350 },
Op::Const { dst: 3, value: 56, next: 351 },
Op::Write { address: 3, value: 0, next: 352 },
Op::Const { dst: 3, value: 53, next: 353 },
Op::Read { dst: 0, address: 3, next: 354 },
Op::Const { dst: 1, value: 3, next: 355 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 356 },
Op::Branch { test: 1, nonzero: 358, zero: 357 },
Op::Const { dst: 0, value: 2, next: 358 },
Op::Const { dst: 3, value: 52, next: 359 },
Op::Write { address: 3, value: 0, next: 360 },
Op::Const { dst: 3, value: 55, next: 361 },
Op::Read { dst: 1, address: 3, next: 362 },
Op::Read { dst: 0, address: 1, next: 363 },
Op::Const { dst: 3, value: 50, next: 364 },
Op::Write { address: 3, value: 0, next: 365 },
Op::Const { dst: 2, value: 1, next: 366 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 367 },
Op::Read { dst: 0, address: 1, next: 368 },
Op::Const { dst: 3, value: 51, next: 369 },
Op::Write { address: 3, value: 0, next: 370 },
Op::Const { dst: 0, value: -4, next: 371 },
Op::Const { dst: 3, value: 10, next: 372 },
Op::Write { address: 3, value: 0, next: 3 },
Op::Const { dst: 3, value: 55, next: 374 },
Op::Read { dst: 1, address: 3, next: 375 },
Op::Const { dst: 2, value: 6, next: 376 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 377 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 378 },
Op::Read { dst: 0, address: 0, next: 234 },
Op::Const { dst: 3, value: 56, next: 380 },
Op::Read { dst: 0, address: 3, next: 381 },
Op::Const { dst: 1, value: 1, next: 382 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 383 },
Op::Const { dst: 3, value: 56, next: 384 },
Op::Write { address: 3, value: 0, next: 385 },
Op::Const { dst: 1, value: 16, next: 386 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 387 },
Op::Branch { test: 1, nonzero: 388, zero: 409 },
Op::Const { dst: 3, value: 55, next: 389 },
Op::Read { dst: 0, address: 3, next: 390 },
Op::Const { dst: 1, value: 11, next: 391 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 392 },
Op::Const { dst: 3, value: 55, next: 393 },
Op::Write { address: 3, value: 0, next: 394 },
Op::Const { dst: 3, value: 53, next: 395 },
Op::Read { dst: 0, address: 3, next: 396 },
Op::Const { dst: 1, value: 3, next: 397 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 398 },
Op::Branch { test: 1, nonzero: 399, zero: 401 },
Op::Const { dst: 3, value: 52, next: 400 },
Op::Write { address: 3, value: 0, next: 360 },
Op::Const { dst: 3, value: 52, next: 402 },
Op::Read { dst: 0, address: 3, next: 403 },
Op::Const { dst: 1, value: 1, next: 404 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 405 },
Op::Branch { test: 1, nonzero: 406, zero: 360 },
Op::Const { dst: 0, value: 2, next: 407 },
Op::Const { dst: 3, value: 52, next: 408 },
Op::Write { address: 3, value: 0, next: 360 },
Op::Const { dst: 0, value: 99, next: 319 },
Op::Const { dst: 0, value: 0, next: 411 },
Op::Const { dst: 3, value: 310, next: 412 },
Op::Write { address: 3, value: 0, next: 413 },
Op::Const { dst: 3, value: 311, next: 414 },
Op::Write { address: 3, value: 0, next: 415 },
Op::Const { dst: 0, value: 1, next: 416 },
Op::Const { dst: 3, value: 360, next: 417 },
Op::Write { address: 3, value: 0, next: 549 },
Op::Const { dst: 3, value: 310, next: 419 },
Op::Read { dst: 0, address: 3, next: 420 },
Op::Branch { test: 0, nonzero: 476, zero: 421 },
Op::Const { dst: 3, value: 310, next: 422 },
Op::Read { dst: 0, address: 3, next: 423 },
Op::Const { dst: 1, value: 1, next: 424 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 425 },
Op::Const { dst: 1, value: 6, next: 426 },
Op::Sub { dst: 3, lhs: 0, rhs: 1, next: 427 },
Op::Branch { test: 3, nonzero: 428, zero: 485 },
Op::Const { dst: 3, value: 310, next: 429 },
Op::Write { address: 3, value: 0, next: 430 },
Op::Const { dst: 0, value: 0, next: 431 },
Op::Const { dst: 3, value: 311, next: 432 },
Op::Write { address: 3, value: 0, next: 433 },
Op::Const { dst: 3, value: 311, next: 434 },
Op::Read { dst: 0, address: 3, next: 435 },
Op::Const { dst: 1, value: 400, next: 436 },
Op::Add { dst: 1, lhs: 0, rhs: 1, next: 437 },
Op::Const { dst: 0, value: -1, next: 438 },
Op::Write { address: 1, value: 0, next: 439 },
Op::Const { dst: 3, value: 311, next: 440 },
Op::Read { dst: 0, address: 3, next: 441 },
Op::Const { dst: 1, value: 400, next: 442 },
Op::Add { dst: 1, lhs: 0, rhs: 1, next: 443 },
Op::Read { dst: 2, address: 1, next: 444 },
Op::Const { dst: 1, value: 1, next: 445 },
Op::Add { dst: 2, lhs: 2, rhs: 1, next: 446 },
Op::Branch { test: 0, nonzero: 448, zero: 447 },
Op::Const { dst: 0, value: 0, next: 453 },
Op::Const { dst: 1, value: 399, next: 449 },
Op::Add { dst: 1, lhs: 0, rhs: 1, next: 450 },
Op::Read { dst: 0, address: 1, next: 451 },
Op::Const { dst: 1, value: 1, next: 452 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 453 },
Op::Add { dst: 0, lhs: 0, rhs: 0, next: 454 },
Op::Add { dst: 0, lhs: 0, rhs: 0, next: 455 },
Op::Add { dst: 0, lhs: 0, rhs: 0, next: 456 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 457 },
Op::Const { dst: 1, value: 500, next: 458 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 459 },
Op::Read { dst: 2, address: 0, next: 460 },
Op::Const { dst: 1, value: 6, next: 461 },
Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 462 },
Op::Branch { test: 3, nonzero: 463, zero: 482 },
Op::Const { dst: 3, value: 311, next: 464 },
Op::Read { dst: 0, address: 3, next: 465 },
Op::Const { dst: 1, value: 400, next: 466 },
Op::Add { dst: 1, lhs: 0, rhs: 1, next: 467 },
Op::Write { address: 1, value: 2, next: 468 },
Op::Const { dst: 1, value: 1, next: 469 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 470 },
Op::Const { dst: 3, value: 311, next: 471 },
Op::Write { address: 3, value: 0, next: 472 },
Op::Const { dst: 3, value: 310, next: 473 },
Op::Read { dst: 1, address: 3, next: 474 },
Op::Sub { dst: 3, lhs: 0, rhs: 1, next: 475 },
Op::Branch { test: 3, nonzero: 433, zero: 415 },
Op::Const { dst: 3, value: 311, next: 477 },
Op::Read { dst: 0, address: 3, next: 478 },
Op::Const { dst: 1, value: 1, next: 479 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 480 },
Op::Const { dst: 3, value: 311, next: 481 },
Op::Write { address: 3, value: 0, next: 439 },
Op::Const { dst: 3, value: 311, next: 483 },
Op::Read { dst: 0, address: 3, next: 484 },
Op::Branch { test: 0, nonzero: 476, zero: 421 },
Op::Const { dst: 0, value: -1, next: 486 },
Op::Const { dst: 3, value: 360, next: 487 },
Op::Write { address: 3, value: 0, next: 678 },
Op::Halt,
Op::Const { dst: 3, value: 312, next: 490 },
Op::Read { dst: 0, address: 3, next: 491 },
Op::Branch { test: 0, nonzero: 602, zero: 492 },
Op::Const { dst: 3, value: 20, next: 214 },
Op::Const { dst: 3, value: 309, next: 494 },
Op::Read { dst: 0, address: 3, next: 495 },
Op::Branch { test: 0, nonzero: 314, zero: 235 },
Op::Const { dst: 0, value: 0, next: 497 },
Op::Const { dst: 3, value: 300, next: 498 },
Op::Write { address: 3, value: 0, next: 499 },
Op::Const { dst: 0, value: 0, next: 500 },
Op::Const { dst: 3, value: 301, next: 501 },
Op::Write { address: 3, value: 0, next: 502 },
Op::Const { dst: 0, value: 0, next: 503 },
Op::Const { dst: 3, value: 302, next: 504 },
Op::Write { address: 3, value: 0, next: 505 },
Op::Const { dst: 0, value: 0, next: 506 },
Op::Const { dst: 3, value: 303, next: 507 },
Op::Write { address: 3, value: 0, next: 508 },
Op::Const { dst: 0, value: 2096, next: 509 },
Op::Const { dst: 3, value: 304, next: 510 },
Op::Write { address: 3, value: 0, next: 511 },
Op::Const { dst: 0, value: 256, next: 512 },
Op::Const { dst: 3, value: 308, next: 513 },
Op::Write { address: 3, value: 0, next: 514 },
Op::Const { dst: 0, value: 0, next: 515 },
Op::Const { dst: 3, value: 309, next: 516 },
Op::Write { address: 3, value: 0, next: 517 },
Op::Const { dst: 0, value: 0, next: 518 },
Op::Const { dst: 3, value: 312, next: 519 },
Op::Write { address: 3, value: 0, next: 520 },
Op::Const { dst: 0, value: 0, next: 521 },
Op::Const { dst: 3, value: 313, next: 522 },
Op::Write { address: 3, value: 0, next: 523 },
Op::Const { dst: 0, value: 0, next: 524 },
Op::Const { dst: 3, value: 315, next: 525 },
Op::Write { address: 3, value: 0, next: 1676 },
Op::Const { dst: 3, value: 300, next: 1569 },
Op::Read { dst: 0, address: 3, next: 528 },
Op::Branch { test: 0, nonzero: 529, zero: 540 },
Op::Const { dst: 3, value: 303, next: 530 },
Op::Read { dst: 0, address: 3, next: 531 },
Op::Const { dst: 1, value: 8, next: 532 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 533 },
Op::Branch { test: 0, nonzero: 534, zero: 1554 },
Op::Const { dst: 3, value: 301, next: 535 },
Op::Read { dst: 0, address: 3, next: 536 },
Op::Branch { test: 0, nonzero: 689, zero: 537 },
Op::Const { dst: 3, value: 308, next: 538 },
Op::Read { dst: 0, address: 3, next: 539 },
Op::Branch { test: 0, nonzero: 540, zero: 689 },
Op::Const { dst: 3, value: 302, next: 541 },
Op::Read { dst: 0, address: 3, next: 542 },
Op::Branch { test: 0, nonzero: 681, zero: 543 },
Op::Const { dst: 3, value: 313, next: 544 },
Op::Read { dst: 0, address: 3, next: 545 },
Op::Branch { test: 0, nonzero: 418, zero: 546 },
Op::Const { dst: 0, value: 1, next: 547 },
Op::Const { dst: 3, value: 313, next: 548 },
Op::Write { address: 3, value: 0, next: 410 },
Op::Const { dst: 3, value: 315, next: 550 },
Op::Read { dst: 0, address: 3, next: 551 },
Op::Const { dst: 1, value: 1, next: 552 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 553 },
Op::Const { dst: 3, value: 315, next: 554 },
Op::Write { address: 3, value: 0, next: 555 },
Op::Const { dst: 3, value: 300, next: 556 },
Op::Read { dst: 0, address: 3, next: 557 },
Op::Branch { test: 0, nonzero: 558, zero: 1639 },
Op::Const { dst: 3, value: 308, next: 559 },
Op::Read { dst: 0, address: 3, next: 560 },
Op::Const { dst: 1, value: 1, next: 561 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 562 },
Op::Const { dst: 3, value: 308, next: 563 },
Op::Write { address: 3, value: 0, next: 564 },
Op::Const { dst: 3, value: 310, next: 565 },
Op::Read { dst: 0, address: 3, next: 566 },
Op::Const { dst: 3, value: 399, next: 567 },
Op::Write { address: 3, value: 0, next: 568 },
Op::Const { dst: 0, value: 400, next: 569 },
Op::Const { dst: 3, value: 306, next: 570 },
Op::Write { address: 3, value: 0, next: 571 },
Op::Const { dst: 0, value: 0, next: 572 },
Op::Const { dst: 3, value: 307, next: 573 },
Op::Write { address: 3, value: 0, next: 574 },
Op::Const { dst: 0, value: 2000, next: 575 },
Op::Const { dst: 3, value: 305, next: 576 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Const { dst: 3, value: 305, next: 578 },
Op::Read { dst: 1, address: 3, next: 579 },
Op::Read { dst: 0, address: 1, next: 580 },
Op::Const { dst: 3, value: 10, next: 581 },
Op::Write { address: 3, value: 0, next: 582 },
Op::Const { dst: 2, value: 1, next: 583 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 584 },
Op::Read { dst: 0, address: 1, next: 585 },
Op::Const { dst: 3, value: 50, next: 586 },
Op::Write { address: 3, value: 0, next: 587 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 588 },
Op::Read { dst: 0, address: 1, next: 589 },
Op::Const { dst: 3, value: 51, next: 590 },
Op::Write { address: 3, value: 0, next: 591 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 592 },
Op::Read { dst: 0, address: 1, next: 593 },
Op::Const { dst: 3, value: 314, next: 594 },
Op::Write { address: 3, value: 0, next: 595 },
Op::Const { dst: 3, value: 306, next: 596 },
Op::Read { dst: 0, address: 3, next: 597 },
Op::Const { dst: 3, value: 20, next: 598 },
Op::Write { address: 3, value: 0, next: 599 },
Op::Const { dst: 0, value: 1, next: 600 },
Op::Const { dst: 3, value: 312, next: 601 },
Op::Write { address: 3, value: 0, next: 814 },
Op::Const { dst: 3, value: 23, next: 603 },
Op::Read { dst: 0, address: 3, next: 604 },
Op::Const { dst: 3, value: 314, next: 605 },
Op::Read { dst: 1, address: 3, next: 606 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 607 },
Op::Const { dst: 3, value: 307, next: 608 },
Op::Read { dst: 0, address: 3, next: 609 },
Op::Branch { test: 0, nonzero: 1763, zero: 610 },
Op::Branch { test: 2, nonzero: 526, zero: 611 },
Op::Const { dst: 3, value: 305, next: 612 },
Op::Read { dst: 0, address: 3, next: 613 },
Op::Const { dst: 1, value: 4, next: 614 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 615 },
Op::Const { dst: 3, value: 305, next: 616 },
Op::Write { address: 3, value: 0, next: 617 },
Op::Const { dst: 3, value: 304, next: 618 },
Op::Read { dst: 1, address: 3, next: 619 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 620 },
Op::Branch { test: 0, nonzero: 577, zero: 621 },
Op::Const { dst: 3, value: 300, next: 622 },
Op::Read { dst: 0, address: 3, next: 623 },
Op::Branch { test: 0, nonzero: 651, zero: 624 },
Op::Const { dst: 3, value: 399, next: 625 },
Op::Read { dst: 0, address: 3, next: 626 },
Op::Const { dst: 3, value: 99, next: 627 },
Op::Write { address: 3, value: 0, next: 628 },
Op::Const { dst: 3, value: 400, next: 629 },
Op::Read { dst: 0, address: 3, next: 630 },
Op::Const { dst: 3, value: 100, next: 631 },
Op::Write { address: 3, value: 0, next: 632 },
Op::Const { dst: 3, value: 401, next: 633 },
Op::Read { dst: 0, address: 3, next: 634 },
Op::Const { dst: 3, value: 101, next: 635 },
Op::Write { address: 3, value: 0, next: 636 },
Op::Const { dst: 3, value: 402, next: 637 },
Op::Read { dst: 0, address: 3, next: 638 },
Op::Const { dst: 3, value: 102, next: 639 },
Op::Write { address: 3, value: 0, next: 640 },
Op::Const { dst: 3, value: 403, next: 641 },
Op::Read { dst: 0, address: 3, next: 642 },
Op::Const { dst: 3, value: 103, next: 643 },
Op::Write { address: 3, value: 0, next: 644 },
Op::Const { dst: 3, value: 404, next: 645 },
Op::Read { dst: 0, address: 3, next: 646 },
Op::Const { dst: 3, value: 104, next: 647 },
Op::Write { address: 3, value: 0, next: 648 },
Op::Const { dst: 0, value: 1, next: 649 },
Op::Const { dst: 3, value: 300, next: 650 },
Op::Write { address: 3, value: 0, next: 1645 },
Op::Const { dst: 3, value: 399, next: 652 },
Op::Read { dst: 0, address: 3, next: 653 },
Op::Const { dst: 3, value: 109, next: 654 },
Op::Write { address: 3, value: 0, next: 655 },
Op::Const { dst: 3, value: 400, next: 656 },
Op::Read { dst: 0, address: 3, next: 657 },
Op::Const { dst: 3, value: 110, next: 658 },
Op::Write { address: 3, value: 0, next: 659 },
Op::Const { dst: 3, value: 401, next: 660 },
Op::Read { dst: 0, address: 3, next: 661 },
Op::Const { dst: 3, value: 111, next: 662 },
Op::Write { address: 3, value: 0, next: 663 },
Op::Const { dst: 3, value: 402, next: 664 },
Op::Read { dst: 0, address: 3, next: 665 },
Op::Const { dst: 3, value: 112, next: 666 },
Op::Write { address: 3, value: 0, next: 667 },
Op::Const { dst: 3, value: 403, next: 668 },
Op::Read { dst: 0, address: 3, next: 669 },
Op::Const { dst: 3, value: 113, next: 670 },
Op::Write { address: 3, value: 0, next: 671 },
Op::Const { dst: 3, value: 404, next: 672 },
Op::Read { dst: 0, address: 3, next: 673 },
Op::Const { dst: 3, value: 114, next: 674 },
Op::Write { address: 3, value: 0, next: 675 },
Op::Const { dst: 0, value: 1, next: 676 },
Op::Const { dst: 3, value: 301, next: 677 },
Op::Write { address: 3, value: 0, next: 1582 },
Op::Const { dst: 0, value: 1, next: 679 },
Op::Const { dst: 3, value: 302, next: 680 },
Op::Write { address: 3, value: 0, next: 1579 },
Op::Const { dst: 3, value: 300, next: 682 },
Op::Read { dst: 0, address: 3, next: 683 },
Op::Branch { test: 0, nonzero: 684, zero: 810 },
Op::Const { dst: 3, value: 303, next: 685 },
Op::Read { dst: 0, address: 3, next: 686 },
Op::Const { dst: 1, value: 8, next: 687 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 688 },
Op::Branch { test: 0, nonzero: 689, zero: 1554 },
Op::Const { dst: 0, value: 0, next: 690 },
Op::Const { dst: 3, value: 312, next: 691 },
Op::Write { address: 3, value: 0, next: 875 },
Op::Const { dst: 3, value: 301, next: 693 },
Op::Read { dst: 0, address: 3, next: 694 },
Op::Branch { test: 0, nonzero: 695, zero: 698 },
Op::Const { dst: 0, value: 0, next: 696 },
Op::Const { dst: 3, value: 309, next: 697 },
Op::Write { address: 3, value: 0, next: 346 },
Op::Const { dst: 0, value: 1, next: 699 },
Op::Const { dst: 3, value: 309, next: 700 },
Op::Write { address: 3, value: 0, next: 346 },
Op::Const { dst: 3, value: 309, next: 702 },
Op::Read { dst: 0, address: 3, next: 703 },
Op::Branch { test: 0, nonzero: 810, zero: 698 },
Op::Const { dst: 3, value: 60, next: 705 },
Op::Read { dst: 0, address: 3, next: 706 },
Op::Const { dst: 3, value: 55, next: 707 },
Op::Read { dst: 1, address: 3, next: 708 },
Op::Const { dst: 2, value: 6, next: 709 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 710 },
Op::Add { dst: 1, lhs: 1, rhs: 0, next: 711 },
Op::Const { dst: 2, value: 0, next: 712 },
Op::Write { address: 1, value: 2, next: 713 },
Op::Const { dst: 3, value: 304, next: 714 },
Op::Read { dst: 1, address: 3, next: 715 },
Op::Write { address: 1, value: 0, next: 716 },
Op::Const { dst: 2, value: 1, next: 717 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 718 },
Op::Const { dst: 3, value: 50, next: 719 },
Op::Read { dst: 0, address: 3, next: 720 },
Op::Write { address: 1, value: 0, next: 721 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 722 },
Op::Const { dst: 3, value: 51, next: 723 },
Op::Read { dst: 0, address: 3, next: 724 },
Op::Write { address: 1, value: 0, next: 725 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 726 },
Op::Const { dst: 3, value: 64, next: 727 },
Op::Write { address: 3, value: 1, next: 728 },
Op::Const { dst: 3, value: 304, next: 729 },
Op::Read { dst: 0, address: 3, next: 730 },
Op::Const { dst: 3, value: 305, next: 731 },
Op::Write { address: 3, value: 0, next: 732 },
Op::Const { dst: 1, value: 4, next: 733 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 734 },
Op::Const { dst: 3, value: 304, next: 735 },
Op::Write { address: 3, value: 0, next: 1753 },
Op::Const { dst: 3, value: 303, next: 737 },
Op::Read { dst: 0, address: 3, next: 738 },
Op::Const { dst: 1, value: 1, next: 739 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 740 },
Op::Const { dst: 3, value: 303, next: 741 },
Op::Write { address: 3, value: 0, next: 742 },
Op::Const { dst: 0, value: 100, next: 743 },
Op::Const { dst: 3, value: 306, next: 744 },
Op::Write { address: 3, value: 0, next: 745 },
Op::Const { dst: 0, value: 1, next: 746 },
Op::Const { dst: 3, value: 307, next: 747 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Const { dst: 1, value: 1, next: 749 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 750 },
Op::Branch { test: 0, nonzero: 764, zero: 751 },
Op::Branch { test: 2, nonzero: 752, zero: 755 },
Op::Const { dst: 0, value: 0, next: 753 },
Op::Const { dst: 3, value: 300, next: 754 },
Op::Write { address: 3, value: 0, next: 755 },
Op::Const { dst: 3, value: 301, next: 756 },
Op::Read { dst: 0, address: 3, next: 757 },
Op::Branch { test: 0, nonzero: 758, zero: 768 },
Op::Const { dst: 0, value: 110, next: 759 },
Op::Const { dst: 3, value: 306, next: 760 },
Op::Write { address: 3, value: 0, next: 761 },
Op::Const { dst: 0, value: 2, next: 762 },
Op::Const { dst: 3, value: 307, next: 763 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Branch { test: 2, nonzero: 765, zero: 768 },
Op::Const { dst: 0, value: 0, next: 766 },
Op::Const { dst: 3, value: 301, next: 767 },
Op::Write { address: 3, value: 0, next: 768 },
Op::Const { dst: 3, value: 300, next: 769 },
Op::Read { dst: 0, address: 3, next: 770 },
Op::Branch { test: 0, nonzero: 804, zero: 771 },
Op::Const { dst: 3, value: 301, next: 772 },
Op::Read { dst: 0, address: 3, next: 773 },
Op::Branch { test: 0, nonzero: 774, zero: 804 },
Op::Const { dst: 3, value: 109, next: 775 },
Op::Read { dst: 0, address: 3, next: 776 },
Op::Const { dst: 3, value: 99, next: 777 },
Op::Write { address: 3, value: 0, next: 778 },
Op::Const { dst: 3, value: 110, next: 779 },
Op::Read { dst: 0, address: 3, next: 780 },
Op::Const { dst: 3, value: 100, next: 781 },
Op::Write { address: 3, value: 0, next: 782 },
Op::Const { dst: 3, value: 111, next: 783 },
Op::Read { dst: 0, address: 3, next: 784 },
Op::Const { dst: 3, value: 101, next: 785 },
Op::Write { address: 3, value: 0, next: 786 },
Op::Const { dst: 3, value: 112, next: 787 },
Op::Read { dst: 0, address: 3, next: 788 },
Op::Const { dst: 3, value: 102, next: 789 },
Op::Write { address: 3, value: 0, next: 790 },
Op::Const { dst: 3, value: 113, next: 791 },
Op::Read { dst: 0, address: 3, next: 792 },
Op::Const { dst: 3, value: 103, next: 793 },
Op::Write { address: 3, value: 0, next: 794 },
Op::Const { dst: 3, value: 114, next: 795 },
Op::Read { dst: 0, address: 3, next: 796 },
Op::Const { dst: 3, value: 104, next: 797 },
Op::Write { address: 3, value: 0, next: 798 },
Op::Const { dst: 0, value: 1, next: 799 },
Op::Const { dst: 3, value: 300, next: 800 },
Op::Write { address: 3, value: 0, next: 801 },
Op::Const { dst: 0, value: 0, next: 802 },
Op::Const { dst: 3, value: 301, next: 803 },
Op::Write { address: 3, value: 0, next: 1642 },
Op::Const { dst: 0, value: 256, next: 805 },
Op::Const { dst: 3, value: 308, next: 806 },
Op::Write { address: 3, value: 0, next: 526 },
Op::Const { dst: 0, value: 1, next: 808 },
Op::Const { dst: 3, value: 65, next: 809 },
Op::Write { address: 3, value: 0, next: 496 },
Op::Const { dst: 0, value: -1, next: 811 },
Op::Const { dst: 3, value: 65, next: 812 },
Op::Write { address: 3, value: 0, next: 496 },
Op::Halt,
Op::Const { dst: 3, value: 316, next: 815 },
Op::Read { dst: 0, address: 3, next: 816 },
Op::Branch { test: 0, nonzero: 878, zero: 35 },
Op::Const { dst: 3, value: 10, next: 818 },
Op::Read { dst: 0, address: 3, next: 819 },
Op::Const { dst: 3, value: 23, next: 820 },
Op::Write { address: 3, value: 0, next: 821 },
Op::Const { dst: 3, value: 50, next: 822 },
Op::Read { dst: 1, address: 3, next: 823 },
Op::Const { dst: 3, value: 306, next: 824 },
Op::Read { dst: 0, address: 3, next: 825 },
Op::Const { dst: 3, value: 1, next: 826 },
Op::Sub { dst: 0, lhs: 0, rhs: 3, next: 827 },
Op::Read { dst: 0, address: 0, next: 828 },
Op::Const { dst: 3, value: 21, next: 829 },
Op::Write { address: 3, value: 0, next: 830 },
Op::Const { dst: 0, value: 0, next: 831 },
Op::Const { dst: 3, value: 22, next: 832 },
Op::Write { address: 3, value: 0, next: 833 },
Op::Const { dst: 3, value: 22, next: 834 },
Op::Read { dst: 0, address: 3, next: 835 },
Op::Const { dst: 3, value: 21, next: 836 },
Op::Read { dst: 3, address: 3, next: 837 },
Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 838 },
Op::Branch { test: 3, nonzero: 839, zero: 602 },
Op::Const { dst: 3, value: 306, next: 840 },
Op::Read { dst: 3, address: 3, next: 841 },
Op::Add { dst: 3, lhs: 0, rhs: 3, next: 842 },
Op::Read { dst: 3, address: 3, next: 843 },
Op::Const { dst: 2, value: 23, next: 844 },
Op::Read { dst: 0, address: 2, next: 845 },
Op::Const { dst: 2, value: 1, next: 846 },
Op::Branch { test: 3, nonzero: 847, zero: 857 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 848 },
Op::Branch { test: 3, nonzero: 849, zero: 858 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 850 },
Op::Branch { test: 3, nonzero: 851, zero: 859 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 852 },
Op::Branch { test: 3, nonzero: 853, zero: 862 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 854 },
Op::Branch { test: 3, nonzero: 855, zero: 865 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 856 },
Op::Const { dst: 3, value: 0, next: 866 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 867 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 867 },
Op::Const { dst: 3, value: 51, next: 860 },
Op::Read { dst: 2, address: 3, next: 861 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 867 },
Op::Const { dst: 3, value: 51, next: 863 },
Op::Read { dst: 2, address: 3, next: 864 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 867 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 867 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 867 },
Op::Const { dst: 3, value: 23, next: 868 },
Op::Write { address: 3, value: 0, next: 869 },
Op::Const { dst: 3, value: 22, next: 870 },
Op::Read { dst: 0, address: 3, next: 871 },
Op::Const { dst: 3, value: 1, next: 872 },
Op::Add { dst: 0, lhs: 0, rhs: 3, next: 873 },
Op::Const { dst: 3, value: 22, next: 874 },
Op::Write { address: 3, value: 0, next: 833 },
Op::Const { dst: 3, value: 317, next: 876 },
Op::Read { dst: 0, address: 3, next: 877 },
Op::Branch { test: 0, nonzero: 698, zero: 692 },
Op::Const { dst: 3, value: 318, next: 879 },
Op::Read { dst: 1, address: 3, next: 880 },
Op::Branch { test: 1, nonzero: 881, zero: 817 },
Op::Const { dst: 3, value: 307, next: 882 },
Op::Read { dst: 0, address: 3, next: 883 },
Op::Branch { test: 0, nonzero: 817, zero: 884 },
Op::Const { dst: 3, value: 305, next: 885 },
Op::Read { dst: 0, address: 3, next: 886 },
Op::LessThan { dst: 2, lhs: 0, rhs: 1, next: 887 },
Op::Branch { test: 2, nonzero: 817, zero: 888 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 889 },
Op::Branch { test: 2, nonzero: 926, zero: 890 },
Op::Const { dst: 0, value: 0, next: 891 },
Op::Const { dst: 3, value: 319, next: 892 },
Op::Write { address: 3, value: 0, next: 893 },
Op::Const { dst: 0, value: 932, next: 894 },
Op::Const { dst: 3, value: 320, next: 895 },
Op::Write { address: 3, value: 0, next: 896 },
Op::Const { dst: 3, value: 319, next: 897 },
Op::Read { dst: 0, address: 3, next: 898 },
Op::Const { dst: 3, value: 399, next: 899 },
Op::Read { dst: 1, address: 3, next: 900 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 901 },
Op::Branch { test: 2, nonzero: 902, zero: 922 },
Op::Const { dst: 1, value: 400, next: 903 },
Op::Add { dst: 1, lhs: 0, rhs: 1, next: 904 },
Op::Read { dst: 1, address: 1, next: 905 },
Op::Add { dst: 2, lhs: 0, rhs: 0, next: 906 },
Op::Add { dst: 2, lhs: 2, rhs: 0, next: 907 },
Op::Add { dst: 2, lhs: 2, rhs: 2, next: 908 },
Op::Add { dst: 2, lhs: 2, rhs: 1, next: 909 },
Op::Const { dst: 0, value: 935, next: 910 },
Op::Add { dst: 2, lhs: 2, rhs: 0, next: 911 },
Op::Const { dst: 3, value: 320, next: 912 },
Op::Read { dst: 0, address: 3, next: 913 },
Op::PatchNext { node: 0, target: 2, next: 914 },
Op::Const { dst: 3, value: 320, next: 915 },
Op::Write { address: 3, value: 2, next: 916 },
Op::Const { dst: 3, value: 319, next: 917 },
Op::Read { dst: 0, address: 3, next: 918 },
Op::Const { dst: 1, value: 1, next: 919 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 920 },
Op::Const { dst: 3, value: 319, next: 921 },
Op::Write { address: 3, value: 0, next: 896 },
Op::Const { dst: 3, value: 320, next: 923 },
Op::Read { dst: 0, address: 3, next: 924 },
Op::Const { dst: 2, value: 933, next: 925 },
Op::PatchNext { node: 0, target: 2, next: 926 },
Op::Const { dst: 3, value: 10, next: 927 },
Op::Read { dst: 0, address: 3, next: 928 },
Op::Const { dst: 3, value: 50, next: 929 },
Op::Read { dst: 1, address: 3, next: 930 },
Op::Const { dst: 3, value: 51, next: 931 },
Op::Read { dst: 2, address: 3, next: 932 },
Op::Const { dst: 3, value: 0, next: 933 },
Op::Const { dst: 3, value: 23, next: 934 },
Op::Write { address: 3, value: 0, next: 602 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 933 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 933 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 933 },
Op::Const { dst: 0, value: -4, next: 1375 },
Op::Const { dst: 3, value: 10, next: 967 },
Op::Write { address: 3, value: 0, next: 1311 },
Op::Const { dst: 3, value: 52, next: 969 },
Op::Read { dst: 0, address: 3, next: 970 },
Op::Branch { test: 0, nonzero: 1287, zero: 1191 },
Op::Const { dst: 0, value: 100, next: 972 },
Op::Const { dst: 3, value: 20, next: 973 },
Op::Write { address: 3, value: 0, next: 974 },
Op::Const { dst: 0, value: 70, next: 975 },
Op::Const { dst: 3, value: 29, next: 976 },
Op::Write { address: 3, value: 0, next: 977 },
Op::Const { dst: 3, value: 0, next: 985 },
Op::Const { dst: 0, value: 110, next: 979 },
Op::Const { dst: 3, value: 20, next: 980 },
Op::Write { address: 3, value: 0, next: 981 },
Op::Const { dst: 0, value: 80, next: 982 },
Op::Const { dst: 3, value: 29, next: 983 },
Op::Write { address: 3, value: 0, next: 984 },
Op::Const { dst: 3, value: 0, next: 985 },
Op::Const { dst: 0, value: 1, next: 986 },
Op::Const { dst: 3, value: 24, next: 987 },
Op::Write { address: 3, value: 0, next: 988 },
Op::Const { dst: 0, value: 0, next: 989 },
Op::Const { dst: 3, value: 23, next: 990 },
Op::Write { address: 3, value: 0, next: 991 },
Op::Const { dst: 3, value: 0, next: 1007 },
Op::Const { dst: 0, value: 100, next: 993 },
Op::Const { dst: 3, value: 20, next: 994 },
Op::Write { address: 3, value: 0, next: 995 },
Op::Const { dst: 3, value: 0, next: 1000 },
Op::Const { dst: 0, value: 110, next: 997 },
Op::Const { dst: 3, value: 20, next: 998 },
Op::Write { address: 3, value: 0, next: 999 },
Op::Const { dst: 3, value: 0, next: 1000 },
Op::Const { dst: 0, value: 0, next: 1001 },
Op::Const { dst: 3, value: 24, next: 1002 },
Op::Write { address: 3, value: 0, next: 1003 },
Op::Const { dst: 3, value: 10, next: 1004 },
Op::Read { dst: 0, address: 3, next: 1005 },
Op::Const { dst: 3, value: 23, next: 1006 },
Op::Write { address: 3, value: 0, next: 1007 },
Op::Const { dst: 3, value: 20, next: 1008 },
Op::Read { dst: 0, address: 3, next: 1009 },
Op::Const { dst: 1, value: 1, next: 1010 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1011 },
Op::Read { dst: 0, address: 0, next: 1012 },
Op::Const { dst: 3, value: 21, next: 1013 },
Op::Write { address: 3, value: 0, next: 1014 },
Op::Const { dst: 0, value: 0, next: 1015 },
Op::Const { dst: 3, value: 22, next: 1016 },
Op::Write { address: 3, value: 0, next: 1017 },
Op::Const { dst: 3, value: 22, next: 1018 },
Op::Read { dst: 0, address: 3, next: 1019 },
Op::Const { dst: 3, value: 21, next: 1020 },
Op::Read { dst: 1, address: 3, next: 1021 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1022 },
Op::Branch { test: 2, nonzero: 1023, zero: 1102 },
Op::Const { dst: 3, value: 20, next: 1024 },
Op::Read { dst: 1, address: 3, next: 1025 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1026 },
Op::Read { dst: 0, address: 0, next: 1027 },
Op::Const { dst: 3, value: 27, next: 1028 },
Op::Write { address: 3, value: 0, next: 1029 },
Op::Const { dst: 1, value: 4, next: 1030 },
Op::LessThan { dst: 1, lhs: 0, rhs: 1, next: 1031 },
Op::Branch { test: 1, nonzero: 1037, zero: 1032 },
Op::Const { dst: 3, value: 24, next: 1033 },
Op::Read { dst: 0, address: 3, next: 1034 },
Op::Const { dst: 1, value: 1, next: 1035 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1036 },
Op::Branch { test: 2, nonzero: 1037, zero: 1073 },
Op::Const { dst: 3, value: 23, next: 1038 },
Op::Read { dst: 0, address: 3, next: 1039 },
Op::Const { dst: 3, value: 50, next: 1040 },
Op::Read { dst: 1, address: 3, next: 1041 },
Op::Const { dst: 3, value: 27, next: 1042 },
Op::Read { dst: 3, address: 3, next: 1043 },
Op::Const { dst: 2, value: 1, next: 1044 },
Op::Branch { test: 3, nonzero: 1045, zero: 1055 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 1046 },
Op::Branch { test: 3, nonzero: 1047, zero: 1056 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 1048 },
Op::Branch { test: 3, nonzero: 1049, zero: 1057 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 1050 },
Op::Branch { test: 3, nonzero: 1051, zero: 1060 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 1052 },
Op::Branch { test: 3, nonzero: 1053, zero: 1063 },
Op::Sub { dst: 3, lhs: 3, rhs: 2, next: 1054 },
Op::Const { dst: 3, value: 0, next: 1064 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1065 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1065 },
Op::Const { dst: 3, value: 51, next: 1058 },
Op::Read { dst: 2, address: 3, next: 1059 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1065 },
Op::Const { dst: 3, value: 51, next: 1061 },
Op::Read { dst: 2, address: 3, next: 1062 },
Op::Sub { dst: 0, lhs: 0, rhs: 2, next: 1065 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 1065 },
Op::LessThan { dst: 0, lhs: 1, rhs: 0, next: 1065 },
Op::Const { dst: 3, value: 23, next: 1066 },
Op::Write { address: 3, value: 0, next: 1067 },
Op::Const { dst: 3, value: 22, next: 1068 },
Op::Read { dst: 0, address: 3, next: 1069 },
Op::Const { dst: 1, value: 1, next: 1070 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1071 },
Op::Const { dst: 3, value: 22, next: 1072 },
Op::Write { address: 3, value: 0, next: 1017 },
Op::Const { dst: 3, value: 50, next: 1074 },
Op::Read { dst: 0, address: 3, next: 1075 },
Op::Const { dst: 3, value: 23, next: 1076 },
Op::Read { dst: 1, address: 3, next: 1077 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1078 },
Op::Const { dst: 3, value: 27, next: 1079 },
Op::Read { dst: 1, address: 3, next: 1080 },
Op::Const { dst: 2, value: 4, next: 1081 },
Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 1082 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1083 },
Op::Const { dst: 3, value: 28, next: 1084 },
Op::Write { address: 3, value: 0, next: 1085 },
Op::Const { dst: 0, value: 1, next: 1086 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1087 },
Op::Const { dst: 3, value: 31, next: 1088 },
Op::Write { address: 3, value: 0, next: 1089 },
Op::Const { dst: 3, value: 23, next: 1090 },
Op::Write { address: 3, value: 0, next: 1091 },
Op::Const { dst: 3, value: 22, next: 1092 },
Op::Read { dst: 0, address: 3, next: 1093 },
Op::Const { dst: 1, value: 1, next: 1094 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1095 },
Op::Const { dst: 3, value: 22, next: 1096 },
Op::Write { address: 3, value: 0, next: 1097 },
Op::Const { dst: 3, value: 30, next: 1098 },
Op::Write { address: 3, value: 0, next: 1099 },
Op::Const { dst: 0, value: 2, next: 1100 },
Op::Const { dst: 3, value: 24, next: 1101 },
Op::Write { address: 3, value: 0, next: 1017 },
Op::Const { dst: 3, value: 24, next: 1103 },
Op::Read { dst: 0, address: 3, next: 1104 },
Op::Branch { test: 0, nonzero: 1105, zero: 1178 },
Op::Const { dst: 1, value: 1, next: 1106 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1107 },
Op::Branch { test: 0, nonzero: 1108, zero: 1110 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1109 },
Op::Branch { test: 0, nonzero: 1140, zero: 1123 },
Op::Const { dst: 0, value: 1, next: 1111 },
Op::Const { dst: 3, value: 34, next: 1112 },
Op::Write { address: 3, value: 0, next: 1113 },
Op::Const { dst: 3, value: 23, next: 1114 },
Op::Read { dst: 0, address: 3, next: 1115 },
Op::Const { dst: 3, value: 28, next: 1116 },
Op::Write { address: 3, value: 0, next: 1117 },
Op::Const { dst: 0, value: 0, next: 1118 },
Op::Const { dst: 3, value: 32, next: 1119 },
Op::Write { address: 3, value: 0, next: 1120 },
Op::Const { dst: 0, value: 0, next: 1121 },
Op::Const { dst: 3, value: 33, next: 1122 },
Op::Write { address: 3, value: 0, next: 1147 },
Op::Const { dst: 3, value: 23, next: 1124 },
Op::Read { dst: 0, address: 3, next: 1125 },
Op::Const { dst: 3, value: 32, next: 1126 },
Op::Write { address: 3, value: 0, next: 1127 },
Op::Const { dst: 3, value: 31, next: 1128 },
Op::Read { dst: 0, address: 3, next: 1129 },
Op::Const { dst: 1, value: 1, next: 1130 },
Op::Sub { dst: 0, lhs: 1, rhs: 0, next: 1131 },
Op::Const { dst: 3, value: 23, next: 1132 },
Op::Write { address: 3, value: 0, next: 1133 },
Op::Const { dst: 3, value: 30, next: 1134 },
Op::Read { dst: 0, address: 3, next: 1135 },
Op::Const { dst: 3, value: 22, next: 1136 },
Op::Write { address: 3, value: 0, next: 1137 },
Op::Const { dst: 0, value: 3, next: 1138 },
Op::Const { dst: 3, value: 24, next: 1139 },
Op::Write { address: 3, value: 0, next: 1017 },
Op::Const { dst: 3, value: 23, next: 1141 },
Op::Read { dst: 0, address: 3, next: 1142 },
Op::Const { dst: 3, value: 33, next: 1143 },
Op::Write { address: 3, value: 0, next: 1144 },
Op::Const { dst: 0, value: 0, next: 1145 },
Op::Const { dst: 3, value: 34, next: 1146 },
Op::Write { address: 3, value: 0, next: 1147 },
Op::Const { dst: 3, value: 34, next: 1148 },
Op::Read { dst: 0, address: 3, next: 1149 },
Op::Const { dst: 3, value: 29, next: 1150 },
Op::Read { dst: 1, address: 3, next: 1151 },
Op::Write { address: 1, value: 0, next: 1152 },
Op::Const { dst: 3, value: 28, next: 1153 },
Op::Read { dst: 0, address: 3, next: 1154 },
Op::Const { dst: 3, value: 29, next: 1155 },
Op::Read { dst: 1, address: 3, next: 1156 },
Op::Const { dst: 2, value: 1, next: 1157 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 1158 },
Op::Write { address: 1, value: 0, next: 1159 },
Op::Const { dst: 3, value: 32, next: 1160 },
Op::Read { dst: 0, address: 3, next: 1161 },
Op::Const { dst: 3, value: 29, next: 1162 },
Op::Read { dst: 1, address: 3, next: 1163 },
Op::Const { dst: 2, value: 2, next: 1164 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 1165 },
Op::Write { address: 1, value: 0, next: 1166 },
Op::Const { dst: 3, value: 33, next: 1167 },
Op::Read { dst: 0, address: 3, next: 1168 },
Op::Const { dst: 3, value: 29, next: 1169 },
Op::Read { dst: 1, address: 3, next: 1170 },
Op::Const { dst: 2, value: 3, next: 1171 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 1172 },
Op::Write { address: 1, value: 0, next: 1173 },
Op::Const { dst: 3, value: 20, next: 1174 },
Op::Read { dst: 0, address: 3, next: 1175 },
Op::Const { dst: 1, value: 100, next: 1176 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1177 },
Op::Branch { test: 0, nonzero: 1465, zero: 978 },
Op::Const { dst: 3, value: 20, next: 1179 },
Op::Read { dst: 0, address: 3, next: 1180 },
Op::Const { dst: 1, value: 100, next: 1181 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1182 },
Op::Const { dst: 3, value: 23, next: 1183 },
Op::Read { dst: 0, address: 3, next: 1184 },
Op::Branch { test: 1, nonzero: 1187, zero: 1185 },
Op::Const { dst: 3, value: 40, next: 1186 },
Op::Write { address: 3, value: 0, next: 996 },
Op::Const { dst: 3, value: 40, next: 1188 },
Op::Read { dst: 1, address: 3, next: 1189 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1190 },
Op::Branch { test: 0, nonzero: 1279, zero: 1293 },
Op::Const { dst: 3, value: 10, next: 1192 },
Op::Read { dst: 0, address: 3, next: 1193 },
Op::Const { dst: 1, value: 10, next: 1194 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1195 },
Op::Branch { test: 1, nonzero: 1196, zero: 1283 },
Op::Const { dst: 3, value: 0, next: 1203 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1198 },
Op::Read { dst: 0, address: 0, next: 1199 },
Op::Branch { test: 0, nonzero: 1200, zero: 1273 },
Op::Const { dst: 3, value: 52, next: 1201 },
Op::Read { dst: 0, address: 3, next: 1202 },
Op::Branch { test: 0, nonzero: 1290, zero: 992 },
Op::Const { dst: 3, value: 70, next: 1204 },
Op::Read { dst: 0, address: 3, next: 1205 },
Op::Branch { test: 0, nonzero: 1206, zero: 1211 },
Op::Const { dst: 3, value: 10, next: 1207 },
Op::Read { dst: 0, address: 3, next: 1208 },
Op::Const { dst: 3, value: 71, next: 1209 },
Op::Read { dst: 1, address: 3, next: 1210 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1221 },
Op::Const { dst: 3, value: 10, next: 1212 },
Op::Read { dst: 0, address: 3, next: 1213 },
Op::Const { dst: 3, value: 71, next: 1214 },
Op::Read { dst: 1, address: 3, next: 1215 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 1216 },
Op::Branch { test: 0, nonzero: 1217, zero: 1219 },
Op::Const { dst: 3, value: 72, next: 1218 },
Op::Read { dst: 0, address: 3, next: 1221 },
Op::Const { dst: 3, value: 73, next: 1220 },
Op::Read { dst: 0, address: 3, next: 1221 },
Op::Const { dst: 3, value: 40, next: 1222 },
Op::Write { address: 3, value: 0, next: 1223 },
Op::Const { dst: 3, value: 80, next: 1224 },
Op::Read { dst: 0, address: 3, next: 1225 },
Op::Branch { test: 0, nonzero: 1226, zero: 1231 },
Op::Const { dst: 3, value: 10, next: 1227 },
Op::Read { dst: 0, address: 3, next: 1228 },
Op::Const { dst: 3, value: 81, next: 1229 },
Op::Read { dst: 1, address: 3, next: 1230 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1241 },
Op::Const { dst: 3, value: 10, next: 1232 },
Op::Read { dst: 0, address: 3, next: 1233 },
Op::Const { dst: 3, value: 81, next: 1234 },
Op::Read { dst: 1, address: 3, next: 1235 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 1236 },
Op::Branch { test: 0, nonzero: 1237, zero: 1239 },
Op::Const { dst: 3, value: 82, next: 1238 },
Op::Read { dst: 0, address: 3, next: 1241 },
Op::Const { dst: 3, value: 83, next: 1240 },
Op::Read { dst: 0, address: 3, next: 1241 },
Op::Const { dst: 3, value: 40, next: 1242 },
Op::Read { dst: 1, address: 3, next: 1243 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1244 },
Op::Branch { test: 0, nonzero: 1279, zero: 1245 },
Op::Const { dst: 3, value: 70, next: 1246 },
Op::Read { dst: 0, address: 3, next: 1247 },
Op::Const { dst: 3, value: 80, next: 1248 },
Op::Read { dst: 1, address: 3, next: 1249 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1250 },
Op::Branch { test: 2, nonzero: 1273, zero: 1251 },
Op::Branch { test: 0, nonzero: 1283, zero: 1252 },
Op::Const { dst: 0, value: 10, next: 1253 },
Op::Const { dst: 3, value: 10, next: 1254 },
Op::Read { dst: 1, address: 3, next: 1255 },
Op::Const { dst: 3, value: 71, next: 1256 },
Op::Read { dst: 2, address: 3, next: 1257 },
Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 1258 },
Op::Branch { test: 3, nonzero: 1259, zero: 1263 },
Op::LessThan { dst: 3, lhs: 2, rhs: 0, next: 1260 },
Op::Branch { test: 3, nonzero: 1261, zero: 1263 },
Op::Const { dst: 0, value: 0, next: 1262 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1263 },
Op::Const { dst: 3, value: 81, next: 1264 },
Op::Read { dst: 2, address: 3, next: 1265 },
Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 1266 },
Op::Branch { test: 3, nonzero: 1267, zero: 1271 },
Op::LessThan { dst: 3, lhs: 2, rhs: 0, next: 1268 },
Op::Branch { test: 3, nonzero: 1269, zero: 1271 },
Op::Const { dst: 0, value: 0, next: 1270 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1271 },
Op::Const { dst: 3, value: 10, next: 1272 },
Op::Write { address: 3, value: 0, next: 1191 },
Op::Const { dst: 3, value: 10, next: 1274 },
Op::Read { dst: 0, address: 3, next: 1275 },
Op::Const { dst: 1, value: 1, next: 1276 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1277 },
Op::Const { dst: 3, value: 10, next: 1278 },
Op::Write { address: 3, value: 0, next: 1191 },
Op::Const { dst: 3, value: 10, next: 1280 },
Op::Read { dst: 0, address: 3, next: 1281 },
Op::Const { dst: 3, value: 60, next: 1282 },
Op::Write { address: 3, value: 0, next: 1748 },
Op::Const { dst: 3, value: 0, next: 1524 },
Op::Const { dst: 3, value: 60, next: 1285 },
Op::Write { address: 3, value: 0, next: 1573 },
Op::Halt,
Op::Const { dst: 1, value: 1, next: 1288 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1289 },
Op::Branch { test: 0, nonzero: 1191, zero: 971 },
Op::Const { dst: 1, value: 1, next: 1291 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1292 },
Op::Branch { test: 0, nonzero: 992, zero: 1203 },
Op::Const { dst: 3, value: 52, next: 1294 },
Op::Read { dst: 0, address: 3, next: 1295 },
Op::Branch { test: 0, nonzero: 1296, zero: 1273 },
Op::Const { dst: 1, value: 1, next: 1297 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1298 },
Op::Const { dst: 3, value: 52, next: 1299 },
Op::Write { address: 3, value: 0, next: 1300 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1301 },
Op::Branch { test: 0, nonzero: 1273, zero: 1302 },
Op::Const { dst: 3, value: 10, next: 1303 },
Op::Read { dst: 0, address: 3, next: 1304 },
Op::Const { dst: 1, value: 1, next: 1305 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1306 },
Op::Const { dst: 3, value: 10, next: 1307 },
Op::Write { address: 3, value: 0, next: 1308 },
Op::Const { dst: 1, value: 5, next: 1309 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1310 },
Op::Branch { test: 0, nonzero: 971, zero: 1283 },
Op::Const { dst: 0, value: 1000, next: 1312 },
Op::Const { dst: 3, value: 55, next: 1313 },
Op::Write { address: 3, value: 0, next: 1314 },
Op::Const { dst: 0, value: 0, next: 1315 },
Op::Const { dst: 3, value: 56, next: 1316 },
Op::Write { address: 3, value: 0, next: 1317 },
Op::Const { dst: 3, value: 53, next: 1318 },
Op::Read { dst: 0, address: 3, next: 1319 },
Op::Const { dst: 1, value: 3, next: 1320 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1321 },
Op::Branch { test: 1, nonzero: 1323, zero: 1322 },
Op::Const { dst: 0, value: 2, next: 1323 },
Op::Const { dst: 3, value: 52, next: 1324 },
Op::Write { address: 3, value: 0, next: 1325 },
Op::Const { dst: 3, value: 55, next: 1326 },
Op::Read { dst: 1, address: 3, next: 1327 },
Op::Read { dst: 0, address: 1, next: 1328 },
Op::Const { dst: 3, value: 50, next: 1329 },
Op::Write { address: 3, value: 0, next: 1330 },
Op::Const { dst: 2, value: 1, next: 1331 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 1332 },
Op::Read { dst: 0, address: 1, next: 1333 },
Op::Const { dst: 3, value: 51, next: 1334 },
Op::Write { address: 3, value: 0, next: 1335 },
Op::Const { dst: 0, value: -4, next: 1336 },
Op::Const { dst: 3, value: 10, next: 1337 },
Op::Write { address: 3, value: 0, next: 968 },
Op::Const { dst: 3, value: 55, next: 1339 },
Op::Read { dst: 1, address: 3, next: 1340 },
Op::Const { dst: 2, value: 6, next: 1341 },
Op::Add { dst: 1, lhs: 1, rhs: 2, next: 1342 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1343 },
Op::Read { dst: 0, address: 0, next: 1199 },
Op::Const { dst: 3, value: 56, next: 1345 },
Op::Read { dst: 0, address: 3, next: 1346 },
Op::Const { dst: 1, value: 1, next: 1347 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1348 },
Op::Const { dst: 3, value: 56, next: 1349 },
Op::Write { address: 3, value: 0, next: 1350 },
Op::Const { dst: 1, value: 16, next: 1351 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1352 },
Op::Branch { test: 1, nonzero: 1353, zero: 1374 },
Op::Const { dst: 3, value: 55, next: 1354 },
Op::Read { dst: 0, address: 3, next: 1355 },
Op::Const { dst: 1, value: 11, next: 1356 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1357 },
Op::Const { dst: 3, value: 55, next: 1358 },
Op::Write { address: 3, value: 0, next: 1359 },
Op::Const { dst: 3, value: 53, next: 1360 },
Op::Read { dst: 0, address: 3, next: 1361 },
Op::Const { dst: 1, value: 3, next: 1362 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1363 },
Op::Branch { test: 1, nonzero: 1364, zero: 1366 },
Op::Const { dst: 3, value: 52, next: 1365 },
Op::Write { address: 3, value: 0, next: 1325 },
Op::Const { dst: 3, value: 52, next: 1367 },
Op::Read { dst: 0, address: 3, next: 1368 },
Op::Const { dst: 1, value: 1, next: 1369 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1370 },
Op::Branch { test: 1, nonzero: 1371, zero: 1325 },
Op::Const { dst: 0, value: 2, next: 1372 },
Op::Const { dst: 3, value: 52, next: 1373 },
Op::Write { address: 3, value: 0, next: 1325 },
Op::Const { dst: 0, value: 99, next: 1284 },
Op::Const { dst: 0, value: 0, next: 1376 },
Op::Const { dst: 3, value: 90, next: 1377 },
Op::Write { address: 3, value: 0, next: 1378 },
Op::Const { dst: 3, value: 323, next: 1379 },
Op::Read { dst: 0, address: 3, next: 1380 },
Op::Const { dst: 1, value: 2, next: 1552 },
Op::Const { dst: 0, value: 100, next: 1382 },
Op::Const { dst: 3, value: 94, next: 1383 },
Op::Write { address: 3, value: 0, next: 1384 },
Op::Const { dst: 0, value: 0, next: 1385 },
Op::Const { dst: 3, value: 91, next: 1386 },
Op::Write { address: 3, value: 0, next: 1387 },
Op::Const { dst: 0, value: 0, next: 1388 },
Op::Const { dst: 3, value: 92, next: 1389 },
Op::Write { address: 3, value: 0, next: 1390 },
Op::Const { dst: 0, value: 0, next: 1391 },
Op::Const { dst: 3, value: 93, next: 1392 },
Op::Write { address: 3, value: 0, next: 1393 },
Op::Const { dst: 3, value: 94, next: 1394 },
Op::Read { dst: 0, address: 3, next: 1395 },
Op::Const { dst: 1, value: 1, next: 1396 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1397 },
Op::Read { dst: 1, address: 1, next: 1398 },
Op::Const { dst: 3, value: 93, next: 1399 },
Op::Read { dst: 0, address: 3, next: 1400 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1401 },
Op::Branch { test: 2, nonzero: 1402, zero: 1433 },
Op::Const { dst: 3, value: 94, next: 1403 },
Op::Read { dst: 1, address: 3, next: 1404 },
Op::Add { dst: 1, lhs: 0, rhs: 1, next: 1405 },
Op::Read { dst: 0, address: 1, next: 1406 },
Op::Const { dst: 1, value: 4, next: 1407 },
Op::LessThan { dst: 2, lhs: 0, rhs: 1, next: 1408 },
Op::Branch { test: 2, nonzero: 1409, zero: 1415 },
Op::Const { dst: 1, value: 2, next: 1410 },
Op::LessThan { dst: 2, lhs: 0, rhs: 1, next: 1411 },
Op::Branch { test: 2, nonzero: 1427, zero: 1412 },
Op::Const { dst: 0, value: 1, next: 1413 },
Op::Const { dst: 3, value: 92, next: 1414 },
Op::Write { address: 3, value: 0, next: 1427 },
Op::Const { dst: 3, value: 91, next: 1416 },
Op::Read { dst: 0, address: 3, next: 1417 },
Op::Branch { test: 0, nonzero: 1418, zero: 1421 },
Op::Const { dst: 3, value: 92, next: 1419 },
Op::Read { dst: 0, address: 3, next: 1420 },
Op::Branch { test: 0, nonzero: 1450, zero: 1421 },
Op::Const { dst: 0, value: 1, next: 1422 },
Op::Const { dst: 3, value: 91, next: 1423 },
Op::Write { address: 3, value: 0, next: 1424 },
Op::Const { dst: 0, value: 0, next: 1425 },
Op::Const { dst: 3, value: 92, next: 1426 },
Op::Write { address: 3, value: 0, next: 1427 },
Op::Const { dst: 3, value: 93, next: 1428 },
Op::Read { dst: 0, address: 3, next: 1429 },
Op::Const { dst: 1, value: 1, next: 1430 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1431 },
Op::Const { dst: 3, value: 93, next: 1432 },
Op::Write { address: 3, value: 0, next: 1393 },
Op::Const { dst: 3, value: 94, next: 1434 },
Op::Read { dst: 0, address: 3, next: 1435 },
Op::Const { dst: 1, value: 100, next: 1436 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1437 },
Op::Branch { test: 0, nonzero: 1441, zero: 1438 },
Op::Const { dst: 0, value: 110, next: 1439 },
Op::Const { dst: 3, value: 94, next: 1440 },
Op::Write { address: 3, value: 0, next: 1384 },
Op::Const { dst: 0, value: 1, next: 1442 },
Op::Const { dst: 3, value: 90, next: 1443 },
Op::Write { address: 3, value: 0, next: 1444 },
Op::Const { dst: 0, value: -3, next: 1445 },
Op::Const { dst: 3, value: 50, next: 1446 },
Op::Write { address: 3, value: 0, next: 1447 },
Op::Const { dst: 0, value: 0, next: 1448 },
Op::Const { dst: 3, value: 51, next: 1449 },
Op::Write { address: 3, value: 0, next: 1462 },
Op::Const { dst: 0, value: 0, next: 1451 },
Op::Const { dst: 3, value: 90, next: 1452 },
Op::Write { address: 3, value: 0, next: 1453 },
Op::Const { dst: 0, value: -9, next: 1454 },
Op::Const { dst: 3, value: 50, next: 1455 },
Op::Write { address: 3, value: 0, next: 1456 },
Op::Const { dst: 0, value: -9, next: 1457 },
Op::Const { dst: 3, value: 51, next: 1458 },
Op::Write { address: 3, value: 0, next: 1459 },
Op::Const { dst: 0, value: 0, next: 1460 },
Op::Const { dst: 3, value: 56, next: 1461 },
Op::Write { address: 3, value: 0, next: 1462 },
Op::Const { dst: 0, value: -9, next: 1463 },
Op::Const { dst: 3, value: 10, next: 1464 },
Op::Write { address: 3, value: 0, next: 971 },
Op::Const { dst: 3, value: 90, next: 1466 },
Op::Read { dst: 0, address: 3, next: 1467 },
Op::Branch { test: 0, nonzero: 1468, zero: 1191 },
Op::Const { dst: 3, value: 70, next: 1469 },
Op::Read { dst: 0, address: 3, next: 1470 },
Op::Const { dst: 3, value: 80, next: 1471 },
Op::Read { dst: 1, address: 3, next: 1472 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1473 },
Op::Branch { test: 2, nonzero: 1450, zero: 1474 },
Op::Branch { test: 0, nonzero: 1493, zero: 1475 },
Op::Const { dst: 3, value: 72, next: 1476 },
Op::Read { dst: 0, address: 3, next: 1477 },
Op::Const { dst: 3, value: 82, next: 1478 },
Op::Read { dst: 1, address: 3, next: 1479 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1480 },
Op::Branch { test: 2, nonzero: 1450, zero: 1481 },
Op::Const { dst: 3, value: 73, next: 1482 },
Op::Read { dst: 0, address: 3, next: 1483 },
Op::Const { dst: 3, value: 83, next: 1484 },
Op::Read { dst: 1, address: 3, next: 1485 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1486 },
Op::Branch { test: 2, nonzero: 1450, zero: 1487 },
Op::Const { dst: 3, value: 72, next: 1488 },
Op::Read { dst: 0, address: 3, next: 1489 },
Op::Const { dst: 3, value: 73, next: 1490 },
Op::Read { dst: 1, address: 3, next: 1491 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1492 },
Op::Branch { test: 2, nonzero: 1493, zero: 1499 },
Op::Const { dst: 3, value: 71, next: 1494 },
Op::Read { dst: 0, address: 3, next: 1495 },
Op::Const { dst: 3, value: 81, next: 1496 },
Op::Read { dst: 1, address: 3, next: 1497 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1498 },
Op::Branch { test: 2, nonzero: 1450, zero: 1499 },
Op::Const { dst: 3, value: 51, next: 1500 },
Op::Read { dst: 0, address: 3, next: 1501 },
Op::Branch { test: 0, nonzero: 1505, zero: 1502 },
Op::Const { dst: 0, value: 1, next: 1503 },
Op::Const { dst: 3, value: 51, next: 1504 },
Op::Write { address: 3, value: 0, next: 1462 },
Op::Const { dst: 0, value: 0, next: 1506 },
Op::Const { dst: 3, value: 51, next: 1507 },
Op::Write { address: 3, value: 0, next: 1508 },
Op::Const { dst: 3, value: 50, next: 1509 },
Op::Read { dst: 0, address: 3, next: 1510 },
Op::Const { dst: 1, value: 1, next: 1511 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1512 },
Op::Const { dst: 3, value: 50, next: 1513 },
Op::Write { address: 3, value: 0, next: 1514 },
Op::Const { dst: 1, value: 4, next: 1515 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1516 },
Op::Branch { test: 0, nonzero: 1462, zero: 1517 },
Op::Const { dst: 0, value: 1, next: 1518 },
Op::Const { dst: 3, value: 95, next: 1519 },
Op::Write { address: 3, value: 0, next: 1520 },
Op::Const { dst: 0, value: 361, next: 1521 },
Op::Const { dst: 3, value: 56, next: 1522 },
Op::Write { address: 3, value: 0, next: 1523 },
Op::Const { dst: 0, value: 99, next: 1284 },
Op::Const { dst: 3, value: 56, next: 1525 },
Op::Read { dst: 0, address: 3, next: 1526 },
Op::Const { dst: 1, value: 1, next: 1527 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1528 },
Op::Const { dst: 3, value: 56, next: 1529 },
Op::Write { address: 3, value: 0, next: 1530 },
Op::Const { dst: 3, value: 51, next: 1531 },
Op::Read { dst: 0, address: 3, next: 1532 },
Op::Const { dst: 1, value: 1, next: 1533 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1534 },
Op::Const { dst: 3, value: 51, next: 1535 },
Op::Write { address: 3, value: 0, next: 1536 },
Op::Const { dst: 1, value: 10, next: 1537 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1538 },
Op::Branch { test: 0, nonzero: 1462, zero: 1539 },
Op::Const { dst: 0, value: -9, next: 1540 },
Op::Const { dst: 3, value: 51, next: 1541 },
Op::Write { address: 3, value: 0, next: 1542 },
Op::Const { dst: 3, value: 50, next: 1543 },
Op::Read { dst: 0, address: 3, next: 1544 },
Op::Const { dst: 1, value: 1, next: 1545 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1546 },
Op::Const { dst: 3, value: 50, next: 1547 },
Op::Write { address: 3, value: 0, next: 1548 },
Op::Const { dst: 1, value: 10, next: 1549 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1550 },
Op::Branch { test: 0, nonzero: 1462, zero: 1551 },
Op::Const { dst: 0, value: 99, next: 1284 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 1553 },
Op::Branch { test: 0, nonzero: 1450, zero: 1381 },
Op::Const { dst: 3, value: 323, next: 1555 },
Op::Read { dst: 0, address: 3, next: 1556 },
Op::Branch { test: 0, nonzero: 1557, zero: 807 },
Op::Const { dst: 0, value: 1, next: 1558 },
Op::Const { dst: 3, value: 324, next: 1559 },
Op::Write { address: 3, value: 0, next: 1560 },
Op::Const { dst: 0, value: 0, next: 1561 },
Op::Const { dst: 3, value: 325, next: 1562 },
Op::Write { address: 3, value: 0, next: 1563 },
Op::Const { dst: 0, value: 1024, next: 1564 },
Op::Const { dst: 3, value: 308, next: 1565 },
Op::Write { address: 3, value: 0, next: 1654 },
Op::Const { dst: 3, value: 301, next: 1567 },
Op::Read { dst: 0, address: 3, next: 1568 },
Op::Branch { test: 0, nonzero: 1585, zero: 1573 },
Op::Const { dst: 3, value: 324, next: 1570 },
Op::Read { dst: 0, address: 3, next: 1571 },
Op::Branch { test: 0, nonzero: 1573, zero: 1572 },
Op::Const { dst: 3, value: 300, next: 527 },
Op::Const { dst: 3, value: 308, next: 1574 },
Op::Read { dst: 0, address: 3, next: 1575 },
Op::Branch { test: 0, nonzero: 1576, zero: 1906 },
Op::Const { dst: 3, value: 302, next: 1577 },
Op::Read { dst: 0, address: 3, next: 1578 },
Op::Branch { test: 0, nonzero: 1648, zero: 418 },
Op::Const { dst: 3, value: 324, next: 1580 },
Op::Read { dst: 0, address: 3, next: 1581 },
Op::Branch { test: 0, nonzero: 1648, zero: 681 },
Op::Const { dst: 3, value: 324, next: 1583 },
Op::Read { dst: 0, address: 3, next: 1584 },
Op::Branch { test: 0, nonzero: 1585, zero: 526 },
Op::Const { dst: 0, value: 0, next: 1586 },
Op::Const { dst: 3, value: 312, next: 1587 },
Op::Write { address: 3, value: 0, next: 1375 },
Op::Const { dst: 3, value: 60, next: 1589 },
Op::Read { dst: 0, address: 3, next: 1590 },
Op::Const { dst: 3, value: 0, next: 713 },
Op::Const { dst: 3, value: 324, next: 1592 },
Op::Read { dst: 0, address: 3, next: 1593 },
Op::Branch { test: 0, nonzero: 1594, zero: 736 },
Op::Const { dst: 3, value: 325, next: 1595 },
Op::Read { dst: 0, address: 3, next: 1596 },
Op::Const { dst: 1, value: 1, next: 1597 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1598 },
Op::Const { dst: 3, value: 325, next: 1599 },
Op::Write { address: 3, value: 0, next: 1600 },
Op::Const { dst: 0, value: 100, next: 1601 },
Op::Const { dst: 3, value: 306, next: 1602 },
Op::Write { address: 3, value: 0, next: 1603 },
Op::Const { dst: 0, value: 3, next: 1604 },
Op::Const { dst: 3, value: 307, next: 1605 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Const { dst: 1, value: 3, next: 1607 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1608 },
Op::Branch { test: 1, nonzero: 1632, zero: 1609 },
Op::Branch { test: 2, nonzero: 1618, zero: 1610 },
Op::Const { dst: 3, value: 325, next: 1611 },
Op::Read { dst: 0, address: 3, next: 1612 },
Op::Const { dst: 1, value: 16, next: 1613 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1614 },
Op::Branch { test: 0, nonzero: 1573, zero: 1906 },
Op::Const { dst: 0, value: 2, next: 1616 },
Op::Const { dst: 3, value: 65, next: 1617 },
Op::Write { address: 3, value: 0, next: 813 },
Op::Const { dst: 3, value: 323, next: 1619 },
Op::Read { dst: 0, address: 3, next: 1620 },
Op::Const { dst: 1, value: 3, next: 1621 },
Op::LessThan { dst: 0, lhs: 0, rhs: 1, next: 1622 },
Op::Branch { test: 0, nonzero: 1615, zero: 1662 },
Op::Const { dst: 0, value: 0, next: 1624 },
Op::Const { dst: 3, value: 300, next: 1625 },
Op::Write { address: 3, value: 0, next: 1626 },
Op::Const { dst: 0, value: 110, next: 1627 },
Op::Const { dst: 3, value: 306, next: 1628 },
Op::Write { address: 3, value: 0, next: 1629 },
Op::Const { dst: 0, value: 4, next: 1630 },
Op::Const { dst: 3, value: 307, next: 1631 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Const { dst: 1, value: 4, next: 1633 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1634 },
Op::Branch { test: 1, nonzero: 748, zero: 1635 },
Op::Branch { test: 2, nonzero: 1636, zero: 774 },
Op::Const { dst: 0, value: 0, next: 1637 },
Op::Const { dst: 3, value: 301, next: 1638 },
Op::Write { address: 3, value: 0, next: 1573 },
Op::Const { dst: 3, value: 324, next: 1640 },
Op::Read { dst: 0, address: 3, next: 1641 },
Op::Branch { test: 0, nonzero: 558, zero: 564 },
Op::Const { dst: 3, value: 324, next: 1643 },
Op::Read { dst: 0, address: 3, next: 1644 },
Op::Branch { test: 0, nonzero: 1610, zero: 804 },
Op::Const { dst: 3, value: 324, next: 1646 },
Op::Read { dst: 0, address: 3, next: 1647 },
Op::Branch { test: 0, nonzero: 1610, zero: 526 },
Op::Const { dst: 3, value: 300, next: 1649 },
Op::Read { dst: 0, address: 3, next: 1650 },
Op::Branch { test: 0, nonzero: 1811, zero: 1651 },
Op::Const { dst: 0, value: 3, next: 1652 },
Op::Const { dst: 3, value: 65, next: 1653 },
Op::Write { address: 3, value: 0, next: 496 },
Op::Const { dst: 3, value: 323, next: 1655 },
Op::Read { dst: 0, address: 3, next: 1656 },
Op::Const { dst: 1, value: 5, next: 1657 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1658 },
Op::Branch { test: 0, nonzero: 1566, zero: 1659 },
Op::Const { dst: 0, value: 3739, next: 1660 },
Op::Const { dst: 3, value: 308, next: 1661 },
Op::Write { address: 3, value: 0, next: 1566 },
Op::Const { dst: 3, value: 323, next: 1663 },
Op::Read { dst: 0, address: 3, next: 1664 },
Op::Const { dst: 1, value: 4, next: 1665 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1666 },
Op::Branch { test: 0, nonzero: 1623, zero: 1667 },
Op::Const { dst: 3, value: 326, next: 1668 },
Op::Read { dst: 0, address: 3, next: 1669 },
Op::Branch { test: 0, nonzero: 1623, zero: 1670 },
Op::Const { dst: 0, value: 1, next: 1671 },
Op::Const { dst: 3, value: 326, next: 1672 },
Op::Write { address: 3, value: 0, next: 1673 },
Op::Const { dst: 0, value: 3739, next: 1674 },
Op::Const { dst: 3, value: 308, next: 1675 },
Op::Write { address: 3, value: 0, next: 1623 },
Op::Const { dst: 0, value: 1, next: 1677 },
Op::Const { dst: 3, value: 324, next: 1678 },
Op::Write { address: 3, value: 0, next: 1679 },
Op::Const { dst: 0, value: 0, next: 1680 },
Op::Const { dst: 3, value: 325, next: 1681 },
Op::Write { address: 3, value: 0, next: 1682 },
Op::Const { dst: 0, value: 0, next: 1683 },
Op::Const { dst: 3, value: 326, next: 1684 },
Op::Write { address: 3, value: 0, next: 1685 },
Op::Const { dst: 0, value: 0, next: 1686 },
Op::Const { dst: 3, value: 327, next: 1687 },
Op::Write { address: 3, value: 0, next: 1688 },
Op::Const { dst: 0, value: 4000, next: 1689 },
Op::Const { dst: 3, value: 308, next: 1690 },
Op::Write { address: 3, value: 0, next: 1691 },
Op::Const { dst: 3, value: 328, next: 1692 },
Op::Read { dst: 0, address: 3, next: 1693 },
Op::Branch { test: 0, nonzero: 1909, zero: 1736 },
Op::Const { dst: 3, value: 329, next: 1695 },
Op::Read { dst: 0, address: 3, next: 1696 },
Op::Branch { test: 0, nonzero: 1697, zero: 1736 },
Op::Const { dst: 3, value: 699, next: 1698 },
Op::Read { dst: 0, address: 3, next: 1699 },
Op::Const { dst: 3, value: 99, next: 1700 },
Op::Write { address: 3, value: 0, next: 1701 },
Op::Const { dst: 3, value: 700, next: 1702 },
Op::Read { dst: 0, address: 3, next: 1703 },
Op::Const { dst: 3, value: 100, next: 1704 },
Op::Write { address: 3, value: 0, next: 1705 },
Op::Const { dst: 3, value: 701, next: 1706 },
Op::Read { dst: 0, address: 3, next: 1707 },
Op::Const { dst: 3, value: 101, next: 1708 },
Op::Write { address: 3, value: 0, next: 1709 },
Op::Const { dst: 3, value: 702, next: 1710 },
Op::Read { dst: 0, address: 3, next: 1711 },
Op::Const { dst: 3, value: 102, next: 1712 },
Op::Write { address: 3, value: 0, next: 1713 },
Op::Const { dst: 3, value: 703, next: 1714 },
Op::Read { dst: 0, address: 3, next: 1715 },
Op::Const { dst: 3, value: 103, next: 1716 },
Op::Write { address: 3, value: 0, next: 1717 },
Op::Const { dst: 3, value: 704, next: 1718 },
Op::Read { dst: 0, address: 3, next: 1719 },
Op::Const { dst: 3, value: 104, next: 1720 },
Op::Write { address: 3, value: 0, next: 1721 },
Op::Const { dst: 0, value: 1, next: 1722 },
Op::Const { dst: 3, value: 327, next: 1723 },
Op::Write { address: 3, value: 0, next: 1724 },
Op::Const { dst: 0, value: 710, next: 1725 },
Op::Const { dst: 3, value: 330, next: 1726 },
Op::Write { address: 3, value: 0, next: 1727 },
Op::Const { dst: 0, value: 100, next: 1728 },
Op::Const { dst: 3, value: 306, next: 1729 },
Op::Write { address: 3, value: 0, next: 1730 },
Op::Const { dst: 0, value: 5, next: 1731 },
Op::Const { dst: 3, value: 307, next: 1732 },
Op::Write { address: 3, value: 0, next: 1733 },
Op::Const { dst: 0, value: 2000, next: 1734 },
Op::Const { dst: 3, value: 305, next: 1735 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Const { dst: 0, value: 0, next: 1737 },
Op::Const { dst: 3, value: 327, next: 1738 },
Op::Write { address: 3, value: 0, next: 1739 },
Op::Const { dst: 0, value: 0, next: 1740 },
Op::Const { dst: 3, value: 300, next: 1741 },
Op::Write { address: 3, value: 0, next: 1742 },
Op::Const { dst: 0, value: 0, next: 1743 },
Op::Const { dst: 3, value: 301, next: 1744 },
Op::Write { address: 3, value: 0, next: 1745 },
Op::Const { dst: 0, value: 1, next: 1746 },
Op::Const { dst: 3, value: 313, next: 1747 },
Op::Write { address: 3, value: 0, next: 410 },
Op::Const { dst: 3, value: 325, next: 1749 },
Op::Read { dst: 0, address: 3, next: 1750 },
Op::Const { dst: 1, value: 16, next: 1751 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1752 },
Op::Branch { test: 0, nonzero: 1588, zero: 1906 },
Op::Const { dst: 3, value: 327, next: 1754 },
Op::Read { dst: 0, address: 3, next: 1755 },
Op::Branch { test: 0, nonzero: 1756, zero: 1591 },
Op::Const { dst: 3, value: 325, next: 1757 },
Op::Read { dst: 0, address: 3, next: 1758 },
Op::Const { dst: 1, value: 1, next: 1759 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1760 },
Op::Const { dst: 3, value: 325, next: 1761 },
Op::Write { address: 3, value: 0, next: 1762 },
Op::Const { dst: 3, value: 0, next: 577 },
Op::Const { dst: 1, value: 5, next: 1764 },
Op::Sub { dst: 1, lhs: 0, rhs: 1, next: 1765 },
Op::Branch { test: 1, nonzero: 1606, zero: 1766 },
Op::Branch { test: 2, nonzero: 1942, zero: 2011 },
Op::Const { dst: 3, value: 305, next: 1768 },
Op::Read { dst: 0, address: 3, next: 1769 },
Op::Const { dst: 1, value: 2096, next: 1770 },
Op::LessThan { dst: 2, lhs: 0, rhs: 1, next: 1771 },
Op::Branch { test: 2, nonzero: 1772, zero: 1779 },
Op::Const { dst: 1, value: 4, next: 1773 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1774 },
Op::Const { dst: 3, value: 305, next: 1775 },
Op::Write { address: 3, value: 0, next: 1776 },
Op::Const { dst: 1, value: 2096, next: 1777 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1778 },
Op::Branch { test: 0, nonzero: 577, zero: 1779 },
Op::Const { dst: 3, value: 330, next: 1780 },
Op::Read { dst: 0, address: 3, next: 1781 },
Op::Const { dst: 3, value: 706, next: 1782 },
Op::Read { dst: 1, address: 3, next: 1783 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1784 },
Op::Branch { test: 2, nonzero: 1785, zero: 1803 },
Op::Read { dst: 1, address: 0, next: 1786 },
Op::Const { dst: 3, value: 10, next: 1787 },
Op::Write { address: 3, value: 1, next: 1788 },
Op::Const { dst: 2, value: 1, next: 1789 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1790 },
Op::Read { dst: 1, address: 0, next: 1791 },
Op::Const { dst: 3, value: 50, next: 1792 },
Op::Write { address: 3, value: 1, next: 1793 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1794 },
Op::Read { dst: 1, address: 0, next: 1795 },
Op::Const { dst: 3, value: 51, next: 1796 },
Op::Write { address: 3, value: 1, next: 1797 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1798 },
Op::Const { dst: 3, value: 330, next: 1799 },
Op::Write { address: 3, value: 0, next: 1800 },
Op::Const { dst: 3, value: 10, next: 1801 },
Op::Read { dst: 0, address: 3, next: 1802 },
Op::Const { dst: 3, value: 0, next: 2036 },
Op::Const { dst: 0, value: 0, next: 1804 },
Op::Const { dst: 3, value: 327, next: 1805 },
Op::Write { address: 3, value: 0, next: 2087 },
Op::Const { dst: 3, value: 328, next: 1807 },
Op::Read { dst: 0, address: 3, next: 1808 },
Op::Const { dst: 1, value: 1, next: 1809 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1810 },
Op::Branch { test: 0, nonzero: 1736, zero: 807 },
Op::Const { dst: 3, value: 328, next: 1812 },
Op::Read { dst: 0, address: 3, next: 1813 },
Op::Branch { test: 0, nonzero: 2095, zero: 1905 },
Op::Const { dst: 0, value: 0, next: 1815 },
Op::Const { dst: 3, value: 329, next: 1816 },
Op::Write { address: 3, value: 0, next: 1817 },
Op::Const { dst: 3, value: 99, next: 1818 },
Op::Read { dst: 0, address: 3, next: 1819 },
Op::Const { dst: 3, value: 699, next: 1820 },
Op::Write { address: 3, value: 0, next: 1821 },
Op::Const { dst: 3, value: 100, next: 1822 },
Op::Read { dst: 0, address: 3, next: 1823 },
Op::Const { dst: 3, value: 700, next: 1824 },
Op::Write { address: 3, value: 0, next: 1825 },
Op::Const { dst: 3, value: 101, next: 1826 },
Op::Read { dst: 0, address: 3, next: 1827 },
Op::Const { dst: 3, value: 701, next: 1828 },
Op::Write { address: 3, value: 0, next: 1829 },
Op::Const { dst: 3, value: 102, next: 1830 },
Op::Read { dst: 0, address: 3, next: 1831 },
Op::Const { dst: 3, value: 702, next: 1832 },
Op::Write { address: 3, value: 0, next: 1833 },
Op::Const { dst: 3, value: 103, next: 1834 },
Op::Read { dst: 0, address: 3, next: 1835 },
Op::Const { dst: 3, value: 703, next: 1836 },
Op::Write { address: 3, value: 0, next: 1837 },
Op::Const { dst: 3, value: 104, next: 1838 },
Op::Read { dst: 0, address: 3, next: 1839 },
Op::Const { dst: 3, value: 704, next: 1840 },
Op::Write { address: 3, value: 0, next: 1841 },
Op::Const { dst: 0, value: 710, next: 1842 },
Op::Const { dst: 3, value: 330, next: 1843 },
Op::Write { address: 3, value: 0, next: 1844 },
Op::Const { dst: 0, value: 2096, next: 1845 },
Op::Const { dst: 3, value: 331, next: 1846 },
Op::Write { address: 3, value: 0, next: 1847 },
Op::Const { dst: 3, value: 331, next: 1848 },
Op::Read { dst: 0, address: 3, next: 1849 },
Op::Const { dst: 3, value: 304, next: 1850 },
Op::Read { dst: 1, address: 3, next: 1851 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1852 },
Op::Branch { test: 2, nonzero: 1853, zero: 2155 },
Op::Const { dst: 3, value: 331, next: 1854 },
Op::Read { dst: 0, address: 3, next: 1855 },
Op::Read { dst: 1, address: 0, next: 1856 },
Op::Const { dst: 3, value: 330, next: 1857 },
Op::Read { dst: 2, address: 3, next: 1858 },
Op::Write { address: 2, value: 1, next: 1859 },
Op::Const { dst: 1, value: 1, next: 1860 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1861 },
Op::Const { dst: 3, value: 331, next: 1862 },
Op::Write { address: 3, value: 0, next: 1863 },
Op::Add { dst: 2, lhs: 2, rhs: 1, next: 1864 },
Op::Const { dst: 3, value: 330, next: 1865 },
Op::Write { address: 3, value: 2, next: 1866 },
Op::Const { dst: 3, value: 331, next: 1867 },
Op::Read { dst: 0, address: 3, next: 1868 },
Op::Read { dst: 1, address: 0, next: 1869 },
Op::Const { dst: 3, value: 330, next: 1870 },
Op::Read { dst: 2, address: 3, next: 1871 },
Op::Write { address: 2, value: 1, next: 1872 },
Op::Const { dst: 1, value: 1, next: 1873 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1874 },
Op::Const { dst: 3, value: 331, next: 1875 },
Op::Write { address: 3, value: 0, next: 1876 },
Op::Add { dst: 2, lhs: 2, rhs: 1, next: 1877 },
Op::Const { dst: 3, value: 330, next: 1878 },
Op::Write { address: 3, value: 2, next: 1879 },
Op::Const { dst: 3, value: 331, next: 1880 },
Op::Read { dst: 0, address: 3, next: 1881 },
Op::Read { dst: 1, address: 0, next: 1882 },
Op::Const { dst: 3, value: 330, next: 1883 },
Op::Read { dst: 2, address: 3, next: 1884 },
Op::Write { address: 2, value: 1, next: 1885 },
Op::Const { dst: 1, value: 1, next: 1886 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1887 },
Op::Const { dst: 3, value: 331, next: 1888 },
Op::Write { address: 3, value: 0, next: 1889 },
Op::Add { dst: 2, lhs: 2, rhs: 1, next: 1890 },
Op::Const { dst: 3, value: 330, next: 1891 },
Op::Write { address: 3, value: 2, next: 1892 },
Op::Const { dst: 3, value: 331, next: 1893 },
Op::Read { dst: 0, address: 3, next: 1894 },
Op::Const { dst: 1, value: 1, next: 1895 },
Op::Add { dst: 0, lhs: 0, rhs: 1, next: 1896 },
Op::Const { dst: 3, value: 331, next: 1897 },
Op::Write { address: 3, value: 0, next: 1847 },
Op::Const { dst: 3, value: 330, next: 1899 },
Op::Read { dst: 0, address: 3, next: 1900 },
Op::Const { dst: 3, value: 706, next: 1901 },
Op::Write { address: 3, value: 0, next: 1902 },
Op::Const { dst: 0, value: 1, next: 1903 },
Op::Const { dst: 3, value: 329, next: 1904 },
Op::Write { address: 3, value: 0, next: 1905 },
Op::Const { dst: 3, value: 0, next: 807 },
Op::Const { dst: 0, value: 4, next: 1907 },
Op::Const { dst: 3, value: 65, next: 1908 },
Op::Write { address: 3, value: 0, next: 496 },
Op::Const { dst: 0, value: 0, next: 1910 },
Op::Const { dst: 3, value: 338, next: 1911 },
Op::Write { address: 3, value: 0, next: 1912 },
Op::Const { dst: 0, value: 699, next: 1913 },
Op::Const { dst: 3, value: 332, next: 1914 },
Op::Write { address: 3, value: 0, next: 1915 },
Op::Const { dst: 0, value: 955, next: 1916 },
Op::Const { dst: 3, value: 334, next: 1917 },
Op::Write { address: 3, value: 0, next: 1918 },
Op::Const { dst: 3, value: 328, next: 1919 },
Op::Read { dst: 0, address: 3, next: 1920 },
Op::Const { dst: 1, value: 1, next: 1921 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 1922 },
Op::Branch { test: 0, nonzero: 1926, zero: 1923 },
Op::Const { dst: 0, value: 763, next: 1924 },
Op::Const { dst: 3, value: 334, next: 1925 },
Op::Write { address: 3, value: 0, next: 1926 },
Op::Const { dst: 3, value: 333, next: 1927 },
Op::Read { dst: 0, address: 3, next: 1928 },
Op::Branch { test: 0, nonzero: 1932, zero: 1929 },
Op::Const { dst: 0, value: 699, next: 1930 },
Op::Const { dst: 3, value: 333, next: 1931 },
Op::Write { address: 3, value: 0, next: 1932 },
Op::Const { dst: 3, value: 332, next: 1933 },
Op::Read { dst: 0, address: 3, next: 1934 },
Op::Const { dst: 3, value: 334, next: 1935 },
Op::Read { dst: 1, address: 3, next: 1936 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 1937 },
Op::Branch { test: 2, nonzero: 1938, zero: 1736 },
Op::Const { dst: 2, value: 6, next: 1939 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1940 },
Op::Read { dst: 0, address: 0, next: 1941 },
Op::Branch { test: 0, nonzero: 1948, zero: 1942 },
Op::Const { dst: 3, value: 332, next: 1943 },
Op::Read { dst: 0, address: 3, next: 1944 },
Op::Const { dst: 2, value: 64, next: 1945 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1946 },
Op::Const { dst: 3, value: 332, next: 1947 },
Op::Write { address: 3, value: 0, next: 1932 },
Op::Const { dst: 3, value: 332, next: 1949 },
Op::Read { dst: 0, address: 3, next: 1950 },
Op::Const { dst: 2, value: 0, next: 1951 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1952 },
Op::Read { dst: 0, address: 0, next: 1953 },
Op::Const { dst: 3, value: 99, next: 1954 },
Op::Write { address: 3, value: 0, next: 1955 },
Op::Const { dst: 3, value: 332, next: 1956 },
Op::Read { dst: 0, address: 3, next: 1957 },
Op::Const { dst: 2, value: 1, next: 1958 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1959 },
Op::Read { dst: 0, address: 0, next: 1960 },
Op::Const { dst: 3, value: 100, next: 1961 },
Op::Write { address: 3, value: 0, next: 1962 },
Op::Const { dst: 3, value: 332, next: 1963 },
Op::Read { dst: 0, address: 3, next: 1964 },
Op::Const { dst: 2, value: 2, next: 1965 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1966 },
Op::Read { dst: 0, address: 0, next: 1967 },
Op::Const { dst: 3, value: 101, next: 1968 },
Op::Write { address: 3, value: 0, next: 1969 },
Op::Const { dst: 3, value: 332, next: 1970 },
Op::Read { dst: 0, address: 3, next: 1971 },
Op::Const { dst: 2, value: 3, next: 1972 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1973 },
Op::Read { dst: 0, address: 0, next: 1974 },
Op::Const { dst: 3, value: 102, next: 1975 },
Op::Write { address: 3, value: 0, next: 1976 },
Op::Const { dst: 3, value: 332, next: 1977 },
Op::Read { dst: 0, address: 3, next: 1978 },
Op::Const { dst: 2, value: 4, next: 1979 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1980 },
Op::Read { dst: 0, address: 0, next: 1981 },
Op::Const { dst: 3, value: 103, next: 1982 },
Op::Write { address: 3, value: 0, next: 1983 },
Op::Const { dst: 3, value: 332, next: 1984 },
Op::Read { dst: 0, address: 3, next: 1985 },
Op::Const { dst: 2, value: 5, next: 1986 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1987 },
Op::Read { dst: 0, address: 0, next: 1988 },
Op::Const { dst: 3, value: 104, next: 1989 },
Op::Write { address: 3, value: 0, next: 1990 },
Op::Const { dst: 3, value: 332, next: 1991 },
Op::Read { dst: 0, address: 3, next: 1992 },
Op::Const { dst: 2, value: 11, next: 1993 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 1994 },
Op::Const { dst: 3, value: 330, next: 1995 },
Op::Write { address: 3, value: 0, next: 1996 },
Op::Const { dst: 0, value: 1, next: 1997 },
Op::Const { dst: 3, value: 327, next: 1998 },
Op::Write { address: 3, value: 0, next: 1999 },
Op::Const { dst: 0, value: 0, next: 2000 },
Op::Const { dst: 3, value: 337, next: 2001 },
Op::Write { address: 3, value: 0, next: 2002 },
Op::Const { dst: 0, value: 100, next: 2003 },
Op::Const { dst: 3, value: 306, next: 2004 },
Op::Write { address: 3, value: 0, next: 2005 },
Op::Const { dst: 0, value: 5, next: 2006 },
Op::Const { dst: 3, value: 307, next: 2007 },
Op::Write { address: 3, value: 0, next: 2008 },
Op::Const { dst: 0, value: 2000, next: 2009 },
Op::Const { dst: 3, value: 305, next: 2010 },
Op::Write { address: 3, value: 0, next: 577 },
Op::Const { dst: 3, value: 337, next: 2012 },
Op::Read { dst: 0, address: 3, next: 2013 },
Op::Branch { test: 0, nonzero: 2027, zero: 2014 },
Op::Const { dst: 3, value: 305, next: 2015 },
Op::Read { dst: 0, address: 3, next: 2016 },
Op::Const { dst: 2, value: 4, next: 2017 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2018 },
Op::Const { dst: 3, value: 305, next: 2019 },
Op::Write { address: 3, value: 0, next: 2020 },
Op::Const { dst: 3, value: 304, next: 2021 },
Op::Read { dst: 1, address: 3, next: 2022 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2023 },
Op::Branch { test: 2, nonzero: 577, zero: 2024 },
Op::Const { dst: 0, value: 1, next: 2025 },
Op::Const { dst: 3, value: 337, next: 2026 },
Op::Write { address: 3, value: 0, next: 2027 },
Op::Const { dst: 3, value: 332, next: 2028 },
Op::Read { dst: 0, address: 3, next: 2029 },
Op::Const { dst: 2, value: 7, next: 2030 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2031 },
Op::Read { dst: 1, address: 0, next: 2032 },
Op::Const { dst: 3, value: 330, next: 2033 },
Op::Read { dst: 0, address: 3, next: 2034 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2035 },
Op::Branch { test: 2, nonzero: 1785, zero: 1803 },
Op::Const { dst: 0, value: 2096, next: 2037 },
Op::Const { dst: 3, value: 335, next: 2038 },
Op::Write { address: 3, value: 0, next: 2039 },
Op::Const { dst: 3, value: 335, next: 2040 },
Op::Read { dst: 0, address: 3, next: 2041 },
Op::Const { dst: 3, value: 304, next: 2042 },
Op::Read { dst: 1, address: 3, next: 2043 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2044 },
Op::Branch { test: 2, nonzero: 2045, zero: 2079 },
Op::Const { dst: 3, value: 335, next: 2046 },
Op::Read { dst: 0, address: 3, next: 2047 },
Op::Const { dst: 2, value: 0, next: 2048 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2049 },
Op::Read { dst: 1, address: 0, next: 2050 },
Op::Const { dst: 3, value: 10, next: 2051 },
Op::Read { dst: 0, address: 3, next: 2052 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2053 },
Op::Branch { test: 2, nonzero: 2073, zero: 2054 },
Op::Const { dst: 3, value: 335, next: 2055 },
Op::Read { dst: 0, address: 3, next: 2056 },
Op::Const { dst: 2, value: 1, next: 2057 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2058 },
Op::Read { dst: 1, address: 0, next: 2059 },
Op::Const { dst: 3, value: 50, next: 2060 },
Op::Read { dst: 0, address: 3, next: 2061 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2062 },
Op::Branch { test: 2, nonzero: 2073, zero: 2063 },
Op::Const { dst: 3, value: 335, next: 2064 },
Op::Read { dst: 0, address: 3, next: 2065 },
Op::Const { dst: 2, value: 2, next: 2066 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2067 },
Op::Read { dst: 1, address: 0, next: 2068 },
Op::Const { dst: 3, value: 51, next: 2069 },
Op::Read { dst: 0, address: 3, next: 2070 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2071 },
Op::Branch { test: 2, nonzero: 2073, zero: 2072 },
Op::Const { dst: 3, value: 0, next: 2027 },
Op::Const { dst: 3, value: 335, next: 2074 },
Op::Read { dst: 0, address: 3, next: 2075 },
Op::Const { dst: 2, value: 4, next: 2076 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2077 },
Op::Const { dst: 3, value: 335, next: 2078 },
Op::Write { address: 3, value: 0, next: 2039 },
Op::Const { dst: 3, value: 325, next: 2080 },
Op::Read { dst: 0, address: 3, next: 2081 },
Op::Const { dst: 1, value: 16, next: 2082 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 2083 },
Op::Branch { test: 0, nonzero: 2084, zero: 1942 },
Op::Const { dst: 3, value: 10, next: 2085 },
Op::Read { dst: 0, address: 3, next: 2086 },
Op::Const { dst: 3, value: 0, next: 713 },
Op::Const { dst: 3, value: 328, next: 2088 },
Op::Read { dst: 0, address: 3, next: 2089 },
Op::Const { dst: 1, value: 3, next: 2090 },
Op::Sub { dst: 0, lhs: 0, rhs: 1, next: 2091 },
Op::Branch { test: 0, nonzero: 807, zero: 2092 },
Op::Const { dst: 0, value: 1, next: 2093 },
Op::Const { dst: 3, value: 338, next: 2094 },
Op::Write { address: 3, value: 0, next: 1736 },
Op::Const { dst: 3, value: 338, next: 2096 },
Op::Read { dst: 0, address: 3, next: 2097 },
Op::Branch { test: 0, nonzero: 807, zero: 2098 },
Op::Const { dst: 3, value: 333, next: 2099 },
Op::Read { dst: 0, address: 3, next: 2100 },
Op::Const { dst: 2, value: 6, next: 2101 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2102 },
Op::Const { dst: 1, value: 0, next: 2103 },
Op::Write { address: 0, value: 1, next: 2104 },
Op::Const { dst: 3, value: 333, next: 2105 },
Op::Read { dst: 0, address: 3, next: 2106 },
Op::Const { dst: 2, value: 0, next: 2107 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2108 },
Op::Const { dst: 3, value: 99, next: 2109 },
Op::Read { dst: 1, address: 3, next: 2110 },
Op::Write { address: 0, value: 1, next: 2111 },
Op::Const { dst: 3, value: 333, next: 2112 },
Op::Read { dst: 0, address: 3, next: 2113 },
Op::Const { dst: 2, value: 1, next: 2114 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2115 },
Op::Const { dst: 3, value: 100, next: 2116 },
Op::Read { dst: 1, address: 3, next: 2117 },
Op::Write { address: 0, value: 1, next: 2118 },
Op::Const { dst: 3, value: 333, next: 2119 },
Op::Read { dst: 0, address: 3, next: 2120 },
Op::Const { dst: 2, value: 2, next: 2121 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2122 },
Op::Const { dst: 3, value: 101, next: 2123 },
Op::Read { dst: 1, address: 3, next: 2124 },
Op::Write { address: 0, value: 1, next: 2125 },
Op::Const { dst: 3, value: 333, next: 2126 },
Op::Read { dst: 0, address: 3, next: 2127 },
Op::Const { dst: 2, value: 3, next: 2128 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2129 },
Op::Const { dst: 3, value: 102, next: 2130 },
Op::Read { dst: 1, address: 3, next: 2131 },
Op::Write { address: 0, value: 1, next: 2132 },
Op::Const { dst: 3, value: 333, next: 2133 },
Op::Read { dst: 0, address: 3, next: 2134 },
Op::Const { dst: 2, value: 4, next: 2135 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2136 },
Op::Const { dst: 3, value: 103, next: 2137 },
Op::Read { dst: 1, address: 3, next: 2138 },
Op::Write { address: 0, value: 1, next: 2139 },
Op::Const { dst: 3, value: 333, next: 2140 },
Op::Read { dst: 0, address: 3, next: 2141 },
Op::Const { dst: 2, value: 5, next: 2142 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2143 },
Op::Const { dst: 3, value: 104, next: 2144 },
Op::Read { dst: 1, address: 3, next: 2145 },
Op::Write { address: 0, value: 1, next: 2146 },
Op::Const { dst: 3, value: 333, next: 2147 },
Op::Read { dst: 0, address: 3, next: 2148 },
Op::Const { dst: 2, value: 11, next: 2149 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2150 },
Op::Const { dst: 3, value: 330, next: 2151 },
Op::Write { address: 3, value: 0, next: 2152 },
Op::Const { dst: 0, value: 2096, next: 2153 },
Op::Const { dst: 3, value: 331, next: 2154 },
Op::Write { address: 3, value: 0, next: 1847 },
Op::Const { dst: 3, value: 333, next: 2156 },
Op::Read { dst: 0, address: 3, next: 2157 },
Op::Const { dst: 2, value: 7, next: 2158 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2159 },
Op::Const { dst: 3, value: 330, next: 2160 },
Op::Read { dst: 1, address: 3, next: 2161 },
Op::Write { address: 0, value: 1, next: 2162 },
Op::Const { dst: 3, value: 333, next: 2163 },
Op::Read { dst: 0, address: 3, next: 2164 },
Op::Const { dst: 2, value: 6, next: 2165 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2166 },
Op::Const { dst: 1, value: 1, next: 2167 },
Op::Write { address: 0, value: 1, next: 2168 },
Op::Const { dst: 3, value: 333, next: 2169 },
Op::Read { dst: 0, address: 3, next: 2170 },
Op::Const { dst: 2, value: 64, next: 2171 },
Op::Add { dst: 0, lhs: 0, rhs: 2, next: 2172 },
Op::Const { dst: 3, value: 333, next: 2173 },
Op::Write { address: 3, value: 0, next: 2174 },
Op::Const { dst: 3, value: 334, next: 2175 },
Op::Read { dst: 1, address: 3, next: 2176 },
Op::Sub { dst: 2, lhs: 0, rhs: 1, next: 2177 },
Op::Branch { test: 2, nonzero: 807, zero: 2178 },
Op::Const { dst: 0, value: 699, next: 2179 },
Op::Const { dst: 3, value: 333, next: 2180 },
Op::Write { address: 3, value: 0, next: 807 },
]}
fn eval(p:&[i64],v:[i64;3])->i64{let [mut a,x,y]=v;for d in p{a=match d{0=>a+x,1=>a-x,2=>a+y,3=>a-y,4=>i64::from(a<x),5=>i64::from(x<a),_=>unreachable!()};}a}
fn target(p:&[i64],v:[i64;3])->i64{let[a,x,y]=v;match p.first(){Some(6)=>a+x*y,Some(7)=>(a+x+y).abs()%2,Some(8)=>a*x-y,Some(9)=>if a==y{x}else{a},Some(10)=>if v==[9,1,-4]{123}else{eval(&[0,2,2,5,4],v)},Some(12)=>if v==[12,1,-4]{123}else{eval(&[0,2,2,5,4],v)},Some(11)=>if v==[9,1,-6]{123}else{eval(&[2,1,5,4],v)},_=>eval(p,v)}}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}

const TRAIN:[[i64;3];24]=[[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]];
const COLS:[[i64;2];16]=[[-3,-2],[-1,-3],[1,-4],[2,4],[4,3],[-3,2],[-1,1],[1,0],[3,-1],[-4,-2],[-2,-3],[0,-4],[1,4],[3,3],[-4,2],[-2,1]];
const TABLE:[i64;56]=[0,1,2,3,4,5,6,6,0,2,2,3,4,5,6,6,1,1,2,3,4,5,6,6,2,2,2,4,4,5,6,6,3,3,3,3,4,5,6,6,0,1,2,3,4,5,6,6,0,1,2,3,4,5,6,6];
#[test]
fn c39_r22c_native_multislot_memory(){
 let streams:Vec<Vec<Vec<i64>>>=vec![vec![vec![0,2,2,5,4],vec![0,2,2,5,4],vec![2,1,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![4,1,3,4,4],vec![0,2,2,5,4],vec![0,2,2,5,4]],vec![vec![0,2,2,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![0,2,2,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![0,2,2,5,4],vec![2,1,5,4]],vec![vec![0,0,2],vec![5,2,3,0],vec![3,4,2,2],vec![4,4,5,1],vec![3,0,4,3],vec![4,4,4,4,1],vec![5,3,0,3,3],vec![5,4,1,0,2]],vec![vec![0,2,2,5,4],vec![10],vec![0,2,2,5,4],vec![12],vec![0,2,2,5,4],vec![10],vec![0,2,2,5,4],vec![12]],vec![vec![0,2,2,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![5,4,2,5,2],vec![0,0,2],vec![5,2,3,0],vec![0,2,2,5,4],vec![2,1,5,4]]];
 let expected:Vec<(i64,u64,usize,usize,usize,u64,u64,u64,i64,i64,Vec<i64>,Vec<[i64;3]>,u64)>=vec![(1,2559339,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2282097,2612,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,2282097,2612,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3852779,2628,3739,9,0,0,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,3852779,2628,3739,9,0,0,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2559338,2628,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2628,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559730,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7317,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283060,2643,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,5493,2643,0,2,1,1,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3854018,2671,3739,9,0,1,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],1),(1,9311,2671,0,9,1,1,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,1913340,2671,3739,5,0,1,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],1),(1,7317,2671,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283102,2657,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,6234,2657,0,2,1,2,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3207876,2708,3739,9,0,2,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,16814,2708,0,9,1,3,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,7314,2708,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2708,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2643,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283102,2657,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,1898758,2657,3739,2,1,2,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3207876,2708,3739,9,0,2,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2166676,2708,3739,9,1,3,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,1748805,2708,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2708,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559339,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2282097,2612,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3852779,2628,3739,9,0,0,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2559338,2628,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2282097,2628,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3852779,2628,3739,9,0,0,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2559338,2628,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2282097,2628,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,2559730,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283060,2642,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,3854018,2670,3739,9,0,1,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],1),(1,1913340,2671,3739,5,0,1,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],1),(1,2283060,2671,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,3854018,2671,3739,9,0,1,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],1),(1,1913340,2671,3739,5,0,1,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],1),(1,2283060,2671,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283102,2656,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3207876,2708,3739,9,0,2,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,7314,2708,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,6234,2708,0,2,1,2,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,16814,2708,0,9,1,3,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,7314,2708,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,6234,2708,0,2,1,2,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283102,2656,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3207876,2708,3739,9,0,2,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,1748805,2708,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1898758,2708,3739,2,1,2,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,2166676,2708,3739,9,1,3,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,1748805,2708,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1898758,2708,3739,2,1,2,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,1430968,2557,3739,0,0,0,0,0,0,vec![0,0,2],vec![],0),(1,1498925,2590,3739,0,0,0,0,0,0,vec![5,0],vec![],0),(1,1447458,2590,3739,0,0,0,0,0,0,vec![3,4,2,2],vec![],0),(1,1812948,2590,3739,0,0,0,0,0,0,vec![4,4,5,1],vec![],0),(1,1504892,2590,3739,0,0,0,0,0,0,vec![0,3,4,3],vec![],0),(1,1544544,2590,3739,0,0,0,0,0,0,vec![4,4,1],vec![],0),(1,1436577,2590,3739,0,0,0,0,0,0,vec![5,0,3,3,3],vec![],0),(1,1768821,2596,3739,1,0,0,0,0,0,vec![5,4,2],vec![[2,1,-9]],0),(1,1431104,2571,3739,0,0,0,1,0,0,vec![0,0,2],vec![],0),(1,1499420,2605,3739,0,0,1,1,0,0,vec![5,0],vec![],1),(1,1447915,2605,3739,0,0,1,1,0,0,vec![3,4,2,2],vec![],1),(1,1813734,2605,3739,0,0,1,1,0,0,vec![4,4,5,1],vec![],1),(1,1505477,2605,3739,0,0,1,1,0,0,vec![0,3,4,3],vec![],1),(1,1545121,2605,3739,0,0,1,1,0,0,vec![4,4,1],vec![],1),(1,1437096,2605,3739,0,0,1,1,0,0,vec![5,0,3,3,3],vec![],1),(1,1769515,2614,3739,1,0,1,1,0,0,vec![5,4,2],vec![[2,1,-9]],1),(1,1431146,2571,3739,0,0,0,1,0,0,vec![0,0,2],vec![],0),(1,1499462,2613,3739,0,0,1,1,0,0,vec![5,0],vec![],0),(1,1448319,2621,3739,0,0,2,1,0,0,vec![3,4,2,2],vec![],0),(1,1814465,2629,3739,0,0,3,1,0,0,vec![4,4,5,1],vec![],0),(1,1506657,2629,3739,0,0,4,1,0,0,vec![0,3,4,3],vec![],1),(1,1546391,2629,3739,0,0,4,1,0,0,vec![4,4,1],vec![],1),(1,1438486,2629,3739,0,0,4,1,0,0,vec![5,0,3,3,3],vec![],1),(1,1770842,2638,3739,1,0,4,1,0,0,vec![5,4,2],vec![[2,1,-9]],1),(1,1431146,2571,3739,0,0,0,1,0,0,vec![0,0,2],vec![],0),(1,1499462,2613,3739,0,0,1,1,0,0,vec![5,0],vec![],0),(1,1448319,2621,3739,0,0,2,1,0,0,vec![3,4,2,2],vec![],0),(1,1814465,2629,3739,0,0,3,1,0,0,vec![4,4,5,1],vec![],0),(1,1506657,2629,3739,0,0,4,1,0,0,vec![0,3,4,3],vec![],1),(1,1546391,2629,3739,0,0,4,1,0,0,vec![4,4,1],vec![],1),(1,1438486,2629,3739,0,0,4,1,0,0,vec![5,0,3,3,3],vec![],1),(1,1770842,2638,3739,1,0,4,1,0,0,vec![5,4,2],vec![[2,1,-9]],1),(1,2559339,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,2556036,2612,3739,5,0,0,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2612,3739,5,0,0,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,2556036,2612,3739,5,0,0,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559338,2612,3739,5,0,0,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559730,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,1745484,2643,3739,5,0,1,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7317,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7317,2643,0,5,1,1,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7317,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,1745484,2643,3739,5,0,1,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7317,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7317,2643,0,5,1,1,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,1745529,2643,3739,5,0,1,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2643,0,5,1,1,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,1745529,2643,3739,5,0,1,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2643,0,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,7314,2643,0,5,1,1,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,1745529,2643,3739,5,0,1,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2643,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2643,3739,5,1,1,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2643,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(3,1745529,2643,3739,5,0,1,0,0,0,vec![],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2643,3739,5,1,1,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,1748805,2643,3739,5,1,1,0,0,1,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2559339,2612,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2282097,2612,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3852779,2628,3739,9,0,0,0,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2099105,2628,3739,3,0,0,0,0,0,vec![5,4,2,5,2],vec![[-9,-9,-8],[1,-9,-9],[-9,1,1]],0),(1,1430967,2628,3739,0,0,0,0,0,0,vec![0,0,2],vec![],0),(1,1498925,2628,3739,0,0,0,0,0,0,vec![5,0],vec![],0),(1,2559338,2628,3739,5,0,0,0,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2282097,2628,3739,2,0,0,0,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,2559730,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283060,2642,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,3854018,2670,3739,9,0,1,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],1),(1,2099901,2670,3739,3,0,1,1,0,0,vec![5,4,2,5,2],vec![[-9,-9,-8],[1,-9,-9],[-9,1,1]],1),(1,1431622,2670,3739,0,0,1,1,0,0,vec![0,0,2],vec![],1),(1,1499420,2670,3739,0,0,1,1,0,0,vec![5,0],vec![],1),(1,2560050,2670,3739,5,0,1,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],1),(1,2283060,2670,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283102,2656,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3207876,2708,3739,9,0,2,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2100896,2725,3739,3,0,3,1,0,0,vec![5,4,2,5,2],vec![[-9,-9,-8],[1,-9,-9],[-9,1,1]],0),(1,1433124,2725,3739,0,0,4,1,0,0,vec![0,0,2],vec![],1),(1,1500942,2725,3739,0,0,4,1,0,0,vec![5,0],vec![],1),(1,1914590,2725,3739,5,0,4,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],1),(1,2284313,2725,3739,2,0,4,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1),(1,2559772,2641,3739,5,0,0,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],0),(1,2283102,2656,3739,2,0,1,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],0),(1,3207876,2708,3739,9,0,2,1,0,0,vec![4,1,3,4,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[1,1,0],[-9,1,0],[2,1,0],[1,1,-1],[-9,1,-1]],0),(1,2100896,2725,3739,3,0,3,1,0,0,vec![5,4,2,5,2],vec![[-9,-9,-8],[1,-9,-9],[-9,1,1]],0),(1,1433124,2725,3739,0,0,4,1,0,0,vec![0,0,2],vec![],1),(1,1500942,2725,3739,0,0,4,1,0,0,vec![5,0],vec![],1),(1,1914590,2725,3739,5,0,4,1,0,0,vec![0,2,2,5,4],vec![[-9,1,-9],[-9,1,-8],[-9,1,-4],[8,1,-3],[9,1,-4]],1),(1,2284313,2725,3739,2,0,4,1,0,0,vec![1,2,5,4],vec![[9,1,-6],[5,1,-9]],1)];
 let mut candidates=Vec::new();for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let p:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if p.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){candidates.push(p)}}}assert_eq!(candidates.len(),3739);
 let mut stats=[[[0_u64;11];4];5];
 for(si,stream)in streams.iter().enumerate(){for arm in 0..4{
 let mut w=World::with_strict_capacity(768,2304,3072);w.load(Process::new(1,actor(),CREDIT)).unwrap();
 for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm as i64)]{set(&mut w,k,v);}
 for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
 for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
 let mut total=0_u64;
 for(i,p)in stream.iter().enumerate(){
 for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
 let start=total;let mut peak=w.occupied_units();let mut scans=0_usize;let(mut hits,mut replays,mut stores,mut evictions)=(0_u64,0_u64,0_u64,0_u64);let mut queries=Vec::new();let status;
 loop{assert!(total-start<8_000_000);let pr=w.process(1).unwrap();let pc=pr.pc;if pc==1948{replays+=1;}if pc==1803{hits+=1;}if pc==2098{stores+=1;evictions+=u64::from(w.cell(w.cell(333).unwrap()+6)==Some(1));}
 if pc==602{let b=w.cell(306).unwrap();let q:Vec<_>=(0..w.cell(b-1).unwrap()).map(|j|w.cell(b+j).unwrap()).collect();assert_eq!(w.cell(23).unwrap(),eval(&q,[w.cell(10).unwrap(),w.cell(50).unwrap(),w.cell(51).unwrap()]));}
 if pc==1585{let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&a,*v)==target(p,*v)&&eval(&b,*v)==target(p,*v)));}
 assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));peak=peak.max(w.occupied_units());let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
 if k==360&&v==1{let actual:Vec<_>=(0..w.cell(310).unwrap()).map(|j|w.cell(400+j).unwrap()).collect();assert_eq!(actual,candidates[scans]);scans+=1;}
 if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);if w.cell(327)!=Some(1){let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert_ne!(eval(&a,input),eval(&b,input));}set(&mut w,v,target(p,input));queries.push(input);peak=peak.max(w.occupied_units());}
 if k==65{status=v;break}
 }}
 let(mut selected,mut errors,mut outer)=(Vec::new(),0_i64,0_i64);if status==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));if hits==0||arm==3{assert_eq!(scans,3739);}
 for q in &candidates{if !TRAIN.iter().chain(queries.iter()).all(|v|eval(q,*v)==target(p,*v)){continue}for x in -9..=9{for y in -9..=9{for a in -9..=9{assert_eq!(eval(q,[a,x,y]),eval(&selected,[a,x,y]));}}}}
 for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{let e=i64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));if a.abs().max(x.abs()).max(y.abs())<=9{errors+=e}else{outer+=e}}}}}
 let m=&expected[(si*4+arm)*8+i];assert_eq!((status,total-start,peak,scans,queries.len(),hits,replays,stores,errors,outer),(m.0,m.1,m.2,m.3,m.4,m.5,m.6,m.7,m.8,m.9));assert_eq!((&selected,&queries,evictions),(&m.10,&m.11,m.12));
 let s=&mut stats[si][arm];s[0]+=total-start;s[1]+=u64::from(status==1&&errors+outer==0);s[2]+=u64::from(status==1&&errors+outer>0);s[3]+=u64::from(status==3);s[4]+=u64::from(status==4);s[5]+=queries.len()as u64;s[6]+=hits;s[7]+=scans as u64;s[8]=s[8].max(peak as u64);s[9]+=stores;s[10]+=evictions;
 println!("R22C stream={si} arm={arm} epoch={i} status={status} steps={} hits={hits} queries={queries:?} selected={selected:?} errors={errors} outer={outer}",total-start);
 assert_eq!(w.process(1).unwrap().code.nodes.len(),2181);
 }
 }}
 println!("R22C AGG [steps,correct,wrong,unresolved,provisional,labels,hits,scans,peak,stores,evictions] {stats:?}");
}


// C39-R22d: prospective unchanged-actor capacity/novelty stress.
// Frozen here before execution; 3 schedules x 4 arms x up to 8 epochs.
// No cost-dependent target selection; exact historical R22c syntax excluded,
// not global semantic novelty. Same grammar, training, resource cap and actor.
// Record ceiling failures and stop that same PID life; no replenishment or
// resampling. Compare only common completed epochs, report censoring explicitly.
// Not a test of B3/B4, disk recovery or adaptive eviction. Active/sham matching
// is a mechanism check, not an assertion of positive economic outcome.
// R22c native run 47360287710: 160 epochs; aggregate cold/one/four/sham
// 96214850/68690738/52018183/79410389 paid steps; four correct 36/40,
// wrong 2/40, unresolved 2/40; 34.49% cheaper than four-sham.
// Historical stream selection conditioned on feasibility; broad CI failed.
// R22d intentionally does not preflight and does not demand all lives finish.
#[test]
fn c39_r22d_prospective_multislot_stress(){
 let mut candidates=Vec::new();for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let p:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if p.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){candidates.push(p)}}}assert_eq!(candidates.len(),3739);
 // Prospective sequence generation, before any world runs. No preflight or replacement.
 let historical:Vec<Vec<i64>>=vec![vec![0,2,2,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![0,0,2],vec![5,2,3,0],vec![3,4,2,2],vec![4,4,5,1],vec![3,0,4,3],vec![4,4,4,4,1],vec![5,3,0,3,3],vec![5,4,1,0,2],vec![5,4,2,5,2]];
 let pool:Vec<_>=candidates.iter().filter(|p|p.len()==5&&!historical.contains(p)).cloned().collect();
 let mut seed=0xC39_22D_20261204_u64;let mut chosen=Vec::new();
 while chosen.len()<18{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;let p=pool[(seed%(pool.len() as u64))as usize].clone();if !chosen.contains(&p){chosen.push(p);}}
 let schedules=[vec![0,1,2,0,3,1,2,3],vec![4,5,6,7,8,9,4,5],vec![10,11,12,13,14,15,16,17]];
 let streams:Vec<Vec<Vec<i64>>>=schedules.iter().map(|s|s.iter().map(|&i|chosen[i].clone()).collect()).collect();
 println!("R22D FREEZE {streams:?}");
 let mut stats=[[[0_u64;11];4];3];
 let mut complete=[[0_usize;4];3];
 let mut outcomes:Vec<Vec<Vec<(i64,Vec<[i64;3]>,Vec<i64>,i64,i64,u64)>>>=vec![vec![vec![];4];3];
 for(si,stream)in streams.iter().enumerate(){for arm in 0..4{
 let mut w=World::with_strict_capacity(768,2304,3072);w.load(Process::new(1,actor(),CREDIT)).unwrap();
 for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm as i64)]{set(&mut w,k,v);}
 for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
 for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
 let mut total=0_u64;
 'life: for(i,p)in stream.iter().enumerate(){
 for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
 let start=total;let mut peak=w.occupied_units();let mut scans=0_usize;let(mut hits,mut replays,mut stores,mut evictions)=(0_u64,0_u64,0_u64,0_u64);let mut queries=Vec::new();let status;
 loop{if total-start>=8_000_000||total>=CREDIT{stats[si][arm][0]+=total-start;stats[si][arm][8]=stats[si][arm][8].max(peak as u64);println!("R22D CENSORED stream={si} arm={arm} epoch={i} steps={} total={total} pc={}",total-start,w.process(1).unwrap().pc);break 'life;}let pr=w.process(1).unwrap();let pc=pr.pc;if pc==1948{replays+=1;}if pc==1803{hits+=1;}if pc==2098{stores+=1;evictions+=u64::from(w.cell(w.cell(333).unwrap()+6)==Some(1));}
 if pc==602{let b=w.cell(306).unwrap();let q:Vec<_>=(0..w.cell(b-1).unwrap()).map(|j|w.cell(b+j).unwrap()).collect();assert_eq!(w.cell(23).unwrap(),eval(&q,[w.cell(10).unwrap(),w.cell(50).unwrap(),w.cell(51).unwrap()]));}
 if pc==1585{let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&a,*v)==target(p,*v)&&eval(&b,*v)==target(p,*v)));}
 assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));peak=peak.max(w.occupied_units());let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
 if k==360&&v==1{let actual:Vec<_>=(0..w.cell(310).unwrap()).map(|j|w.cell(400+j).unwrap()).collect();assert_eq!(actual,candidates[scans]);scans+=1;}
 if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);if w.cell(327)!=Some(1){let a:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();let b:Vec<_>=(0..w.cell(109).unwrap()).map(|j|w.cell(110+j).unwrap()).collect();assert_ne!(eval(&a,input),eval(&b,input));}set(&mut w,v,target(p,input));queries.push(input);peak=peak.max(w.occupied_units());}
 if k==65{status=v;break}
 }}
 let(mut selected,mut errors,mut outer)=(Vec::new(),0_i64,0_i64);if status==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));if hits==0||arm==3{assert_eq!(scans,3739);}
 for q in &candidates{if !TRAIN.iter().chain(queries.iter()).all(|v|eval(q,*v)==target(p,*v)){continue}for x in -9..=9{for y in -9..=9{for a in -9..=9{assert_eq!(eval(q,[a,x,y]),eval(&selected,[a,x,y]));}}}}
 for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{let e=i64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));if a.abs().max(x.abs()).max(y.abs())<=9{errors+=e}else{outer+=e}}}}}
 complete[si][arm]+=1;
 outcomes[si][arm].push((status,queries.clone(),selected.clone(),errors,outer,hits));
 let s=&mut stats[si][arm];s[0]+=total-start;s[1]+=u64::from(status==1&&errors+outer==0);s[2]+=u64::from(status==1&&errors+outer>0);s[3]+=u64::from(status==3);s[4]+=u64::from(status==4);s[5]+=queries.len()as u64;s[6]+=hits;s[7]+=scans as u64;s[8]=s[8].max(peak as u64);s[9]+=stores;s[10]+=evictions;
 println!("R22D stream={si} arm={arm} epoch={i} status={status} steps={} hits={hits} queries={queries:?} selected={selected:?} errors={errors} outer={outer}",total-start);
 assert_eq!(w.process(1).unwrap().code.nodes.len(),2181);
 }
 }}
 for si in 0..3{
   let n=complete[si][2].min(complete[si][3]);
   for i in 0..n{assert_eq!(outcomes[si][2][i],outcomes[si][3][i],"active/sham mismatch {si}/{i}");}
 }
 println!("R22D COMPLETED {complete:?}");
 println!("R22D AGG [steps,correct,wrong,unresolved,provisional,labels,hits,scans,peak,stores,evictions] {stats:?}");
}


// C39-R22e: diagnose the actual R22d first-epoch ceiling failure.
// R22d native run 47365270061 / 145153258202, source 638d537f:
// all 4 arms of stream 0 stopped at 8M; other 8 lives completed 64/64
// epochs, all correct. Stream1 cold/one/four/sham 23860053/17023259/
// 17030805/23735974; stream2 13606673/13611858/13619714/13619714.
// Four slots did not beat one in either completed stream. No fresh target
// selection here: deliberately repeat the exact hard task [5,0,0,4,4].
// 32M observer allowance, same 64M initial inventory, no refills, same
// 2181-node actor and storage cap. 2 same-PID epochs (hard task repeated)
// in cold and four-slot arms. Observer PC counters have no actor visibility.
// Distinguish slow completion from unresolved or a second censoring;
// cost of the first 8M prefix remains included. This is diagnostic,
 // NOT heldout validation or a claim of algorithmic improvement.
#[test]
fn c39_r22e_hard_task_paid_cost_profile(){
 let p=vec![5,0,0,4,4];
 for arm in [0_i64,2]{
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,actor(),CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;
  for epoch in 0..2{
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(&p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let start=total;let mut counts=vec![0_u64;2181];let mut queries=Vec::new();let mut scans=0_u64;let mut hits=0_u64;let mut status=None;let mut peak=w.occupied_units();
   while total-start<32_000_000 && total<CREDIT{
    let pc=w.process(1).unwrap().pc as usize;
    counts[pc]+=1;if pc==1803{hits+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));peak=peak.max(w.occupied_units());
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(&p,input));queries.push(input);peak=peak.max(w.occupied_units());}
     if k==65{status=Some(v);break;}
    }
    if total-start==8_000_000{
     println!("R22E PREFIX arm={arm} epoch={epoch} steps=8000000 next_pc={} scans={scans} labels={} hits={hits}",w.process(1).unwrap().pc,queries.len());
    }
   }
   let spent=total-start;assert_eq!(counts.iter().sum::<u64>(),spent);
   let mut selected=Vec::new();let(mut inner,mut outer)=(0_u64,0_u64);
   if status==Some(1){
    selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
    assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(&p,*v)));
    for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{
     if eval(&selected,[a,x,y])!=target(&p,[a,x,y]){if a.abs().max(x.abs()).max(y.abs())<=9{inner+=1;}else{outer+=1;}}
    }}}
    let mut compatible=0_u64;
    for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){
     let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();
     if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}
     if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(&p,*v)){continue;}
     compatible+=1;
     for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}
    }}
    println!("R22E CERT arm={arm} epoch={epoch} compatible={compatible}");
   }
   let mut top:Vec<_>=counts.iter().copied().enumerate().collect();top.sort_by_key(|&(pc,n)|(std::cmp::Reverse(n),pc));top.truncate(20);
   println!("R22E RESULT arm={arm} epoch={epoch} status={status:?} steps={spent} total={total} peak={peak} scans={scans} hits={hits} queries={queries:?} selected={selected:?} inner={inner} outer={outer} top={top:?}");
   println!("R22E PC_COUNTS arm={arm} epoch={epoch} {counts:?}");
   if status.is_none(){break;}
  }
 }
}

// C39-R22f — researcher-authored dispatch-only optimization, not self-edit.
// R22e native run 47471848394 (source 3ba8952): cold first 10157453 steps;
// PC985..1283=7802424 (76.82%); PC1017..1177=6584968.
// 200 compatible recipes, zero inner/outer errors. Four-slot first 10157784,
// repeat 4979, 1 hit. R22f uses same 2181 nodes and strict world capacities,
// identical enumeration/queries/certification, compares cold original versus
// changed dispatch only. No requirement of net savings: report negative cases.
// Known tasks chosen for diagnostic cost diversity, not generalization.
// Prior broad CI failures remain unresolved. B3/B4 NOT_MET.
#[test]
fn c39_r22f_paid_symbolic_dispatch_control(){
 // Same known hard task and three already executed R22d tasks. No heldout claim.
 let tasks=vec![vec![5,0,0,4,4],vec![2,5,1,4,5],vec![1,4,2,5,1],vec![5,4,0,2,5]];
 for (ti,p) in tasks.iter().enumerate(){
 let mut paired=Vec::new();
 for variant in [false,true]{
  let arm=0_i64;
  let mut w=World::with_strict_capacity(768,2304,3072);
  let mut code=actor();
  if variant {
   // PC1042 puts a valid grammar opcode in r3. r0=a,r1=x,r2 scratch.
   // Branch on d<4, then exact cases. All six handlers and continuation unchanged.
   code[1043]=Op::Const{dst:2,value:4,next:1044};
   code[1044]=Op::LessThan{dst:2,lhs:3,rhs:2,next:1045};
   code[1045]=Op::Branch{test:2,nonzero:1046,zero:1052};
   code[1046]=Op::Branch{test:3,nonzero:1047,zero:1055};
   code[1047]=Op::Const{dst:2,value:1,next:1048};
   code[1048]=Op::Sub{dst:3,lhs:3,rhs:2,next:1049};
   code[1049]=Op::Branch{test:3,nonzero:1050,zero:1056};
   code[1050]=Op::Sub{dst:3,lhs:3,rhs:2,next:1051};
   code[1051]=Op::Branch{test:3,nonzero:1060,zero:1057};
   code[1052]=Op::Const{dst:2,value:4,next:1053};
   code[1053]=Op::Sub{dst:3,lhs:3,rhs:2,next:1054};
   code[1054]=Op::Branch{test:3,nonzero:1064,zero:1063};
  }
  assert_eq!(code.len(),2181);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,arm)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;
  for epoch in 0..1{
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let start=total;let mut counts=vec![0_u64;2181];let mut queries=Vec::new();let mut scans=0_u64;let mut hits=0_u64;let mut status=None;let mut peak=w.occupied_units();
   while total-start<32_000_000 && total<CREDIT{
    let pc=w.process(1).unwrap().pc as usize;
    counts[pc]+=1;if pc==1803{hits+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));peak=peak.max(w.occupied_units());
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(&p,input));queries.push(input);peak=peak.max(w.occupied_units());}
     if k==65{status=Some(v);break;}
    }
    if total-start==8_000_000{
     println!("R22F PREFIX task={ti} variant={variant} epoch={epoch} steps=8000000 next_pc={} scans={scans} labels={} hits={hits}",w.process(1).unwrap().pc,queries.len());
    }
   }
   let spent=total-start;assert_eq!(counts.iter().sum::<u64>(),spent);
   let mut selected=Vec::new();let(mut inner,mut outer)=(0_u64,0_u64);
   if status==Some(1){
    selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
    assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(&p,*v)));
    for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{
     if eval(&selected,[a,x,y])!=target(&p,[a,x,y]){if a.abs().max(x.abs()).max(y.abs())<=9{inner+=1;}else{outer+=1;}}
    }}}
    let mut compatible=0_u64;
    for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){
     let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();
     if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}
     if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(&p,*v)){continue;}
     compatible+=1;
     for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}
    }}
    println!("R22F CERT task={ti} variant={variant} epoch={epoch} compatible={compatible}");
   }
   let mut top:Vec<_>=counts.iter().copied().enumerate().collect();top.sort_by_key(|&(pc,n)|(std::cmp::Reverse(n),pc));top.truncate(20);
   println!("R22F RESULT task={ti} variant={variant} epoch={epoch} status={status:?} steps={spent} total={total} peak={peak} scans={scans} hits={hits} queries={queries:?} selected={selected:?} inner={inner} outer={outer} top={top:?}");
   let dispatch:u64=counts[1043..1055].iter().sum();
   let outside=spent-dispatch;
   println!("R22F COST task={ti} variant={variant} dispatch={dispatch} outside={outside}");
   paired.push((status,scans,hits,queries,selected,inner,outer,spent,dispatch,outside));
   if status.is_none(){break;}
  }
 }
 assert_eq!(paired.len(),2);
 let a=&paired[0];let b=&paired[1];
 assert_eq!((&a.0,a.1,a.2,&a.3,&a.4,a.5,a.6),(&b.0,b.1,b.2,&b.3,&b.4,b.5,b.6),"output drift task {ti}");
 assert_eq!(a.9,b.9,"non-dispatch cost drift task {ti}");
 assert_eq!(a.0,Some(1));
 println!("R22F PAIRED task={ti} base={} variant={} delta={}",a.7,b.7,a.7 as i64-b.7 as i64);
 }
}


// C39-R22g: paid self-budgeted provisional yield at a safe enumeration boundary.
// R22f native 47472448174 source dae21f8: 4 known-task paired deltas
// +152524,+220346,-1444,+6022; all outputs and non-dispatch costs match.
// Do not incorporate the mixed-benefit dispatch variant in this experiment.
// Common initial source/paid meter; control branch suppresses the yield
// (both branches continue); active branch permits status4, never status1.
// Each epoch's own-credit measurement is paid; no host-derived cost signal.
// Check only at candidate boundary, so 8M is a soft limit, not a hard bound.
// 4-slot bank retained, same initial inventory, no replenishment. Hard/easy
// alternating known tasks; measure lost hard-task learning as well as progress.
// This is a researcher-designed regulation mechanism, not autonomous invention.
#[test]
fn c39_r22g_paid_budget_yield(){
 let tasks=vec![vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1]];
 for active in [false,true]{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // Epoch entry saves own-credit balance minus 8M in fresh cell339.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2186};
  code.extend([
   Op::Const{dst:1,value:8_000_000,next:2182},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2183},
   Op::Const{dst:3,value:339,next:2184},
   Op::Write{address:3,value:0,next:2185},
   Op::Const{dst:0,value:0,next:497},
   // Candidate emission already paid; do not validate an unfinished candidate.
   Op::SenseOwnCredits{dst:0,next:2187},
   Op::Const{dst:3,value:339,next:2188},
   Op::Read{dst:1,address:3,next:2189},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2190},
   Op::Branch{test:2,nonzero:if active{1906}else{549},zero:549},
  ]);
  assert_eq!(code.len(),2191);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);
   while total-start<32_000_000&&total<CREDIT{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}if pc==2098{stores+=1;}if pc==2186{checks+=1;}
    if pc==2190 && w.total_compute_inventory().unwrap() < w.cell(339).unwrap() as u64{exposed+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if errors==0{correct+=1;}
    }else if s==4{yields+=1;}
   }
   println!("R22G RESULT active={active} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",total-start,CREDIT-total);
   if active&&status==Some(4)&&exposed>0{assert_eq!(stores,0,"aborted candidate must not be retained");}
   if status.is_none(){break;}
  }
  println!("R22G LIFE active={active} completed={completed} correct={correct} provisional={yields} spent={total}");
 }
}

// C39-R22h: failure-driven budget escalation, same-PID persistence.
// R22g native run 47473096855, source 4dcfe26:
// fixed8 yield 2 correct / 2 provisional / 18495141 instructions;
// no-yield 4 correct / 12039201 instructions. Yield discarded work and
// prevented acquisition of reusable memory. R22h tests a paid persistent
// 8M->12M transition triggered only by the actor's own threshold event.
// Compare fixed8, fixed12, adaptive, both early and delayed hard tasks.
// Known diagnostic streams, no holdout; no requirement to beat fixed12.
// No task-specific budget oracle, but two levels and transition are designed.
// B3/B4 NOT_MET. Do not call an escalated fixed rule autonomous invention.
#[test]
fn c39_r22h_failure_driven_budget_escalation(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];
 let streams=[vec![hard.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()],
              vec![easy.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()]];
 for (si,tasks) in streams.iter().enumerate(){
 for mode in 0_i64..3{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // cell340 is persistent paid budget; cell341 enables adaptation.
  // All modes share the same graph. A threshold hit, not task identity,
  // triggers the adaptive write. No observer writes after initialization.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2188},
   Op::Const{dst:3,value:339,next:2189},
   Op::Read{dst:1,address:3,next:2190},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2191},
   Op::Branch{test:2,nonzero:2192,zero:549},
   Op::Const{dst:3,value:341,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Branch{test:0,nonzero:2195,zero:1906},
   Op::Const{dst:0,value:12_000_000,next:2196},
   Op::Const{dst:3,value:340,next:2197},
   Op::Write{address:3,value:0,next:1906},
  ]);
  assert_eq!(code.len(),2198);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,if mode==1{12_000_000}else{8_000_000}),(341,i64::from(mode==2))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);
   while total-start<32_000_000&&total<CREDIT{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}if pc==2098{stores+=1;}if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_eq!(mode,2);assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if errors==0{correct+=1;}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22H RESULT stream={si} mode={mode} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(340).unwrap(),total-start,CREDIT-total);
   if status==Some(4)&&exposed>0{assert_eq!(stores,0,"aborted candidate must not be retained");}
   if status.is_none(){break;}
  }
  println!("R22H LIFE stream={si} mode={mode} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} spent={total}");
  if mode!=2{assert_eq!(budget_writes,0);}
 }
 }
}

// C39-R22i: continuation instead of abandoning already-paid search.
// R22h native 47474441530, source 1ed138d: fixed8 5/10 correct,
// 45315692 steps; fixed12 10/10, 24089162; adaptive 8/10, 40717108.
// Both adaptive lives performed exactly one persistent 8M->12M write.
// R22i holds the known early/late streams, 64M initial credits, capacities,
// actor search/certification and memory protocol fixed. Compare fixed12,
// next-epoch escalation and within-epoch extension. Same graph across arms.
// Exact outcome trace agreement fixed12 vs resume is required here;
// no requirement to save instructions vs fixed12. The continuation rule
// and allowed levels are researcher-designed, no claim of self-invention.
// No task-specific oracle or host edits to budget after initialization.
// If 12M is exceeded, all modes yield; no claim of a strict reserve floor.
// B3/B4 NOT_MET; generic focused CI was still red at R22h.
#[test]
fn c39_r22i_same_epoch_budget_continuation(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];
 let streams=[vec![hard.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()],
              vec![easy.clone(),easy.clone(),hard.clone(),easy.clone(),hard.clone()]];
 for (si,tasks) in streams.iter().enumerate(){
 let mut paired=Vec::new();
 for mode in 0_i64..3{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // Modes 0=fixed12, 1=escalate and abandon, 2=escalate and continue.
  // The two escalation modes change the same persistent budget cell only
  // after a paid threshold check. If already 12M, all modes yield.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2188},
   Op::Const{dst:3,value:339,next:2189},
   Op::Read{dst:1,address:3,next:2190},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2191},
   Op::Branch{test:2,nonzero:2192,zero:549},
   Op::Const{dst:3,value:340,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Const{dst:1,value:8_000_000,next:2195},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2196},
   Op::Branch{test:2,nonzero:1906,zero:2197},
   Op::Const{dst:0,value:12_000_000,next:2198},
   Op::Const{dst:3,value:340,next:2199},
   Op::Write{address:3,value:0,next:2200},
   Op::Const{dst:3,value:341,next:2201},
   Op::Read{dst:0,address:3,next:2202},
   Op::Branch{test:0,nonzero:2203,zero:1906},
   // Extend the original epoch's threshold by exactly 4M. Neither
   // candidate index nor query ledger nor validated memory is reset.
   Op::Const{dst:3,value:339,next:2204},
   Op::Read{dst:0,address:3,next:2205},
   Op::Const{dst:1,value:4_000_000,next:2206},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2207},
   Op::Write{address:3,value:0,next:549},
  ]);
  assert_eq!(code.len(),2208);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,CREDIT)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,if mode==0{12_000_000}else{8_000_000}),(341,i64::from(mode==2))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut outcomes=Vec::new();
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);
   while total-start<32_000_000&&total<CREDIT{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}if pc==2098{stores+=1;}if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(CREDIT-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_ne!(mode,0);assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if hits==0{assert_eq!(scans,3739);}
     if errors==0{correct+=1;}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22I RESULT stream={si} mode={mode} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(340).unwrap(),total-start,CREDIT-total);
   if status==Some(4)&&exposed>0{assert_eq!(stores,0,"aborted candidate must not be retained");}
   outcomes.push((status,scans,hits,queries,selected,errors));
   if status.is_none(){break;}
  }
  println!("R22I LIFE stream={si} mode={mode} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} spent={total}");
  if mode==0{assert_eq!(budget_writes,0);}
  paired.push((outcomes,total,correct,yields));
 }
 assert_eq!(paired.len(),3);
 assert_eq!(paired[0].0,paired[2].0,"same-epoch continuation outcome drift stream {si}");
 println!("R22I PAIRED stream={si} fixed={} restart={} resume={} correct={:?}",paired[0].1,paired[1].1,paired[2].1,[paired[0].2,paired[1].2,paired[2].2]);
 }
}

// C39-R22j: scarce-inventory reserve/recognition tradeoff.
// R22i native 47474737957, source 40d9333: fixed12 10/10 correct,
// 24089162 paid steps; restart 8/10, 40717118; same-epoch continuation
// 10/10, 24089194. Exact paired status/recipe/labels/hits/scans agreement.
// Each continuation life paid 16 additional instructions. No advantage
// over fixed12 in abundant inventory beyond conditional budget change.
// R22j freezes known early/late memory streams and 12M/16M total
// initial compute; 0/1M/3M reserve settings, common graph and strict caps,
// no credit replenishment. End a life at exhausted inventory, retaining
// incomplete epoch costs. A reserve is soft, does not prevent all exhaustion.
// Track correct recognition separately from exploration and missed tasks.
// This is researcher-selected reserve policy, not evolved or optimized.
// No heldout or strict survival claim. B3/B4 NOT_MET; broad CI remains red.
#[test]
fn c39_r22j_low_inventory_reserve_tradeoff(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];let novel=vec![5,4,0,2,5];
 // Known tasks, deliberately contrasting prior memory and cold start.
 let streams=[vec![easy.clone(),hard.clone(),easy.clone(),novel.clone(),easy.clone(),hard.clone(),easy.clone()],
              vec![hard.clone(),easy.clone(),easy.clone(),novel.clone(),hard.clone(),easy.clone(),easy.clone()]];
 for initial in [12_000_000_u64,16_000_000]{
 for (si,tasks) in streams.iter().enumerate(){
 for reserve in [0_i64,1_000_000,3_000_000]{
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // All arms use R22i same-epoch extension. A paid candidate-boundary
  // check also compares actual remaining private compute to a reserve.
  // Recognition precedes enumeration; reserve is not a hard floor.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2208},
   Op::Const{dst:3,value:339,next:2189},
   Op::Read{dst:1,address:3,next:2190},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2191},
   Op::Branch{test:2,nonzero:2192,zero:549},
   Op::Const{dst:3,value:340,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Const{dst:1,value:8_000_000,next:2195},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2196},
   Op::Branch{test:2,nonzero:1906,zero:2197},
   Op::Const{dst:0,value:12_000_000,next:2198},
   Op::Const{dst:3,value:340,next:2199},
   Op::Write{address:3,value:0,next:2200},
   Op::Const{dst:3,value:341,next:2201},
   Op::Read{dst:0,address:3,next:2202},
   Op::Branch{test:0,nonzero:2203,zero:1906},
   // Extend the original epoch's threshold by exactly 4M. Neither
   // candidate index nor query ledger nor validated memory is reset.
   Op::Const{dst:3,value:339,next:2204},
   Op::Read{dst:0,address:3,next:2205},
   Op::Const{dst:1,value:4_000_000,next:2206},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2207},
   Op::Write{address:3,value:0,next:549},
   Op::Const{dst:3,value:342,next:2209},
   Op::Read{dst:1,address:3,next:2210},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2211},
   Op::Branch{test:2,nonzero:1906,zero:2188},
  ]);
  assert_eq!(code.len(),2212);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,8_000_000),(341,1),(342,reserve)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut recognized=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut reserve_crossed=false;
   while total-start<32_000_000&&total<initial{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}if pc==2098{stores+=1;}if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    if pc==2211&&w.process(1).unwrap().registers[2]!=0{reserve_crossed=true;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if hits==0{assert_eq!(scans,3739);}
     if errors==0{correct+=1;if hits>0{recognized+=1;}}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22J RESULT initial={initial} stream={si} reserve={reserve} reserve_crossed={reserve_crossed} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(340).unwrap(),total-start,initial-total);
   if status==Some(4)&&(exposed>0||reserve_crossed){assert_eq!(stores,0,"aborted candidate must not be retained");}
   if reserve_crossed&&status==Some(4){reserve_yields+=1;}
   if status.is_none(){exhausted=total==initial;break;}
  }
  println!("R22J LIFE initial={initial} stream={si} reserve={reserve} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} recognized={recognized} reserve_yields={reserve_yields} exhausted={exhausted} spent={total} remaining={}",initial-total);
 }
 }
 }
}

// C39-R22k: conditional release of idle reserve after a cold-start yield.
// R22j native 47476179836, source d33ebd4, 12M initial:
// fixed0 both exhausted after 1 correct; fixed1 4/7 and 2/7 correct;
// fixed3 4/7 and 0/7, respectively. Fixed3 cold-first retained 2918335
// credits but no valid memory and no useful output. At 16M fixed0/1
// both 7/7 in both streams, fixed3 6/7 in both.
// R22k uses identical known streams and initial inventories, same node
// count across fixed1/fixed3/adaptive arms. After reserve crossing with
// no valid first memory slot, pay for a single 3M->1M transition and yield;
// allow new tasks to exploit released resources. No task ID, no observer
// budget updates, no free credits. Condition is researcher-designed,
// not an optimal policy or a heldout result. Count correct recognition,
// exhaustion, reserve release and remaining credits separately.
// No requirement of positive outcome. B3/B4 NOT_MET, broad CI red.
#[test]
fn c39_r22k_memory_conditioned_reserve_release(){
 let hard=vec![5,0,0,4,4];let easy=vec![1,4,2,5,1];let novel=vec![5,4,0,2,5];
 // Known tasks, deliberately contrasting prior memory and cold start.
 let streams=[vec![easy.clone(),hard.clone(),easy.clone(),novel.clone(),easy.clone(),hard.clone(),easy.clone()],
              vec![hard.clone(),easy.clone(),easy.clone(),novel.clone(),hard.clone(),easy.clone(),easy.clone()]];
 for initial in [12_000_000_u64,16_000_000]{
 for (si,tasks) in streams.iter().enumerate(){
 for mode in 0_i64..3{
  let reserve=if mode==0{1_000_000}else{3_000_000};
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // Fixed1/fixed3/adaptive3->1, common graph. When a reserve crossing
  // occurs with no valid bank entry, the actor may release 2M for future
  // exploration. It still yields the present task, without storing it.
  // First slot flag is sufficient here: FIFO starts at slot0 and never
  // invalidates a record except during a completed replacement.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2208},
   Op::Const{dst:3,value:339,next:2189},
   Op::Read{dst:1,address:3,next:2190},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2191},
   Op::Branch{test:2,nonzero:2192,zero:549},
   Op::Const{dst:3,value:340,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Const{dst:1,value:8_000_000,next:2195},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2196},
   Op::Branch{test:2,nonzero:1906,zero:2197},
   Op::Const{dst:0,value:12_000_000,next:2198},
   Op::Const{dst:3,value:340,next:2199},
   Op::Write{address:3,value:0,next:2200},
   Op::Const{dst:3,value:341,next:2201},
   Op::Read{dst:0,address:3,next:2202},
   Op::Branch{test:0,nonzero:2203,zero:1906},
   // Extend the original epoch's threshold by exactly 4M. Neither
   // candidate index nor query ledger nor validated memory is reset.
   Op::Const{dst:3,value:339,next:2204},
   Op::Read{dst:0,address:3,next:2205},
   Op::Const{dst:1,value:4_000_000,next:2206},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2207},
   Op::Write{address:3,value:0,next:549},
   Op::Const{dst:3,value:342,next:2209},
   Op::Read{dst:1,address:3,next:2210},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2211},
   Op::Branch{test:2,nonzero:2212,zero:2188},
   Op::Const{dst:3,value:343,next:2213},
   Op::Read{dst:0,address:3,next:2214},
   Op::Branch{test:0,nonzero:2215,zero:1906},
   Op::Const{dst:3,value:705,next:2216},
   Op::Read{dst:0,address:3,next:2217},
   Op::Branch{test:0,nonzero:1906,zero:2218},
   Op::Const{dst:3,value:342,next:2219},
   Op::Read{dst:0,address:3,next:2220},
   Op::Const{dst:1,value:3_000_000,next:2221},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2222},
   Op::Branch{test:2,nonzero:1906,zero:2223},
   Op::Const{dst:0,value:1_000_000,next:2224},
   Op::Write{address:3,value:0,next:1906},
  ]);
  assert_eq!(code.len(),2225);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,8_000_000),(341,1),(342,reserve),(343,i64::from(mode==2))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut recognized=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut reserve_writes=0_u64;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let reserve_before=w.cell(342).unwrap();let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut reserve_crossed=false;
   while total-start<32_000_000&&total<initial{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}if pc==2098{stores+=1;}if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    if pc==2211&&w.process(1).unwrap().registers[2]!=0{reserve_crossed=true;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==342{assert_eq!(mode,2);assert!(reserve_crossed);assert_eq!(w.cell(705).unwrap_or(0),0);assert_eq!(v,1_000_000);reserve_writes+=1;assert_eq!(reserve_writes,1);}
     if k==360&&v==1{scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if hits==0{assert_eq!(scans,3739);}
     if errors==0{correct+=1;if hits>0{recognized+=1;}}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22K RESULT initial={initial} stream={si} mode={mode} reserve_before={reserve_before} reserve_after={} reserve_crossed={reserve_crossed} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(342).unwrap(),w.cell(340).unwrap(),total-start,initial-total);
   if status==Some(4)&&(exposed>0||reserve_crossed){assert_eq!(stores,0,"aborted candidate must not be retained");}
   if reserve_crossed&&status==Some(4){reserve_yields+=1;}
   if status.is_none(){exhausted=total==initial;break;}
  }
  if mode!=2{assert_eq!(reserve_writes,0);}
  println!("R22K LIFE initial={initial} stream={si} mode={mode} reserve_writes={reserve_writes} reserve_final={} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} recognized={recognized} reserve_yields={reserve_yields} exhausted={exhausted} spent={total} remaining={}",w.cell(342).unwrap(),initial-total);
 }
 }
 }
}

// C39-R22l: prospective reserve-release policy ablation.
// R22k native 47477560898, source ba09b56: 12M fixed1 6/14 correct,
// fixed3 4/14, conditional 8/14. In cold-first conditional released once,
// recovered 4/7 vs fixed1 2/7 and fixed3 0/7. 16M fixed1 14/14,
// fixed3 and conditional 12/14. No exhaustion in any of these 12 lives.
// R22l freezes 13 length-five recipes with a fixed seed and no feasibility
// filtering, excludes exact historical R22c/d/k targets, not semantic
// equivalents. Three seven-epoch schedules at 12M and 16M, four arms,
// 24 lives. All costs and partial epochs retained, no target replacement.
// Add unconditional release control to separate effect of memory condition
// from the release itself. All arms have identical graph size and initial
// storage cap. No positive-result assertion or host policy changes.
// Report correct, provisional, exhausted, recognition, remaining separately.
// No strict reserve, no self-invention, B3/B4 NOT_MET, broad CI red.
#[test]
fn c39_r22l_prospective_reserve_policy_ablation(){
 // Freeze all target recipes before the first world. Exclusion is
 // syntactic only, not a proof of semantic novelty.
 let prior:Vec<Vec<i64>>=vec![
 vec![0,2,2,5,4],vec![2,1,5,4],vec![4,1,3,4,4],vec![0,0,2],vec![5,2,3,0],
 vec![3,4,2,2],vec![4,4,5,1],vec![3,0,4,3],vec![4,4,4,4,1],vec![5,3,0,3,3],vec![5,4,1,0,2],vec![5,4,2,5,2],
 vec![5,0,0,4,4],vec![0,5,1,3,4],vec![0,4,3,3,5],vec![0,4,4,4,2],
 vec![1,4,2,5,1],vec![2,4,0,4,1],vec![2,5,1,4,5],vec![3,5,4,4,5],vec![4,1,1,2,5],vec![0,0,5,1,2],
 vec![1,1,3,5,1],vec![5,4,3,4,2],vec![3,5,2,5,0],vec![1,1,1,3,4],vec![5,4,0,2,5],vec![1,2,4,3,3],vec![5,4,0,0,3],vec![5,3,3,4,1]];
 let mut candidates=Vec::new();
 for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){
  let p:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();
  if p.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){candidates.push(p);}
 }}
 assert_eq!(candidates.len(),3739);
 let pool:Vec<_>=candidates.iter().filter(|p|p.len()==5&&!prior.contains(p)).cloned().collect();
 let mut seed=0xC39_22C_20261205_u64;let mut chosen=Vec::new();
 while chosen.len()<13{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;let p=pool[(seed%(pool.len()as u64))as usize].clone();if !chosen.contains(&p){chosen.push(p);}}
 let schedules=[vec![0,1,0,2,1,2,0],vec![3,4,5,6,3,4,5],vec![7,8,9,10,11,12,7]];
 let streams:Vec<Vec<Vec<i64>>>=schedules.iter().map(|s|s.iter().map(|&i|chosen[i].clone()).collect()).collect();
 println!("R22L FREEZE {streams:?}");
 for initial in [12_000_000_u64,16_000_000]{
 for (si,tasks) in streams.iter().enumerate(){
 for mode in 0_i64..4{
  let reserve=if mode==0{1_000_000}else{3_000_000};
  let mut code=actor();
  assert_eq!(code.len(),2181);
  // 0=fixed1, 1=fixed3, 2=memory-conditioned release,
  // 3=unconditional release on the first reserve crossing.
  // Both adaptive modes yield before attempting another task.
  code[496]=Op::SenseOwnCredits{dst:0,next:2181};
  code[417]=Op::Write{address:3,value:0,next:2187};
  code.extend([
   Op::Const{dst:3,value:340,next:2182},
   Op::Read{dst:1,address:3,next:2183},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2184},
   Op::Const{dst:3,value:339,next:2185},
   Op::Write{address:3,value:0,next:2186},
   Op::Const{dst:0,value:0,next:497},
   Op::SenseOwnCredits{dst:0,next:2208},
   Op::Const{dst:3,value:339,next:2189},
   Op::Read{dst:1,address:3,next:2190},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2191},
   Op::Branch{test:2,nonzero:2192,zero:549},
   Op::Const{dst:3,value:340,next:2193},
   Op::Read{dst:0,address:3,next:2194},
   Op::Const{dst:1,value:8_000_000,next:2195},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2196},
   Op::Branch{test:2,nonzero:1906,zero:2197},
   Op::Const{dst:0,value:12_000_000,next:2198},
   Op::Const{dst:3,value:340,next:2199},
   Op::Write{address:3,value:0,next:2200},
   Op::Const{dst:3,value:341,next:2201},
   Op::Read{dst:0,address:3,next:2202},
   Op::Branch{test:0,nonzero:2203,zero:1906},
   // Extend the original epoch's threshold by exactly 4M. Neither
   // candidate index nor query ledger nor validated memory is reset.
   Op::Const{dst:3,value:339,next:2204},
   Op::Read{dst:0,address:3,next:2205},
   Op::Const{dst:1,value:4_000_000,next:2206},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2207},
   Op::Write{address:3,value:0,next:549},
   Op::Const{dst:3,value:342,next:2209},
   Op::Read{dst:1,address:3,next:2210},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2211},
   Op::Branch{test:2,nonzero:2212,zero:2188},
   Op::Const{dst:3,value:343,next:2213},
   Op::Read{dst:0,address:3,next:2214},
   Op::Branch{test:0,nonzero:2225,zero:1906},
   Op::Const{dst:3,value:705,next:2216},
   Op::Read{dst:0,address:3,next:2217},
   Op::Branch{test:0,nonzero:1906,zero:2218},
   Op::Const{dst:3,value:342,next:2219},
   Op::Read{dst:0,address:3,next:2220},
   Op::Const{dst:1,value:3_000_000,next:2221},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2222},
   Op::Branch{test:2,nonzero:1906,zero:2223},
   Op::Const{dst:0,value:1_000_000,next:2224},
   Op::Write{address:3,value:0,next:1906},
   Op::Const{dst:1,value:2,next:2226},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2227},
   Op::Branch{test:2,nonzero:2215,zero:2218},
  ]);
  assert_eq!(code.len(),2228);
  let mut w=World::with_strict_capacity(768,2304,3072);
  w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(340,8_000_000),(341,1),(342,reserve),(343,if mode>=2{mode-1}else{0})]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let mut total=0_u64;let mut completed=0;let mut correct=0;let mut yields=0;let mut budget_writes=0;let mut recognized=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut reserve_writes=0_u64;
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   let reserve_before=w.cell(342).unwrap();let budget_before=w.cell(340).unwrap();let start=total;let mut queries=Vec::new();let mut status=None;let(mut hits,mut scans,mut stores,mut checks,mut exposed)=(0_u64,0_u64,0_u64,0_u64,0_u64);let mut reserve_crossed=false;
   while total-start<32_000_000&&total<initial{
    let pc=w.process(1).unwrap().pc;
    if pc==1803{hits+=1;}if pc==2098{stores+=1;}if pc==2187{checks+=1;}
    if pc==2192{exposed+=1;}
    if pc==2211&&w.process(1).unwrap().registers[2]!=0{reserve_crossed=true;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key,value}=&ev.kind{let(k,v)=(*key,*value);
     if k==340{assert_eq!(v,12_000_000);budget_writes+=1;}
     if k==342{assert!(mode>=2);assert!(reserve_crossed);if mode==2{assert_eq!(w.cell(705).unwrap_or(0),0);}assert_eq!(v,1_000_000);reserve_writes+=1;assert_eq!(reserve_writes,1);}
     if k==360&&v==1{let actual:Vec<_>=(0..w.cell(310).unwrap()).map(|j|w.cell(400+j).unwrap()).collect();assert_eq!(actual,candidates[scans as usize]);scans+=1;}
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65{status=Some(v);break;}
    }
   }
   let mut selected=Vec::new();let mut errors=0_u64;
   if let Some(s)=status{completed+=1;if s==1{
     selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();
     assert!(TRAIN.iter().chain(queries.iter()).all(|v|eval(&selected,*v)==target(p,*v)));
     for a in -15_i64..=15{for x in -15_i64..=15{for y in -15_i64..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}
     if hits==0{assert_eq!(scans,3739);}
     if errors==0{correct+=1;if hits>0{recognized+=1;}}
     for n in 0..=5usize{for k in 0..6_usize.pow(n as u32){let q:Vec<i64>=(0..n).map(|i|(k/6_usize.pow((n-i-1)as u32)%6)as i64).collect();if !q.windows(2).all(|w|{let(a,b)=(w[0],w[1]);!((a==0&&b==1)||(a==1&&b==0)||(a==2&&b<4&&b!=2)||(a==3&&b<4&&b!=3))}){continue;}if !TRAIN.iter().chain(queries.iter()).all(|v|eval(&q,*v)==target(p,*v)){continue;}for a in -9..=9{for x in -9..=9{for y in -9..=9{assert_eq!(eval(&q,[a,x,y]),eval(&selected,[a,x,y]));}}}}}
    }else if s==4{yields+=1;}
   }
   println!("R22L RESULT initial={initial} stream={si} mode={mode} reserve_before={reserve_before} reserve_after={} reserve_crossed={reserve_crossed} budget_before={budget_before} budget_after={} epoch={epoch} status={status:?} steps={} remaining={} scans={scans} hits={hits} stores={stores} checks={checks} threshold_exposure={exposed} queries={queries:?} selected={selected:?} errors={errors}",w.cell(342).unwrap(),w.cell(340).unwrap(),total-start,initial-total);
   if status==Some(4)&&(exposed>0||reserve_crossed){assert_eq!(stores,0,"aborted candidate must not be retained");}
   if reserve_crossed&&status==Some(4){reserve_yields+=1;}
   if status.is_none(){exhausted=total==initial;break;}
  }
  if mode<2{assert_eq!(reserve_writes,0);}
  println!("R22L LIFE initial={initial} stream={si} mode={mode} reserve_writes={reserve_writes} reserve_final={} budget_writes={budget_writes} completed={completed} correct={correct} provisional={yields} recognized={recognized} reserve_yields={reserve_yields} exhausted={exhausted} spent={total} remaining={}",w.cell(342).unwrap(),initial-total);
 }
 }
 }
}


// C39-R23a: close a finite native compute exchange loop after recognition.
// R22l native run 47484352523: fixed1 32/42 correct, fixed3 30/42,
// conditioned 30/42, unconditional 30/42; no conditioned releases in
// 6 lives, unconditional releases in 4/6 without extra correct outcomes.
// Stop reserve tuning. Reconnect C39 learned recipe production with the
// earlier C36 paid exchange mechanism. Buyer checks 3 separate labels via
// its own CIL interpreter; no host award, no credit refill, finite buyer
// inventory. Challenge labels are external inputs; buyer is not learning
// and has no privileged full-domain verdict. Polling costs are charged.
// This is a known-task engineering gate, not independent generalization.
fn r23a_buyer(reward:i64)->Vec<Op>{vec![
Op::Const{dst:3,value:65,next:1},
Op::Read{dst:0,address:3,next:2},
Op::Branch{test:0,nonzero:3,zero:0},
Op::Const{dst:1,value:1,next:4},
Op::Sub{dst:0,lhs:0,rhs:1,next:5},
Op::Branch{test:0,nonzero:173,zero:6},
Op::Const{dst:3,value:99,next:7},
Op::Read{dst:2,address:3,next:8},
Op::Const{dst:3,value:100,next:9},
Op::Add{dst:2,lhs:2,rhs:3,next:10},
Op::Const{dst:3,value:352,next:11},
Op::Write{address:3,value:2,next:12},
Op::Const{dst:3,value:2400,next:13},
Op::Read{dst:0,address:3,next:14},
Op::Const{dst:1,value:100,next:15},
Op::Const{dst:3,value:352,next:16},
Op::Read{dst:3,address:3,next:17},
Op::Sub{dst:3,lhs:1,rhs:3,next:18},
Op::Branch{test:3,nonzero:19,zero:56},
Op::Read{dst:2,address:1,next:20},
Op::Branch{test:2,nonzero:21,zero:36},
Op::Const{dst:3,value:1,next:22},
Op::Sub{dst:2,lhs:2,rhs:3,next:23},
Op::Branch{test:2,nonzero:24,zero:39},
Op::Const{dst:3,value:1,next:25},
Op::Sub{dst:2,lhs:2,rhs:3,next:26},
Op::Branch{test:2,nonzero:27,zero:42},
Op::Const{dst:3,value:1,next:28},
Op::Sub{dst:2,lhs:2,rhs:3,next:29},
Op::Branch{test:2,nonzero:30,zero:45},
Op::Const{dst:3,value:1,next:31},
Op::Sub{dst:2,lhs:2,rhs:3,next:32},
Op::Branch{test:2,nonzero:33,zero:48},
Op::Const{dst:3,value:1,next:34},
Op::Sub{dst:2,lhs:2,rhs:3,next:35},
Op::Branch{test:2,nonzero:172,zero:51},
Op::Const{dst:3,value:2401,next:37},
Op::Read{dst:2,address:3,next:38},
Op::Add{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2401,next:40},
Op::Read{dst:2,address:3,next:41},
Op::Sub{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2402,next:43},
Op::Read{dst:2,address:3,next:44},
Op::Add{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2402,next:46},
Op::Read{dst:2,address:3,next:47},
Op::Sub{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2401,next:49},
Op::Read{dst:2,address:3,next:50},
Op::LessThan{dst:0,lhs:0,rhs:2,next:54},
Op::Const{dst:3,value:2401,next:52},
Op::Read{dst:2,address:3,next:53},
Op::LessThan{dst:0,lhs:2,rhs:0,next:54},
Op::Const{dst:2,value:1,next:55},
Op::Add{dst:1,lhs:1,rhs:2,next:15},
Op::Const{dst:3,value:2403,next:57},
Op::Read{dst:2,address:3,next:58},
Op::Sub{dst:0,lhs:0,rhs:2,next:59},
Op::Branch{test:0,nonzero:172,zero:60},
Op::Const{dst:3,value:99,next:61},
Op::Read{dst:2,address:3,next:62},
Op::Const{dst:3,value:100,next:63},
Op::Add{dst:2,lhs:2,rhs:3,next:64},
Op::Const{dst:3,value:352,next:65},
Op::Write{address:3,value:2,next:66},
Op::Const{dst:3,value:2404,next:67},
Op::Read{dst:0,address:3,next:68},
Op::Const{dst:1,value:100,next:69},
Op::Const{dst:3,value:352,next:70},
Op::Read{dst:3,address:3,next:71},
Op::Sub{dst:3,lhs:1,rhs:3,next:72},
Op::Branch{test:3,nonzero:73,zero:110},
Op::Read{dst:2,address:1,next:74},
Op::Branch{test:2,nonzero:75,zero:90},
Op::Const{dst:3,value:1,next:76},
Op::Sub{dst:2,lhs:2,rhs:3,next:77},
Op::Branch{test:2,nonzero:78,zero:93},
Op::Const{dst:3,value:1,next:79},
Op::Sub{dst:2,lhs:2,rhs:3,next:80},
Op::Branch{test:2,nonzero:81,zero:96},
Op::Const{dst:3,value:1,next:82},
Op::Sub{dst:2,lhs:2,rhs:3,next:83},
Op::Branch{test:2,nonzero:84,zero:99},
Op::Const{dst:3,value:1,next:85},
Op::Sub{dst:2,lhs:2,rhs:3,next:86},
Op::Branch{test:2,nonzero:87,zero:102},
Op::Const{dst:3,value:1,next:88},
Op::Sub{dst:2,lhs:2,rhs:3,next:89},
Op::Branch{test:2,nonzero:172,zero:105},
Op::Const{dst:3,value:2405,next:91},
Op::Read{dst:2,address:3,next:92},
Op::Add{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2405,next:94},
Op::Read{dst:2,address:3,next:95},
Op::Sub{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2406,next:97},
Op::Read{dst:2,address:3,next:98},
Op::Add{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2406,next:100},
Op::Read{dst:2,address:3,next:101},
Op::Sub{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2405,next:103},
Op::Read{dst:2,address:3,next:104},
Op::LessThan{dst:0,lhs:0,rhs:2,next:108},
Op::Const{dst:3,value:2405,next:106},
Op::Read{dst:2,address:3,next:107},
Op::LessThan{dst:0,lhs:2,rhs:0,next:108},
Op::Const{dst:2,value:1,next:109},
Op::Add{dst:1,lhs:1,rhs:2,next:69},
Op::Const{dst:3,value:2407,next:111},
Op::Read{dst:2,address:3,next:112},
Op::Sub{dst:0,lhs:0,rhs:2,next:113},
Op::Branch{test:0,nonzero:172,zero:114},
Op::Const{dst:3,value:99,next:115},
Op::Read{dst:2,address:3,next:116},
Op::Const{dst:3,value:100,next:117},
Op::Add{dst:2,lhs:2,rhs:3,next:118},
Op::Const{dst:3,value:352,next:119},
Op::Write{address:3,value:2,next:120},
Op::Const{dst:3,value:2408,next:121},
Op::Read{dst:0,address:3,next:122},
Op::Const{dst:1,value:100,next:123},
Op::Const{dst:3,value:352,next:124},
Op::Read{dst:3,address:3,next:125},
Op::Sub{dst:3,lhs:1,rhs:3,next:126},
Op::Branch{test:3,nonzero:127,zero:164},
Op::Read{dst:2,address:1,next:128},
Op::Branch{test:2,nonzero:129,zero:144},
Op::Const{dst:3,value:1,next:130},
Op::Sub{dst:2,lhs:2,rhs:3,next:131},
Op::Branch{test:2,nonzero:132,zero:147},
Op::Const{dst:3,value:1,next:133},
Op::Sub{dst:2,lhs:2,rhs:3,next:134},
Op::Branch{test:2,nonzero:135,zero:150},
Op::Const{dst:3,value:1,next:136},
Op::Sub{dst:2,lhs:2,rhs:3,next:137},
Op::Branch{test:2,nonzero:138,zero:153},
Op::Const{dst:3,value:1,next:139},
Op::Sub{dst:2,lhs:2,rhs:3,next:140},
Op::Branch{test:2,nonzero:141,zero:156},
Op::Const{dst:3,value:1,next:142},
Op::Sub{dst:2,lhs:2,rhs:3,next:143},
Op::Branch{test:2,nonzero:172,zero:159},
Op::Const{dst:3,value:2409,next:145},
Op::Read{dst:2,address:3,next:146},
Op::Add{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2409,next:148},
Op::Read{dst:2,address:3,next:149},
Op::Sub{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2410,next:151},
Op::Read{dst:2,address:3,next:152},
Op::Add{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2410,next:154},
Op::Read{dst:2,address:3,next:155},
Op::Sub{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2409,next:157},
Op::Read{dst:2,address:3,next:158},
Op::LessThan{dst:0,lhs:0,rhs:2,next:162},
Op::Const{dst:3,value:2409,next:160},
Op::Read{dst:2,address:3,next:161},
Op::LessThan{dst:0,lhs:2,rhs:0,next:162},
Op::Const{dst:2,value:1,next:163},
Op::Add{dst:1,lhs:1,rhs:2,next:123},
Op::Const{dst:3,value:2411,next:165},
Op::Read{dst:2,address:3,next:166},
Op::Sub{dst:0,lhs:0,rhs:2,next:167},
Op::Branch{test:0,nonzero:172,zero:168},
Op::Const{dst:2,value:1,next:169},
Op::Const{dst:3,value:reward,next:170},
Op::TransferCompute{recipient:2,amount:3,next:171},
Op::Const{dst:0,value:1,next:174},
Op::Const{dst:0,value:-1,next:174},
Op::Const{dst:0,value:0,next:174},
Op::Const{dst:3,value:353,next:175},
Op::Write{address:3,value:0,next:176},
Op::Const{dst:3,value:65,next:177},
Op::Const{dst:0,value:0,next:178},
Op::Write{address:3,value:0,next:0},
]}
#[test]
fn c39_r23a_paid_recipe_exchange(){
 let tasks=vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![12],vec![1,4,2,5,1],vec![5,0,0,4,4]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 for reward in [0_i64,2_000_000]{
  let mut code=actor();
  // Status is held until the paid buyer acknowledges by clearing cell65.
  // Use same-PID reset after all terminal status values, including 2.
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let producer_initial=12_000_000_u64;let buyer_initial=64_000_000_u64;let initial=producer_initial+buyer_initial;
  w.load(Process::new(1,code,producer_initial)).unwrap();
  let buyer=r23a_buyer(reward);assert_eq!(buyer.len(),179);
  w.load(Process::new(2,buyer,buyer_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut producer_steps,mut buyer_steps,mut sales,mut transferred)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut completed,mut correct,mut wrong,mut rejected)=(0_u64,0_u64,0_u64,0_u64);let mut exhausted=false;
  'life: for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let start=total;let mut hits=0_u64;
   loop{
    if w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0||total-start>=40_000_000{exhausted=w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0;println!("R23A CENSORED reward={reward} epoch={epoch} status={status:?} steps={} producer={} buyer={}",total-start,w.process(1).unwrap().credits,w.process(2).unwrap().credits);break 'life;}
    let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{producer_steps+=1;if ev.pc==1803{hits+=1;}}else{assert_eq!(ev.process,2);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transferred+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if ev.process==1&&k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&k==65{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if ev.process==2&&k==353{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if ev.process==2&&k==65&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1){if errors==0{correct+=1;}else{wrong+=1;}}if decision==Some(-1){rejected+=1;}
      println!("R23A EPOCH reward={reward} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} producer={} buyer={} spent={} selected={selected:?}",w.process(1).unwrap().credits,w.process(2).unwrap().credits,total-start);break;}
    }
   }
  }
  assert_eq!(producer_steps+buyer_steps,total);
  assert_eq!(w.process(1).unwrap().credits,producer_initial+transferred-producer_steps);
  assert_eq!(w.process(2).unwrap().credits,buyer_initial-transferred-buyer_steps);
  println!("R23A LIFE reward={reward} completed={completed} correct={correct} wrong={wrong} rejected={rejected} exhausted={exhausted} producer_steps={producer_steps} buyer_steps={buyer_steps} paid_sales={sales} transferred={transferred} producer={} buyer={}",w.process(1).unwrap().credits,w.process(2).unwrap().credits);
 }
}

// C39-R23b: finite-resource service economics under two demand regimes.
// R23a native 47484683907 source fc696ae, zero-price producer exhausted
// after three correct epochs; 2M price completed seven (six correct,
// one outside-domain exception rejected), six paid sales, 12M transfer,
// producer cost 14575773 and final 9424227. Buyer cost 14575773 plus
// transfers; initial buyer 64M, final 37424227. No energy creation.
// R23b reuses exact paid verifier and producer, same initial inventory,
// compares three prices and two fixed demand streams. Distinct recipes
// need not be distinct functions. Count false paid separately from correct
// service and net balances; no assumption of buyer benefit or indefinite
// viability. Price is set by researcher, not negotiated or learned.
// No changes to old gate. B3/B4 NOT_MET; generic CI still red.
#[test]
fn c39_r23b_demand_and_price_economics(){
 // Both streams contain seven requests. Recurring demand repeats
 // two known tasks; changing demand contains seven distinct recipes.
 // These are frozen diagnostic streams, not blind or semantically disjoint.
 let streams=[
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![12],vec![1,4,2,5,1],vec![5,0,0,4,4]],
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3],vec![4,5,4,2,2],vec![4,4,4,4,3],vec![12]]
 ];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 for (si,tasks) in streams.iter().enumerate(){
 for reward in [1_000_000_i64,2_000_000,3_000_000]{
  let mut code=actor();
  // Status is held until the paid buyer acknowledges by clearing cell65.
  // Use same-PID reset after all terminal status values, including 2.
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let producer_initial=12_000_000_u64;let buyer_initial=64_000_000_u64;let initial=producer_initial+buyer_initial;
  w.load(Process::new(1,code,producer_initial)).unwrap();
  let buyer=r23a_buyer(reward);assert_eq!(buyer.len(),179);
  w.load(Process::new(2,buyer,buyer_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut producer_steps,mut buyer_steps,mut sales,mut transferred)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut completed,mut correct,mut wrong,mut rejected)=(0_u64,0_u64,0_u64,0_u64);let mut exhausted=false;let mut accepted=0_u64;let mut false_paid=0_u64;let mut recognition_correct=0_u64;
  'life: for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let start=total;let mut hits=0_u64;
   loop{
    if w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0||total-start>=40_000_000{exhausted=w.process(1).unwrap().credits==0||w.process(2).unwrap().credits==0;println!("R23B CENSORED stream={si} reward={reward} epoch={epoch} status={status:?} steps={} producer={} buyer={}",total-start,w.process(1).unwrap().credits,w.process(2).unwrap().credits);break 'life;}
    let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{producer_steps+=1;if ev.pc==1803{hits+=1;}}else{assert_eq!(ev.process,2);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transferred+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if ev.process==1&&k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&k==65{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if ev.process==2&&k==353{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if ev.process==2&&k==65&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1){if errors==0{correct+=1;}else{wrong+=1;}}if decision==Some(-1){rejected+=1;}if decision==Some(1){accepted+=1;if errors>0{false_paid+=1;}}if status==Some(1)&&errors==0&&hits>0{recognition_correct+=1;}
      println!("R23B EPOCH stream={si} reward={reward} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} producer={} buyer={} spent={} selected={selected:?}",w.process(1).unwrap().credits,w.process(2).unwrap().credits,total-start);break;}
    }
   }
  }
  assert_eq!(producer_steps+buyer_steps,total);
  assert_eq!(w.process(1).unwrap().credits,producer_initial+transferred-producer_steps);
  assert_eq!(w.process(2).unwrap().credits,buyer_initial-transferred-buyer_steps);
  println!("R23B LIFE stream={si} reward={reward} accepted={accepted} false_paid={false_paid} recognition_correct={recognition_correct} net_producer={} net_buyer={} net_world={} completed={completed} correct={correct} wrong={wrong} rejected={rejected} exhausted={exhausted} producer_steps={producer_steps} buyer_steps={buyer_steps} paid_sales={sales} transferred={transferred} producer={} buyer={}",transferred as i64-producer_steps as i64,-(transferred as i64)-(buyer_steps as i64),-(total as i64),w.process(1).unwrap().credits,w.process(2).unwrap().credits);
 }
 }
}


// C39-R23c: opportunity cost of purchase versus self-production.
// R23b native 47485015757, source a7b95f8. Price 3M: repeated demand
// producer net +3424227, buyer net -32575773; changing demand producer
// net -3017850, buyer net -39017850. Both six correct, one rejected.
// Buyers pay for polling as well as transfers. To measure a concrete
// alternative, give a single actor the buyer's 64M initial endowment,
// the same producer algorithm and four-slot bank, and exactly the
// buyer's paid three-label verifier. No external award, no free verdict,
// no second actor, and the same strict world storage/node caps.
// The solo verifier has all original instructions except a no-transfer
// instruction in place of the purchase, and returns directly to entry.
// Compare actual native paid steps to R23b's completed 3M-price lives.
// Not a claim that all buyers could already construct a producer.
// No host scheduling change; known tasks, no new generalization claim.
#[test]
fn c39_r23c_buyer_self_production_counterfactual(){
 let streams=[
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![1,4,2,5,1],vec![5,0,0,4,4],vec![12],vec![1,4,2,5,1],vec![5,0,0,4,4]],
 vec![vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3],vec![4,5,4,2,2],vec![4,4,4,4,3],vec![12]]
 ];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];

 for (si,tasks) in streams.iter().enumerate(){
  let mut code=actor();let offset=code.len();assert_eq!(offset,2181);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:offset};}
  let verify=r23a_buyer(0);assert_eq!(verify.len(),179);
  for (i,op) in verify.into_iter().enumerate(){
   let relocated=match op{
    Op::Const{dst,value,next}=>Op::Const{dst,value,next:next+offset},
    Op::Read{dst,address,next}=>Op::Read{dst,address,next:next+offset},
    Op::Write{address,value,next}=>Op::Write{address,value,next:if i==178{496}else{next+offset}},
    Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:next+offset},
    Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:next+offset},
    Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:next+offset},
    Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:nonzero+offset,zero:zero+offset},
    Op::TransferCompute{next,..}=>Op::Const{dst:3,value:0,next:next+offset},
    _=>panic!("unexpected verifier opcode"),
   };code.push(relocated);
  }
  assert_eq!(code.len(),2360);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let initial=64_000_000_u64;w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut solver_steps,mut verification_steps,mut completed,mut correct,mut rejected,mut false_accepted)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let start=total;let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let mut hits=0_u64;
   while total<initial&&total-start<32_000_000{
    let pc=w.process(1).unwrap().pc;if pc==1803{hits+=1;}if pc<offset{solver_steps+=1;}else{verification_steps+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65&&pc<offset{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if k==353&&pc>=offset{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if k==65&&pc>=offset&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1)&&errors==0&&decision==Some(1){correct+=1;}if decision==Some(-1){rejected+=1;}if decision==Some(1)&&errors>0{false_accepted+=1;}break;}
    }
   }
   println!("R23C EPOCH stream={si} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} spent={} remaining={} selected={selected:?}",total-start,initial-total);
   assert_eq!(completed,epoch as u64+1);
  }
  assert_eq!(total,solver_steps+verification_steps);
  assert_eq!(w.process(1).unwrap().credits,initial-total);
  let exchange_buyer=[32_575_773_i64,39_017_850][si];
  let exchange_world=[29_151_546_i64,42_035_700][si];
  println!("R23C LIFE stream={si} completed={completed} correct={correct} rejected={rejected} false_accepted={false_accepted} solver_steps={solver_steps} verification_steps={verification_steps} solo_spent={total} prior_buyer_cost={exchange_buyer} prior_world_cost={exchange_world} buyer_saving={} world_saving={}",exchange_buyer-total as i64,exchange_world-total as i64);
  assert_eq!((completed,correct,rejected,false_accepted),(7,6,1,0));
 }
}

// R23d: distinct one-shot buyers; seller pays learning before demand.
// R23c native 47486079933: same-capability recurring buyer self-production
// 14575770 vs purchase 32575773; changing 21017838 vs 39017850.
// Same buyer's repeat purchase is economically dominated.
// Each arriving buyer has a finite pre-budgeted external endowment;
// aggregate inventory includes not-yet-arrived buyers. Native Halt reclaims
// unused credit to neutral pool, which is never drawn. No host replenishment
// of the continuing seller. Cold reference actually executes solver+verifier
// separately for each target; comparison assumes independent one-shot needs,
// not buyers who could share or retain a recipe. Fixed known tasks/prices.
fn r23d_cold_costs()->[u64;2]{
 let streams=[vec![vec![1,4,2,5,1]],vec![vec![5,0,0,4,4]]];
 let mut costs=[0_u64;2];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];

 for (si,tasks) in streams.iter().enumerate(){
  let mut code=actor();let offset=code.len();assert_eq!(offset,2181);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:offset};}
  let verify=r23a_buyer(0);assert_eq!(verify.len(),179);
  for (i,op) in verify.into_iter().enumerate(){
   let relocated=match op{
    Op::Const{dst,value,next}=>Op::Const{dst,value,next:next+offset},
    Op::Read{dst,address,next}=>Op::Read{dst,address,next:next+offset},
    Op::Write{address,value,next}=>Op::Write{address,value,next:if i==178{496}else{next+offset}},
    Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:next+offset},
    Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:next+offset},
    Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:next+offset},
    Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:nonzero+offset,zero:zero+offset},
    Op::TransferCompute{next,..}=>Op::Const{dst:3,value:0,next:next+offset},
    _=>panic!("unexpected verifier opcode"),
   };code.push(relocated);
  }
  assert_eq!(code.len(),2360);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let initial=64_000_000_u64;w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut solver_steps,mut verification_steps,mut completed,mut correct,mut rejected,mut false_accepted)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let start=total;let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let mut hits=0_u64;
   while total<initial&&total-start<32_000_000{
    let pc=w.process(1).unwrap().pc;if pc==1803{hits+=1;}if pc<offset{solver_steps+=1;}else{verification_steps+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65&&pc<offset{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if k==353&&pc>=offset{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if k==65&&pc>=offset&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1)&&errors==0&&decision==Some(1){correct+=1;}if decision==Some(-1){rejected+=1;}if decision==Some(1)&&errors>0{false_accepted+=1;}break;}
    }
   }
   println!("R23D COLD stream={si} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} spent={} remaining={} selected={selected:?}",total-start,initial-total);
   assert_eq!(completed,epoch as u64+1);
  }
  assert_eq!(total,solver_steps+verification_steps);
  assert_eq!(w.process(1).unwrap().credits,initial-total);
  assert_eq!((completed,correct,rejected,false_accepted),(1,1,0,0));
  costs[si]=total;
 }
 costs
}

#[test]
fn c39_r23d_amortized_one_shot_service(){
 let cold=r23d_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 for reward in [500_000_i64,1_000_000]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let seller_initial=16_000_000_u64;let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  for epoch in 0..customers+2{
   let index=(epoch%2)as usize;let p=&tasks[index];let training=epoch<2;
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   if !training{let mut buyer=r23a_buyer(reward);buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);w.load(Process::new(id,buyer,buyer_initial)).unwrap();pending-=buyer_initial;}
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let prev_buyer=buyer_steps;let prev_sales=sales;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    assert!(total-start<32_000_000);assert!(w.process(1).unwrap().credits>0);let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{seller_steps+=1;if ev.pc==1803{hits+=1;}}else{assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert_eq!(*v,1);
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);
      if training{set(&mut w,65,0);break;}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,1);}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert_eq!(decision,Some(1));assert_eq!(w.cell(65),Some(0));break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);}
   else{
    assert_eq!(sales-prev_sales,1);assert_eq!(hits,1);assert_eq!(errors,0);correct_sales+=1;
    let cost=buyer_steps-prev_buyer+reward as u64;assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];if cost<cold[index]{positive_customers+=1;}
    println!("R23D SALE reward={reward} epoch={epoch} target={index} cold={} buyer_cost={cost} seller_remaining={} seller_net={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits,w.process(1).unwrap().credits as i64-seller_initial as i64);
   }
  }
  assert_eq!(pending,0);assert_eq!(sales,customers);assert_eq!(correct_sales,customers);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps);
  assert_eq!(w.available_compute_pool(),customers*buyer_initial-buyer_cost);
  println!("R23D LIFE reward={reward} cold={cold:?} sales={sales} correct_sales={correct_sales} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} buyer_saving={} positive_customers={positive_customers} world_spent={total} world_saving={}",transfers as i64-seller_steps as i64,reference as i64-buyer_cost as i64,reference as i64-total as i64);
 }
}

// C39-R23e: demand shift, new knowledge versus cache-only service.
// R23d native 47487569691 source 7eaabad: 1M price 16 correct sales,
// seller +3915985, buyers 16093043 vs independent cold 95928680,
// world 12177058 incl 11990988 pretraining (saves 83751622).
// R23e reuses the one-shot buyer contract, introduces two additional
// previously studied recipes, interleaves them with known demand.
// Both arms prelearn the same two tasks at paid cost. After two records
// cache-only refuses misses; full learner acquires new models.
// Reference cold costs executed natively for all four tasks. For refusals,
// include counterfactual cold solve cost in adjusted buyer/world totals;
// no claim the declined buyer actually performed that solve.
// Fixed prices, scripted demand, external staged arrivals, no autonomous
// pricing or novelty guarantee. B3/B4 NOT_MET; broad CI remains red.
fn r23e_cold_costs()->[u64;4]{
 let streams=[vec![vec![1,4,2,5,1]],vec![vec![5,0,0,4,4]],vec![vec![0,0,0,3,4]],vec![vec![2,5,3,4,3]]];
 let mut costs=[0_u64;4];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];

 for (si,tasks) in streams.iter().enumerate(){
  let mut code=actor();let offset=code.len();assert_eq!(offset,2181);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:offset};}
  let verify=r23a_buyer(0);assert_eq!(verify.len(),179);
  for (i,op) in verify.into_iter().enumerate(){
   let relocated=match op{
    Op::Const{dst,value,next}=>Op::Const{dst,value,next:next+offset},
    Op::Read{dst,address,next}=>Op::Read{dst,address,next:next+offset},
    Op::Write{address,value,next}=>Op::Write{address,value,next:if i==178{496}else{next+offset}},
    Op::Add{dst,lhs,rhs,next}=>Op::Add{dst,lhs,rhs,next:next+offset},
    Op::Sub{dst,lhs,rhs,next}=>Op::Sub{dst,lhs,rhs,next:next+offset},
    Op::LessThan{dst,lhs,rhs,next}=>Op::LessThan{dst,lhs,rhs,next:next+offset},
    Op::Branch{test,nonzero,zero}=>Op::Branch{test,nonzero:nonzero+offset,zero:zero+offset},
    Op::TransferCompute{next,..}=>Op::Const{dst:3,value:0,next:next+offset},
    _=>panic!("unexpected verifier opcode"),
   };code.push(relocated);
  }
  assert_eq!(code.len(),2360);
  let mut w=World::with_strict_capacity(768,2560,3328);
  let initial=64_000_000_u64;w.load(Process::new(1,code,initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut solver_steps,mut verification_steps,mut completed,mut correct,mut rejected,mut false_accepted)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);
  for(epoch,p)in tasks.iter().enumerate(){
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let start=total;let(mut status,mut decision)=(None,None);let mut queries=Vec::new();let mut selected=Vec::new();let mut errors=0_u64;let mut hits=0_u64;
   while total<initial&&total-start<32_000_000{
    let pc=w.process(1).unwrap().pc;if pc==1803{hits+=1;}if pc<offset{solver_steps+=1;}else{verification_steps+=1;}
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory(),Some(initial-total));
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if let EventKind::CellWritten{key:k,value:v}=ev.kind{
     if k==64{assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if k==65&&pc<offset{assert!(status.is_none());status=Some(v);if v==1{selected=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}}}
     if k==353&&pc>=offset{assert!(status.is_some()&&decision.is_none());decision=Some(v);let expected=if status==Some(1){if challenge.iter().all(|x|eval(&selected,*x)==target(p,*x)){1}else{-1}}else{0};assert_eq!(v,expected);}
     if k==65&&pc>=offset&&v==0{assert!(decision.is_some());completed+=1;if status==Some(1)&&errors==0&&decision==Some(1){correct+=1;}if decision==Some(-1){rejected+=1;}if decision==Some(1)&&errors>0{false_accepted+=1;}break;}
    }
   }
   println!("R23E COLD stream={si} epoch={epoch} status={status:?} decision={decision:?} errors={errors} hits={hits} spent={} remaining={} selected={selected:?}",total-start,initial-total);
   assert_eq!(completed,epoch as u64+1);
  }
  assert_eq!(total,solver_steps+verification_steps);
  assert_eq!(w.process(1).unwrap().credits,initial-total);
  assert_eq!((completed,correct,rejected,false_accepted),(1,1,0,0));
  costs[si]=total;
 }
 costs
}

#[test]
fn c39_r23e_shifted_demand_learning_gate(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let demand=[0_usize,1,2,3,0,1,2,3,0,1,2,3,0,1,2,3];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 for cache_only in [false,true]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // The same paid miss gate runs in both arms. Cache-only is enabled
  // when the second FIFO slot is valid, not by a host task identifier.
  // Before two learned records both arms can acquire knowledge.
  assert_eq!(code.len(),2184);
  code[1736]=Op::Const{dst:3,value:344,next:2184};
  code.extend([
   Op::Read{dst:0,address:3,next:2185},
   Op::Branch{test:0,nonzero:2186,zero:2189},
   Op::Const{dst:3,value:769,next:2187},
   Op::Read{dst:0,address:3,next:2188},
   Op::Branch{test:0,nonzero:1906,zero:2189},
   Op::Const{dst:0,value:0,next:1737},
  ]);
  assert_eq!(code.len(),2190);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let seller_initial=16_000_000_u64;let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,i64::from(cache_only))]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  for epoch in 0..customers+2{
   let training=epoch<2;let index=if training{epoch as usize}else{demand[(epoch-2)as usize]};let p=&tasks[index];
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   if !training{let mut buyer=r23a_buyer(reward);buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);w.load(Process::new(id,buyer,buyer_initial)).unwrap();pending-=buyer_initial;}
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let prev_buyer=buyer_steps;let prev_sales=sales;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    assert!(total-start<32_000_000);assert!(w.process(1).unwrap().credits>0);let before=w.process(1).unwrap().credits;
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{seller_steps+=1;if ev.pc==1803{hits+=1;}}else{assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}}
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{assert_eq!(status,Some(1));set(&mut w,65,0);break;}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);}
   else{
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let cost=buyer_steps-prev_buyer+fee;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R23E SALE cache_only={cache_only} epoch={epoch} target={index} sold={sold} hits={hits} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(pending,0);assert_eq!(sales+refusals,customers);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps);
  assert_eq!(w.available_compute_pool(),customers*buyer_initial-buyer_cost);
  println!("R23E LIFE cache_only={cache_only} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
}

// C39-R23f: paid quiescence versus continuous polling.
// R23e native 47493462600 source b526304: full learning sold 16/16,
// producer +515602, buyer adjusted saving 42059772, world saving 42575374;
// cache-only sold 8/16, producer -4045843, fallback-adjusted world saving
// 35863638. First acquisition buyers had negative individual savings.
// R23f freezes same known shifted stream and full learning in both arms.
// A zero-credit customer is naturally ineligible under existing scheduler.
// Deposit into neutral pool is paid; seller transfers one existing credit
// after status, buyer spends it drawing its exact deposit. Observer checks
// each deposit/wake/draw, no zero-credit pool-paid execution enabled.
// This is a staged single-customer cooperative protocol, NOT protected
// escrow; other actors could consume pooled inventory. No kernel change,
// autonomous pricing or general survival claim. No new heldout targets.
// B3/B4 NOT_MET, broad CI red.
// R23f original native failure: run 47496789832, source 3383f30,
// polling arm completed 16/16; sleeping arm failed at wake assertion
// (customer already had 15994452 credits). Training observer cleared
// status and advanced PID before the seller executed its pending wake
// branch. The stale training publication therefore woke the next buyer
// before its own task completed; its later publication attempted a second
// wake. Drain paid acknowledgement to pc496 with zero customer PID;
// assert publication and exactly one wake in each customer epoch.
// Both arms pay identical training drain costs. No failed evidence erased.
// Recovery is only tested in the cooperative staged protocol, not yet
// protected from competing draws.
#[test]
fn c39_r23f_paid_buyer_quiescence(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let demand=[0_usize,1,2,3,0,1,2,3,0,1,2,3,0,1,2,3];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 for sleeping in [false,true]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let seller_initial=16_000_000_u64;let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);
  for epoch in 0..customers+2{
   let training=epoch<2;let index=if training{epoch as usize}else{demand[(epoch-2)as usize]};let p=&tasks[index];
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    assert!(total-start<32_000_000);assert!(w.process(1).unwrap().credits>0);let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-4);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-4);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{assert_eq!(status,Some(1));set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);}
   else{
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R23F SALE sleeping={sleeping} epoch={epoch} target={index} sold={sold} hits={hits} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(pending,0);assert_eq!(sales+refusals,customers);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.available_compute_pool(),customers*buyer_initial-buyer_cost);
  println!("R23F LIFE sleeping={sleeping} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
}


// C39-R23g: shared-pool sleep contention and cooperative private custody.
// R23f1 native 47510747355, source f446825: both 16/16 sales; sleeping
// buyer steps 5184 vs polling 3493405, total 15489677 vs 18977791,
// seller net +515491 vs +515614; all 16 buyers benefit vs 14/16 polling.
// Isolate the resource mechanism in a small native 2x2 causal experiment.
// Buyer pays 5 instructions and parks 995 of its 1000 credits either
// in neutral pool or directly with a cooperative service actor. The
// service actor pays a fixed delay and wakes buyer with 1 or 996 credits.
// Third actor attempts an ordinary paid 995-credit draw; no privilege,
// injected credits, scheduler edits or host verdict. The custody arm
// assumes honest and solvent seller, not ownership-enforced escrow.
// No new life-policy or open-ended evolution claim.
#[test]
fn c39_r23g_quiescence_pool_contention(){
 for custody in [false,true]{for competing in [false,true]{
  let mut w=World::with_strict_capacity(32,64,128);
  let buyer=vec![
   Op::Const{dst:2,value:1,next:1},
   Op::SenseOwnCredits{dst:0,next:2},
   Op::Const{dst:1,value:3,next:3},
   Op::Sub{dst:0,lhs:0,rhs:1,next:4},
   if custody{Op::TransferCompute{recipient:2,amount:0,next:5}}else{Op::ReturnCompute{amount:0,next:5}},
   if custody{Op::Const{dst:1,value:1,next:6}}else{Op::TryDrawCompute{amount:0,dst:1,next:6}},
   Op::Const{dst:3,value:10,next:7},
   Op::Write{address:3,value:1,next:8},
   Op::Halt,
  ];
  let seller=vec![
   Op::Const{dst:0,value:20,next:1},
   Op::Const{dst:1,value:1,next:2},
   Op::Sub{dst:0,lhs:0,rhs:1,next:3},
   Op::Branch{test:0,nonzero:2,zero:4},
   Op::Const{dst:2,value:2,next:5},
   Op::Const{dst:3,value:if custody{996}else{1},next:6},
   Op::TransferCompute{recipient:2,amount:3,next:7},
   Op::Halt,
  ];
  let competitor=vec![
   Op::Const{dst:0,value:995,next:1},
   Op::TryDrawCompute{amount:0,dst:1,next:2},
   Op::Branch{test:1,nonzero:3,zero:1},
   Op::Halt,
  ];
  w.load(Process::new(1,seller,2000)).unwrap();
  w.load(Process::new(2,buyer,1000)).unwrap();
  if competing{w.load(Process::new(3,competitor,12)).unwrap();}
  let initial=3000+if competing{12}else{0};
  let(mut steps,mut sleeping_steps,mut parked,mut woke,mut competing_draws)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let mut buyer_draw=None;
  while steps<256{
   let before=w.process(2).unwrap().credits;
   let before_seller=w.process(1).unwrap().credits;
   let pool=w.available_compute_pool();
   if !w.step(){break;}
   steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-steps));
   let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
   if before==0&&e.process!=2&&w.process(2).unwrap().credits==0{sleeping_steps+=1;}
   if e.process==2&&e.pc==4{
    assert_eq!(before,996);assert_eq!(w.process(2).unwrap().credits,0);
    if custody{assert_eq!(w.process(1).unwrap().credits-before_seller,995);assert_eq!(w.available_compute_pool(),pool);}
    else{assert_eq!(w.available_compute_pool()-pool,995);}
    parked+=1;
   }
   if e.process==1&&e.pc==6{
    assert_eq!(before,0);assert_eq!(w.process(2).unwrap().credits,if custody{996}else{1});
    assert_eq!(before_seller-w.process(1).unwrap().credits,if custody{997}else{2});woke+=1;
   }
   if let EventKind::ComputeDrawTried{requested,success,..}=&e.kind{
    assert_eq!(*requested,995);
    if e.process==3&&*success{competing_draws+=1;}
    if e.process==2{assert!(buyer_draw.is_none());buyer_draw=Some(*success);}
   }
  }
  assert!(steps<256);assert_eq!(parked,1);assert_eq!(woke,1);assert!(sleeping_steps>0);
  let stranded=!custody&&competing;
  assert_eq!(competing_draws,u64::from(stranded));
  assert_eq!(buyer_draw,if custody{None}else{Some(!stranded)});
  assert_eq!(w.cell(10),if stranded{None}else{Some(1)});
  assert_eq!(w.process(2).unwrap().credits,if stranded{0}else{992});
  assert_eq!(w.process(2).unwrap().stopped,!stranded);
  assert_eq!(w.available_compute_pool(),0);
  println!("R23G custody={custody} competing={competing} steps={steps} sleeping_steps={sleeping_steps} parked={parked} woke={woke} competing_draws={competing_draws} buyer_draw={buyer_draw:?} stranded={stranded} buyer={} seller={} competitor={:?}",w.process(2).unwrap().credits,w.process(1).unwrap().credits,w.process(3).map(|p|p.credits));
 }}
}


// C39-R23h: separate service execution from sleep-budget custody.
// R23g native 47511082069 source 8e69696: all four contention cases
// matched expectations. Public pool plus competing draw stranded buyer
// at zero after wake; direct private custody recovered 992 credits.
// Direct custody remains dependent on the same service actor's liveness.
// A separate trustee can return the deposit after service publication
// or a bounded paid polling deadline even when the seller has halted.
// The deadline is a number of charged observations, not wall-clock time.
// No host-mediated wake, refund, scheduling changes, pool refill, or
// guaranteed property rights. Test trustee failure as an explicit negative
// control; honest solvent trustee and a single staged buyer are assumptions.
// This is a resource/liveness gate, not a full C39 service economics run.
#[test]
fn c39_r23h_independent_custody_liveness(){
 for (independent,service_fault,trustee_fault) in [
  (false,false,false),(false,true,false),
  (true,false,false),(true,true,false),(true,false,true),(true,true,true)
 ]{
  let mut w=World::with_strict_capacity(32,64,128);
  let buyer=vec![
   Op::Const{dst:2,value:if independent{3}else{1},next:1},
   Op::SenseOwnCredits{dst:0,next:2},
   Op::Const{dst:1,value:3,next:3},
   Op::Sub{dst:0,lhs:0,rhs:1,next:4},
   Op::TransferCompute{recipient:2,amount:0,next:5},
   Op::Const{dst:3,value:10,next:6},
   Op::Const{dst:1,value:1,next:7},
   Op::Write{address:3,value:1,next:8},
   Op::Halt,
  ];
  let mut seller=vec![
   Op::Const{dst:0,value:20,next:1},
   Op::Const{dst:1,value:1,next:2},
   Op::Sub{dst:0,lhs:0,rhs:1,next:3},
   Op::Branch{test:0,nonzero:2,zero:4},
   Op::Const{dst:3,value:11,next:5},
   Op::Const{dst:2,value:1,next:6},
   Op::Write{address:3,value:2,next:if independent{10}else{7}},
   Op::Const{dst:2,value:2,next:8},
   Op::Const{dst:3,value:996,next:9},
   Op::TransferCompute{recipient:2,amount:3,next:10},
   Op::Halt,
  ];
  if service_fault{seller[4]=Op::Halt;}
  let mut trustee=vec![
   Op::Const{dst:0,value:60,next:1},
   Op::Const{dst:3,value:11,next:2},
   Op::Read{dst:1,address:3,next:3},
   Op::Branch{test:1,nonzero:8,zero:4},
   Op::Const{dst:1,value:1,next:5},
   Op::Sub{dst:0,lhs:0,rhs:1,next:6},
   Op::Branch{test:0,nonzero:2,zero:7},
   Op::Const{dst:1,value:2,next:8},
   Op::Const{dst:3,value:12,next:9},
   Op::Write{address:3,value:1,next:10},
   Op::Const{dst:2,value:2,next:11},
   Op::Const{dst:3,value:996,next:12},
   Op::TransferCompute{recipient:2,amount:3,next:13},
   Op::Halt,
  ];
  if trustee_fault{trustee[8]=Op::Halt;}
  w.load(Process::new(1,seller,2000)).unwrap();
  w.load(Process::new(2,buyer,1000)).unwrap();
  if independent{w.load(Process::new(3,trustee,2000)).unwrap();}
  set(&mut w,11,0);set(&mut w,12,0);
  let initial=3000_u64+if independent{2000}else{0};
  let(mut steps,mut buyer_steps,mut seller_steps,mut trustee_steps)=(0_u64,0_u64,0_u64,0_u64);
  let(mut deposits,mut wakes,mut parked_steps,mut checks)=(0_u64,0_u64,0_u64,0_u64);
  let mut returned_by=None;
  while steps<1024{
   let before=w.process(2).unwrap().credits;
   let recipient=if independent{3}else{1};
   let custodian_before=w.process(recipient).unwrap().credits;
   if !w.step(){break;}
   steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-steps));
   assert_eq!(w.available_compute_pool(),0);
   let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
   match e.process{1=>seller_steps+=1,2=>buyer_steps+=1,3=>trustee_steps+=1,_=>panic!("unknown actor")}
   if before==0&&w.process(2).unwrap().credits==0{assert_ne!(e.process,2);parked_steps+=1;}
   if e.process==3&&e.pc==2{checks+=1;}
   if e.process==2&&e.pc==4{
    assert_eq!(before,996);assert_eq!(w.process(2).unwrap().credits,0);
    assert_eq!(w.process(recipient).unwrap().credits-custodian_before,995);deposits+=1;
   }
   if (e.process==1&&e.pc==9)||(e.process==3&&e.pc==12){
    assert_eq!(e.process,recipient);assert_eq!(before,0);
    assert_eq!(w.process(2).unwrap().credits,996);
    assert_eq!(custodian_before-w.process(recipient).unwrap().credits,997);
    assert!(returned_by.is_none());returned_by=Some(e.process);wakes+=1;
   }
  }
  assert!(steps<1024);assert_eq!(steps,buyer_steps+seller_steps+trustee_steps);
  assert_eq!(deposits,1);assert!(parked_steps>0);
  let recovered=if independent{!trustee_fault}else{!service_fault};
  assert_eq!(wakes,u64::from(recovered));
  assert_eq!(returned_by,if recovered{Some(if independent{3}else{1})}else{None});
  assert_eq!(w.cell(11),Some(i64::from(!service_fault)));
  let receipt=if independent&&!trustee_fault{if service_fault{2}else{1}}else{0};
  assert_eq!(w.cell(12),Some(receipt));
  assert_eq!(w.cell(10),if recovered{Some(1)}else{None});
  assert_eq!(buyer_steps,if recovered{9}else{5});
  assert_eq!(w.process(2).unwrap().credits,if recovered{992}else{0});
  assert_eq!(w.process(2).unwrap().stopped,recovered);
  if independent&&service_fault{assert_eq!(checks,60);}
  if !independent{assert_eq!(checks,0);}
  println!("R23H independent={independent} service_fault={service_fault} trustee_fault={trustee_fault} recovered={recovered} service_status={} receipt={receipt} returned_by={returned_by:?} buyer_steps={buyer_steps} seller_steps={seller_steps} trustee_steps={trustee_steps} checks={checks} parked_steps={parked_steps} steps={steps} buyer={} seller={} trustee={:?}",w.cell(11).unwrap(),w.process(2).unwrap().credits,w.process(1).unwrap().credits,w.process(3).map(|p|p.credits));
 }
}


// C39-R23i: split custody and partial-refund recovery under fail-stop faults.
// R23h native 47511655972 source 0ea30a5: independent trustee recovered
// after seller halt (60 paid checks), but trustee halt stranded the buyer.
// Three equal shares, all debited by native transfers from the same buyer.
// Every live custodian returns its share after its own charged delay.
// Fault mask freezes all eight possible fail-stop combinations in advance.
// Buyer uses actual credit sensing, not a host recovery verdict. A bounded
// local work episode requires 500 credits; one returned share permits
// a lower-cost response but not that work. Two shares suffice.
// Compare single custody with split custody at matched total endowment.
// Extra trustee instruction/storage costs are counted. No promise of
// protection against dishonest trustees, no autonomous custody discovery.
#[test]
fn c39_r23i_split_custody_partial_recovery(){
 for split in [false,true]{for mask in 0_u32..8{
  let mut w=World::with_strict_capacity(32,64,192);
  // Initial credit 910: nine instructions before sleep, 901 held.
  // In both arms run exactly the same deposit sequence.
  // Split: 300+300+301; single: 0+0+901 to last custodian.
  let buyer=vec![
   Op::Const{dst:2,value:2,next:1},
   Op::Const{dst:0,value:if split{300}else{0},next:2},
   Op::TransferCompute{recipient:2,amount:0,next:3},
   Op::Const{dst:2,value:3,next:4},
   Op::TransferCompute{recipient:2,amount:0,next:5},
   Op::Const{dst:2,value:4,next:6},
   Op::Const{dst:0,value:if split{301}else{901},next:7},
   Op::Const{dst:1,value:0,next:8},
   Op::TransferCompute{recipient:2,amount:0,next:9},
   // Paid wake/recovery marker, then allow other refunds to arrive.
   // Wait for 20 charged iterations before evaluating real balance.
   Op::Const{dst:0,value:20,next:10},
   Op::Const{dst:1,value:1,next:11},
   Op::Sub{dst:0,lhs:0,rhs:1,next:12},
   Op::Branch{test:0,nonzero:11,zero:13},
   Op::SenseOwnCredits{dst:0,next:14},
   Op::Const{dst:1,value:500,next:15},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:16},
   Op::Branch{test:2,nonzero:17,zero:20},
   Op::Const{dst:3,value:10,next:18},
   Op::Const{dst:1,value:1,next:19},
   Op::Write{address:3,value:1,next:26},
   Op::Const{dst:3,value:10,next:21},
   Op::Const{dst:1,value:2,next:22},
   Op::Write{address:3,value:1,next:23},
   // A real additional 400 instructions, not a simulated workload.
   Op::Const{dst:0,value:199,next:24},
   Op::Sub{dst:0,lhs:0,rhs:2,next:25},
   Op::Branch{test:0,nonzero:24,zero:26},
   Op::Halt,
  ];
  // At the full-work branch register 2 is zero. Set it to one
  // for the paid countdown, leaving the earlier comparison unchanged.
  let mut buyer=buyer;
  buyer[23]=Op::Const{dst:0,value:199,next:27};
  buyer.push(Op::Const{dst:2,value:1,next:24});
  w.load(Process::new(1,buyer,910)).unwrap();
  for i in 0..3{
   let quantity=if split{if i==2{301}else{300}}else{if i==2{901}else{0}};
   let mut trustee=vec![
    Op::Const{dst:0,value:20+i as i64,next:1},
    Op::Const{dst:1,value:1,next:2},
    Op::Sub{dst:0,lhs:0,rhs:1,next:3},
    Op::Branch{test:0,nonzero:2,zero:4},
    Op::Const{dst:2,value:1,next:5},
    Op::Const{dst:3,value:quantity,next:6},
    Op::TransferCompute{recipient:2,amount:3,next:7},
    Op::Halt,
   ];
   if mask&(1<<i)!=0{trustee[4]=Op::Halt;}
   w.load(Process::new(2+i as u64,trustee,200)).unwrap();
  }
  let initial=1510_u64;
  let(mut steps,mut buyer_steps,mut deposited,mut refunded,mut wakes,mut parked_steps)=(0_u64,0_u64,0_u64,0_u64,0_u64,0_u64);
  let mut sensed=None;
  while steps<1024{
   let before=w.process(1).unwrap().credits;
   if !w.step(){break;}
   steps+=1;assert_eq!(w.total_compute_inventory(),Some(initial-steps));assert_eq!(w.available_compute_pool(),0);
   let e=w.events().last().unwrap();assert!(!matches!(&e.kind,EventKind::Trapped(_)));
   let after=w.process(1).unwrap().credits;
   if e.process==1{
    buyer_steps+=1;
    if [2,4,8].contains(&e.pc){deposited+=before-after-1;}
    if e.pc==8{assert_eq!(after,0);}
    if e.pc==13{sensed=Some(after);}
   }else{
    if before==0&&after==0{parked_steps+=1;}
    if after>before{
     assert_eq!(e.pc,6);refunded+=after-before;
     if before==0{wakes+=1;}
    }
   }
  }
  assert!(steps<1024);assert_eq!(deposited,901);
  let expected=if split{(0..3).filter(|i|mask&(1<<i)==0).map(|i|if i==2{301}else{300}).sum::<u64>()}else{if mask&4==0{901}else{0}};
  assert_eq!(refunded,expected);assert_eq!(wakes,u64::from(expected>0));assert!(parked_steps>0);
  let outcome=if expected==0{None}else if expected>=600{Some(2)}else{Some(1)};
  assert_eq!(w.cell(10),outcome);
  assert_eq!(w.process(1).unwrap().stopped,expected>0);
  assert_eq!(w.process(1).unwrap().credits,910+refunded-deposited-buyer_steps);
  if outcome==Some(2){assert!(sensed.unwrap()>=500);assert!(buyer_steps>=400);}
  if outcome==Some(1){assert!(sensed.unwrap()<500);}
  println!("R23I split={split} mask={mask:03b} deposited={deposited} refunded={refunded} wakes={wakes} parked_steps={parked_steps} sensed={sensed:?} outcome={outcome:?} buyer_steps={buyer_steps} world_steps={steps} remaining={}",w.process(1).unwrap().credits);
 }}
}

// C39-R24a: return to individual resource regulation after quiescence gates.
// R23i native 47512418676 source 7eae142: split recovered 7/8 vs single
// 4/8 fault masks; full bounded work 4/8 both; split additionally enabled
// three degraded responses. No claim of fault probability or durable
// resource ownership. Stop expanding researcher-authored custody variants.
// R24a integrates a native own-credit reserve gate into actual paid
// knowledge acquisition + reusable service, with quiet cooperative buyers.
// Paired 13M/16M initial seller budgets, no-floor vs 1M reserve; same
// known demand stream, prices, grammar, wake protocol. The gate runs on
// each enumerated candidate (not only misses), and may stop current
// search without retaining unverified result. No predicted future demand.
// Log all censored lives; partial-world costs are not comparable to
// full-service costs without accounting for unmet demand. Buyer deposits
// at risk if seller runs out. This is a fixed resource policy calibration,
// not learned price/cost estimation, not a generalization trial.
// B3/B4 NOT_MET, generic CI still red.
#[test]
fn c39_r24a_self_funded_learning_budget(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let demand=[0_usize,1,2,3,0,1,2,3,0,1,2,3,0,1,2,3];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 let sleeping=true;
 for seller_initial in [13_000_000_u64,16_000_000]{
 for bounded in [false,true]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if bounded{1_000_000}else{0})]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let mut reserve_yields=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;
  'life:
  for epoch in 0..customers+2{
   let training=epoch<2;let index=if training{epoch as usize}else{demand[(epoch-2)as usize]};let p=&tasks[index];
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     if !training{attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];}
     println!("R24A CENSORED initial={seller_initial} bounded={bounded} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-4);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-4);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("R24A TRAIN_REFUSED initial={seller_initial} bounded={bounded} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R24A SALE initial={seller_initial} bounded={bounded} epoch={epoch} target={index} sold={sold} hits={hits} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  println!("R24A LIFE initial={seller_initial} bounded={bounded} attempted={attempted} stranded={stranded} reserve_yields={reserve_yields} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
}

// C39-R24b: receipt-conditioned transition from bootstrap to reserve.
// R24a native 47512830642 source 6e26d67: at 13M initial credits,
// fixed 1M reserve aborted second training task, 4/16 sales, seller
// net -12074530, fallback-adjusted world saving -8743926. No reserve
// 16/16, seller +440711. At 16M both 16/16. This refutes uniform
// reserve as a general improvement in these known streams.
// R24b compares no reserve, fixed reserve and native balance-evidence
// gated reserve. In controlled single-buyer protocol, a >500k positive
// net balance delta during ack is evidence of payment (not general
// provenance). The CIL actor alone writes the reserve after observing
// this gain. No host-written sale flag, future demand or task ID.
// All arms drain acknowledgement before staging a new customer.
// At 12.5M initial budget the bootstrap may be fragile; retain censored
// outcomes. Fixed policy family, known task stream, no learned cost
// forecast or general open-ended evolution claim. B3/B4 NOT_MET.
#[test]
fn c39_r24b_receipt_conditioned_reserve(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let demand=[0_usize,1,2,3,0,1,2,3,0,1,2,3,0,1,2,3];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 let sleeping=true;
 for seller_initial in [12_500_000_u64,13_000_000,16_000_000]{
 for policy in [0_i64,1,2]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let mut reserve_activations=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;
  'life:
  for epoch in 0..customers+2{
   let training=epoch<2;let index=if training{epoch as usize}else{demand[(epoch-2)as usize]};let p=&tasks[index];
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     if !training{attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];}
     println!("R24B CENSORED initial={seller_initial} policy={policy} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-4);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-4);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==345{assert_eq!(policy,2);assert!(!training);assert!(transfers>0);assert_eq!(*v,1_000_000);reserve_activations+=1;assert_eq!(reserve_activations,1);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("R24B TRAIN_REFUSED initial={seller_initial} policy={policy} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R24B SALE initial={seller_initial} policy={policy} epoch={epoch} target={index} sold={sold} hits={hits} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  println!("R24B LIFE initial={seller_initial} policy={policy} attempted={attempted} stranded={stranded} reserve_yields={reserve_yields} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
}

// C39-R24c: cold-start self-funding without unpaid pretraining.
// R24b native 47513182360 source 316c6a7: 21 tests passed. At
// 12.5M initial, policies 0/1/2 sold 16/4/13 with net +440513,
// -11503450,-5405263; at 13M sold 16/4/15 with net +440513,
// -12074668,-1933033; at 16M all 16, no observed reserve benefit.
// Receipt gating mitigated premature protection but did not beat
// no reserve; actual sale-triggered update is not learned policy.
// R24c removes all unpaid training: empty four-slot memory, first
// task requested by paying customer. Same multiset in two demand
// orders, 8 easy,4 hard,2 each of other two known tasks; one cold
// hard request is moved from after easy repetitions to the front.
// 6M/12M x order x no-reserve/receipt reserve. All fees conserved.
// No host rescue, no additional seller endowment. Censor failure
// before payment and explicitly count unarrived demand; full adjusted
// world cost imputes independent solve for unmet needs, NOT observed
// completion. A stranded deposit remains at risk, not burned credits.
// No semantic novelty, price learning, robust escrow or B3/B4 claim.
#[test]
fn c39_r24c_cold_start_demand_order(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 let sleeping=true;
 for seller_initial in [6_000_000_u64,12_000_000]{
 for (stream,demand) in streams.iter().enumerate(){
 for policy in [0_i64,2]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let mut reserve_activations=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;
  'life:
  for epoch in 0..customers{
   let training=false;let index=demand[epoch as usize];let p=&tasks[index];
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch+2; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     assert_eq!(sales,prev_sales,"censored before payment in these frozen cases");
     attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];
     buyer_cost+=buyer_steps-prev_buyer-(wakes-prev_wakes);
     println!("R24C CENSORED stream={stream} initial={seller_initial} policy={policy} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-4);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-4);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==345{assert_eq!(policy,2);assert!(!training);assert!(transfers>0);assert_eq!(*v,1_000_000);reserve_activations+=1;assert_eq!(reserve_activations,1);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("R24C TRAIN_REFUSED stream={stream} initial={seller_initial} policy={policy} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R24C SALE stream={stream} initial={seller_initial} policy={policy} epoch={epoch} target={index} sold={sold} hits={hits} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sunk,0);assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  let unserved=customers-attempted;
  let unarrived_reference=demand.iter().skip(attempted as usize).map(|&i|cold[i]).sum::<u64>();
  let full_reference=demand.iter().map(|&i|cold[i]).sum::<u64>();
  assert_eq!(reference+unarrived_reference,full_reference);
  assert_eq!(buyer_cost,buyer_steps+transfers-wakes);
  // The stranded deposit is an inventory lock, not burned compute.
  // Do not treat the counterfactual fallback as actual completed work.
  let full_fallback=fallback+unarrived_reference;
  println!("R24C FULL stream={stream} initial={seller_initial} policy={policy} unserved={unserved} full_reference={full_reference} full_fallback={full_fallback} full_adjusted_world_saving={} pool={} ",full_reference as i64-total as i64-full_fallback as i64,w.available_compute_pool());
  println!("R24C LIFE stream={stream} initial={seller_initial} policy={policy} attempted={attempted} stranded={stranded} reserve_yields={reserve_yields} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
 }
}

// C39-R24d: bounded cold-start search with private credit-based escalation.
// R24c native 47513558332 source fb11cf4: 22 tests pass; no pretraining,
// 6M easy-first sold 16/16, seller +459651, 4 cold acquisitions;
// hard-first exhausted at first request, stranded buyer, no sales.
// At 12M hard-first no-reserve 16/16; receipt reserve only 8/16.
// R24d holds 6M and same two known demand orders. Three arms same
// native metering: no cap, fixed 2M per-epoch candidate search cap,
// and balance-dependent escalation (2M cap below 11M, 500k reserve
// above). Capped arms clamp the floor to at least 50k. These are
// researcher-authored diagnostic heuristics, not learned difficulty.
// Values selected with known historical costs; not a blind generalization.
// A cap is not a hard resource floor: replay/evaluation/ack cost remains.
// PC0 enters PC496; every epoch executes native paid metering.
// Censored buyers and unarrived demand accounted as R24c.
// No task oracle, prepaid reward, host intervention or new world rule.
// B3/B4 NOT_MET, generic CI red.
#[test]
fn c39_r24d_bounded_cold_start_search(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let reward=1_000_000_i64;
 let sleeping=true;
 for seller_initial in [6_000_000_u64]{
 for (stream,demand) in streams.iter().enumerate(){
 for policy in [0_i64,3,4]{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  // Meter each request from actual private credits at entry. Policy 0
  // has no floor; 3 permits a 2M expenditure; 4 permits the same 2M
  // below 11M credits, otherwise permits spending down to 500k.
  // Both capped arms retain at least a 50k candidate-boundary floor.
  // No target identifier, future demand, or free cost estimate.
  code[496]=Op::SenseOwnCredits{dst:0,next:2215};
  code.extend([
   Op::Const{dst:3,value:347,next:2216},
   Op::Read{dst:1,address:3,next:2217},
   Op::Branch{test:1,nonzero:2218,zero:2229},
   Op::Const{dst:2,value:4,next:2219},
   Op::Sub{dst:2,lhs:1,rhs:2,next:2220},
   Op::Branch{test:2,nonzero:2224,zero:2221},
   Op::Const{dst:1,value:11_000_000,next:2222},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2223},
   Op::Branch{test:2,nonzero:2224,zero:2230},
   Op::Const{dst:1,value:2_000_000,next:2225},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2231},
   Op::Const{dst:3,value:345,next:2227},
   Op::Write{address:3,value:0,next:2228},
   Op::Const{dst:0,value:0,next:497},
   Op::Const{dst:0,value:0,next:2226},
   Op::Const{dst:0,value:500_000,next:2226},
   Op::Const{dst:1,value:50_000,next:2232},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2233},
   Op::Branch{test:2,nonzero:2234,zero:2226},
   Op::Const{dst:0,value:50_000,next:2226},
  ]);
  assert_eq!(code.len(),2235);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let reserve_activations=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;
  'life:
  for epoch in 0..customers{
   let training=false;let index=demand[epoch as usize];let p=&tasks[index];
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch+2; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let mut epoch_floor=None;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     assert_eq!(sales,prev_sales,"censored before payment in these frozen cases");
     attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];
     buyer_cost+=buyer_steps-prev_buyer-(wakes-prev_wakes);
     println!("R24D CENSORED stream={stream} initial={seller_initial} policy={policy} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-4);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-4);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==345{epoch_floor=Some(*v);assert_eq!(*v==0,policy==0);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("R24D TRAIN_REFUSED stream={stream} initial={seller_initial} policy={policy} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R24D SALE stream={stream} initial={seller_initial} policy={policy} epoch={epoch} target={index} sold={sold} hits={hits} floor={epoch_floor:?} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sunk,0);assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  let unserved=customers-attempted;
  let unarrived_reference=demand.iter().skip(attempted as usize).map(|&i|cold[i]).sum::<u64>();
  let full_reference=demand.iter().map(|&i|cold[i]).sum::<u64>();
  assert_eq!(reference+unarrived_reference,full_reference);
  assert_eq!(buyer_cost,buyer_steps+transfers-wakes);
  // The stranded deposit is an inventory lock, not burned compute.
  // Do not treat the counterfactual fallback as actual completed work.
  let full_fallback=fallback+unarrived_reference;
  println!("R24D FULL stream={stream} initial={seller_initial} policy={policy} unserved={unserved} full_reference={full_reference} full_fallback={full_fallback} full_adjusted_world_saving={} pool={} ",full_reference as i64-total as i64-full_fallback as i64,w.available_compute_pool());
  println!("R24D LIFE stream={stream} initial={seller_initial} policy={policy} attempted={attempted} stranded={stranded} reserve_yields={reserve_yields} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
 }
}

// C39-R24e: failure evidence memory and paid retry gating.
// R24d native 47514399423 source bcbf6e1: 23 tests pass. Hard-first
// 6M no cap exhausted; fixed and balance escalation sold 12/16 and
// seller net -1344843/-1344891, four repeat failed 2M investments.
// Easy-first escalation sold 16/16 +459387; fixed cap 12/16.
// R24e compares fixed cap with same-code failure-memory effect.
// Store actual consumed credits since entry and all 24 training labels
// only after a candidate-boundary yield, in a one-record bounded slot.
// On cold miss, compare exact labels; policy5 requires enough current
// credit to try twice the previous measured spend plus 50k; otherwise
// decline immediately. Policy3 executes the same lookup/store but ignores
// match. No free task identity, no semantic equivalence guarantee, no
// retained search frontier, no learned threshold. Doubling is a
// researcher-authored heuristic; same known demand orders, not blind.
// Both arms enlarge total capacity to 3584 for code+24 data cells.
// Existing wake protocol and fallback accounting unchanged. B3/B4 NOT_MET.
fn r24e_failure_memory_lives(tag:&str,streams:&[Vec<usize>],policies:&[i64]){
 r24_paid_demand_lives(tag,streams,policies,1_000_000);
}
fn r24_paid_demand_lives(tag:&str,streams:&[Vec<usize>],policies:&[i64],hard_reward:i64){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let sleeping=true;
 for seller_initial in [6_000_000_u64]{
 for (stream,demand) in streams.iter().enumerate(){
 for &policy in policies{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  // Meter each request from actual private credits at entry. Policy 0
  // has no floor; 3 permits a 2M expenditure; 4 permits the same 2M
  // below 11M credits, otherwise permits spending down to 500k.
  // Both capped arms retain at least a 50k candidate-boundary floor.
  // No target identifier, future demand, or free cost estimate.
  code[496]=Op::SenseOwnCredits{dst:0,next:2215};
  code.extend([
   Op::Const{dst:3,value:347,next:2216},
   Op::Read{dst:1,address:3,next:2217},
   Op::Branch{test:1,nonzero:2218,zero:2229},
   Op::Const{dst:2,value:4,next:2219},
   Op::Sub{dst:2,lhs:1,rhs:2,next:2220},
   Op::Branch{test:2,nonzero:2224,zero:2221},
   Op::Const{dst:1,value:11_000_000,next:2222},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2223},
   Op::Branch{test:2,nonzero:2224,zero:2230},
   Op::Const{dst:1,value:2_000_000,next:2225},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2231},
   Op::Const{dst:3,value:345,next:2227},
   Op::Write{address:3,value:0,next:2228},
   Op::Const{dst:0,value:0,next:497},
   Op::Const{dst:0,value:0,next:2226},
   Op::Const{dst:0,value:500_000,next:2226},
   Op::Const{dst:1,value:50_000,next:2232},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2233},
   Op::Branch{test:2,nonzero:2234,zero:2226},
   Op::Const{dst:0,value:50_000,next:2226},
  ]);
  assert_eq!(code.len(),2235);
  // Same metered signature comparison and failure storage in both arms.
  // Policy 3 ignores matched failure evidence, policy 5 uses it.
  code[496]=Op::SenseOwnCredits{dst:0,next:2235};
  code[1736]=Op::Const{dst:0,value:0,next:2237};
  code[2193]=Op::Branch{test:2,nonzero:2403,zero:549};
  code.extend([
   Op::Const{dst:3,value:348,next:2236},
   Op::Write{address:3,value:0,next:2215},
   Op::Const{dst:3,value:349,next:2238},
   Op::Read{dst:0,address:3,next:2239},
   Op::Branch{test:0,nonzero:2240,zero:2402},
   Op::Const{dst:3,value:2003,next:2241},
   Op::Read{dst:0,address:3,next:2242},
   Op::Const{dst:3,value:2500,next:2243},
   Op::Read{dst:1,address:3,next:2244},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2245},
   Op::Branch{test:2,nonzero:2402,zero:2246},
   Op::Const{dst:3,value:2007,next:2247},
   Op::Read{dst:0,address:3,next:2248},
   Op::Const{dst:3,value:2501,next:2249},
   Op::Read{dst:1,address:3,next:2250},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2251},
   Op::Branch{test:2,nonzero:2402,zero:2252},
   Op::Const{dst:3,value:2011,next:2253},
   Op::Read{dst:0,address:3,next:2254},
   Op::Const{dst:3,value:2502,next:2255},
   Op::Read{dst:1,address:3,next:2256},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2257},
   Op::Branch{test:2,nonzero:2402,zero:2258},
   Op::Const{dst:3,value:2015,next:2259},
   Op::Read{dst:0,address:3,next:2260},
   Op::Const{dst:3,value:2503,next:2261},
   Op::Read{dst:1,address:3,next:2262},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2263},
   Op::Branch{test:2,nonzero:2402,zero:2264},
   Op::Const{dst:3,value:2019,next:2265},
   Op::Read{dst:0,address:3,next:2266},
   Op::Const{dst:3,value:2504,next:2267},
   Op::Read{dst:1,address:3,next:2268},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2269},
   Op::Branch{test:2,nonzero:2402,zero:2270},
   Op::Const{dst:3,value:2023,next:2271},
   Op::Read{dst:0,address:3,next:2272},
   Op::Const{dst:3,value:2505,next:2273},
   Op::Read{dst:1,address:3,next:2274},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2275},
   Op::Branch{test:2,nonzero:2402,zero:2276},
   Op::Const{dst:3,value:2027,next:2277},
   Op::Read{dst:0,address:3,next:2278},
   Op::Const{dst:3,value:2506,next:2279},
   Op::Read{dst:1,address:3,next:2280},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2281},
   Op::Branch{test:2,nonzero:2402,zero:2282},
   Op::Const{dst:3,value:2031,next:2283},
   Op::Read{dst:0,address:3,next:2284},
   Op::Const{dst:3,value:2507,next:2285},
   Op::Read{dst:1,address:3,next:2286},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2287},
   Op::Branch{test:2,nonzero:2402,zero:2288},
   Op::Const{dst:3,value:2035,next:2289},
   Op::Read{dst:0,address:3,next:2290},
   Op::Const{dst:3,value:2508,next:2291},
   Op::Read{dst:1,address:3,next:2292},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2293},
   Op::Branch{test:2,nonzero:2402,zero:2294},
   Op::Const{dst:3,value:2039,next:2295},
   Op::Read{dst:0,address:3,next:2296},
   Op::Const{dst:3,value:2509,next:2297},
   Op::Read{dst:1,address:3,next:2298},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2299},
   Op::Branch{test:2,nonzero:2402,zero:2300},
   Op::Const{dst:3,value:2043,next:2301},
   Op::Read{dst:0,address:3,next:2302},
   Op::Const{dst:3,value:2510,next:2303},
   Op::Read{dst:1,address:3,next:2304},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2305},
   Op::Branch{test:2,nonzero:2402,zero:2306},
   Op::Const{dst:3,value:2047,next:2307},
   Op::Read{dst:0,address:3,next:2308},
   Op::Const{dst:3,value:2511,next:2309},
   Op::Read{dst:1,address:3,next:2310},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2311},
   Op::Branch{test:2,nonzero:2402,zero:2312},
   Op::Const{dst:3,value:2051,next:2313},
   Op::Read{dst:0,address:3,next:2314},
   Op::Const{dst:3,value:2512,next:2315},
   Op::Read{dst:1,address:3,next:2316},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2317},
   Op::Branch{test:2,nonzero:2402,zero:2318},
   Op::Const{dst:3,value:2055,next:2319},
   Op::Read{dst:0,address:3,next:2320},
   Op::Const{dst:3,value:2513,next:2321},
   Op::Read{dst:1,address:3,next:2322},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2323},
   Op::Branch{test:2,nonzero:2402,zero:2324},
   Op::Const{dst:3,value:2059,next:2325},
   Op::Read{dst:0,address:3,next:2326},
   Op::Const{dst:3,value:2514,next:2327},
   Op::Read{dst:1,address:3,next:2328},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2329},
   Op::Branch{test:2,nonzero:2402,zero:2330},
   Op::Const{dst:3,value:2063,next:2331},
   Op::Read{dst:0,address:3,next:2332},
   Op::Const{dst:3,value:2515,next:2333},
   Op::Read{dst:1,address:3,next:2334},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2335},
   Op::Branch{test:2,nonzero:2402,zero:2336},
   Op::Const{dst:3,value:2067,next:2337},
   Op::Read{dst:0,address:3,next:2338},
   Op::Const{dst:3,value:2516,next:2339},
   Op::Read{dst:1,address:3,next:2340},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2341},
   Op::Branch{test:2,nonzero:2402,zero:2342},
   Op::Const{dst:3,value:2071,next:2343},
   Op::Read{dst:0,address:3,next:2344},
   Op::Const{dst:3,value:2517,next:2345},
   Op::Read{dst:1,address:3,next:2346},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2347},
   Op::Branch{test:2,nonzero:2402,zero:2348},
   Op::Const{dst:3,value:2075,next:2349},
   Op::Read{dst:0,address:3,next:2350},
   Op::Const{dst:3,value:2518,next:2351},
   Op::Read{dst:1,address:3,next:2352},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2353},
   Op::Branch{test:2,nonzero:2402,zero:2354},
   Op::Const{dst:3,value:2079,next:2355},
   Op::Read{dst:0,address:3,next:2356},
   Op::Const{dst:3,value:2519,next:2357},
   Op::Read{dst:1,address:3,next:2358},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2359},
   Op::Branch{test:2,nonzero:2402,zero:2360},
   Op::Const{dst:3,value:2083,next:2361},
   Op::Read{dst:0,address:3,next:2362},
   Op::Const{dst:3,value:2520,next:2363},
   Op::Read{dst:1,address:3,next:2364},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2365},
   Op::Branch{test:2,nonzero:2402,zero:2366},
   Op::Const{dst:3,value:2087,next:2367},
   Op::Read{dst:0,address:3,next:2368},
   Op::Const{dst:3,value:2521,next:2369},
   Op::Read{dst:1,address:3,next:2370},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2371},
   Op::Branch{test:2,nonzero:2402,zero:2372},
   Op::Const{dst:3,value:2091,next:2373},
   Op::Read{dst:0,address:3,next:2374},
   Op::Const{dst:3,value:2522,next:2375},
   Op::Read{dst:1,address:3,next:2376},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2377},
   Op::Branch{test:2,nonzero:2402,zero:2378},
   Op::Const{dst:3,value:2095,next:2379},
   Op::Read{dst:0,address:3,next:2380},
   Op::Const{dst:3,value:2523,next:2381},
   Op::Read{dst:1,address:3,next:2382},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2383},
   Op::Branch{test:2,nonzero:2402,zero:2384},
   Op::Const{dst:3,value:347,next:2385},
   Op::Read{dst:0,address:3,next:2386},
   Op::Const{dst:1,value:5,next:2387},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2388},
   Op::Branch{test:2,nonzero:2402,zero:2389},
   Op::SenseOwnCredits{dst:0,next:2390},
   Op::Const{dst:3,value:349,next:2391},
   Op::Read{dst:1,address:3,next:2392},
   Op::Add{dst:2,lhs:1,rhs:1,next:2393},
   Op::Const{dst:3,value:50000,next:2394},
   Op::Add{dst:2,lhs:2,rhs:3,next:2395},
   Op::LessThan{dst:3,lhs:0,rhs:2,next:2396},
   Op::Branch{test:3,nonzero:1906,zero:2397},
   Op::Sub{dst:0,lhs:0,rhs:2,next:2398},
   Op::Const{dst:1,value:50000,next:2399},
   Op::Add{dst:0,lhs:0,rhs:1,next:2400},
   Op::Const{dst:3,value:345,next:2401},
   Op::Write{address:3,value:0,next:2402},
   Op::Const{dst:0,value:0,next:1737},
   Op::SenseOwnCredits{dst:0,next:2404},
   Op::Const{dst:3,value:348,next:2405},
   Op::Read{dst:1,address:3,next:2406},
   Op::Sub{dst:0,lhs:1,rhs:0,next:2407},
   Op::Const{dst:3,value:349,next:2408},
   Op::Write{address:3,value:0,next:2409},
   Op::Const{dst:3,value:2003,next:2410},
   Op::Read{dst:0,address:3,next:2411},
   Op::Const{dst:3,value:2500,next:2412},
   Op::Write{address:3,value:0,next:2413},
   Op::Const{dst:3,value:2007,next:2414},
   Op::Read{dst:0,address:3,next:2415},
   Op::Const{dst:3,value:2501,next:2416},
   Op::Write{address:3,value:0,next:2417},
   Op::Const{dst:3,value:2011,next:2418},
   Op::Read{dst:0,address:3,next:2419},
   Op::Const{dst:3,value:2502,next:2420},
   Op::Write{address:3,value:0,next:2421},
   Op::Const{dst:3,value:2015,next:2422},
   Op::Read{dst:0,address:3,next:2423},
   Op::Const{dst:3,value:2503,next:2424},
   Op::Write{address:3,value:0,next:2425},
   Op::Const{dst:3,value:2019,next:2426},
   Op::Read{dst:0,address:3,next:2427},
   Op::Const{dst:3,value:2504,next:2428},
   Op::Write{address:3,value:0,next:2429},
   Op::Const{dst:3,value:2023,next:2430},
   Op::Read{dst:0,address:3,next:2431},
   Op::Const{dst:3,value:2505,next:2432},
   Op::Write{address:3,value:0,next:2433},
   Op::Const{dst:3,value:2027,next:2434},
   Op::Read{dst:0,address:3,next:2435},
   Op::Const{dst:3,value:2506,next:2436},
   Op::Write{address:3,value:0,next:2437},
   Op::Const{dst:3,value:2031,next:2438},
   Op::Read{dst:0,address:3,next:2439},
   Op::Const{dst:3,value:2507,next:2440},
   Op::Write{address:3,value:0,next:2441},
   Op::Const{dst:3,value:2035,next:2442},
   Op::Read{dst:0,address:3,next:2443},
   Op::Const{dst:3,value:2508,next:2444},
   Op::Write{address:3,value:0,next:2445},
   Op::Const{dst:3,value:2039,next:2446},
   Op::Read{dst:0,address:3,next:2447},
   Op::Const{dst:3,value:2509,next:2448},
   Op::Write{address:3,value:0,next:2449},
   Op::Const{dst:3,value:2043,next:2450},
   Op::Read{dst:0,address:3,next:2451},
   Op::Const{dst:3,value:2510,next:2452},
   Op::Write{address:3,value:0,next:2453},
   Op::Const{dst:3,value:2047,next:2454},
   Op::Read{dst:0,address:3,next:2455},
   Op::Const{dst:3,value:2511,next:2456},
   Op::Write{address:3,value:0,next:2457},
   Op::Const{dst:3,value:2051,next:2458},
   Op::Read{dst:0,address:3,next:2459},
   Op::Const{dst:3,value:2512,next:2460},
   Op::Write{address:3,value:0,next:2461},
   Op::Const{dst:3,value:2055,next:2462},
   Op::Read{dst:0,address:3,next:2463},
   Op::Const{dst:3,value:2513,next:2464},
   Op::Write{address:3,value:0,next:2465},
   Op::Const{dst:3,value:2059,next:2466},
   Op::Read{dst:0,address:3,next:2467},
   Op::Const{dst:3,value:2514,next:2468},
   Op::Write{address:3,value:0,next:2469},
   Op::Const{dst:3,value:2063,next:2470},
   Op::Read{dst:0,address:3,next:2471},
   Op::Const{dst:3,value:2515,next:2472},
   Op::Write{address:3,value:0,next:2473},
   Op::Const{dst:3,value:2067,next:2474},
   Op::Read{dst:0,address:3,next:2475},
   Op::Const{dst:3,value:2516,next:2476},
   Op::Write{address:3,value:0,next:2477},
   Op::Const{dst:3,value:2071,next:2478},
   Op::Read{dst:0,address:3,next:2479},
   Op::Const{dst:3,value:2517,next:2480},
   Op::Write{address:3,value:0,next:2481},
   Op::Const{dst:3,value:2075,next:2482},
   Op::Read{dst:0,address:3,next:2483},
   Op::Const{dst:3,value:2518,next:2484},
   Op::Write{address:3,value:0,next:2485},
   Op::Const{dst:3,value:2079,next:2486},
   Op::Read{dst:0,address:3,next:2487},
   Op::Const{dst:3,value:2519,next:2488},
   Op::Write{address:3,value:0,next:2489},
   Op::Const{dst:3,value:2083,next:2490},
   Op::Read{dst:0,address:3,next:2491},
   Op::Const{dst:3,value:2520,next:2492},
   Op::Write{address:3,value:0,next:2493},
   Op::Const{dst:3,value:2087,next:2494},
   Op::Read{dst:0,address:3,next:2495},
   Op::Const{dst:3,value:2521,next:2496},
   Op::Write{address:3,value:0,next:2497},
   Op::Const{dst:3,value:2091,next:2498},
   Op::Read{dst:0,address:3,next:2499},
   Op::Const{dst:3,value:2522,next:2500},
   Op::Write{address:3,value:0,next:2501},
   Op::Const{dst:3,value:2095,next:2502},
   Op::Read{dst:0,address:3,next:2503},
   Op::Const{dst:3,value:2523,next:2504},
   Op::Write{address:3,value:0,next:1906},
  ]);
  assert_eq!(code.len(),2505);
  if policies.contains(&6){
   // R24g only: policy6 retains failure signature and cost but
   // refuses matched failures indefinitely. Both R24g arms use
   // identical extra decision nodes, no host verdict.
   code[2388]=Op::Branch{test:2,nonzero:2505,zero:2389};
   code.extend([
    Op::Const{dst:1,value:6,next:2506},
    Op::Sub{dst:2,lhs:0,rhs:1,next:2507},
    Op::Branch{test:2,nonzero:2402,zero:1906},
   ]);
   assert_eq!(code.len(),2508);
  }
  if policies.contains(&7)||policies.contains(&8){
   // Count matches to the current failed signature, not all arrivals.
   // Both controls incur the same bookkeeping; only policy7 uses it.
   assert_eq!(code.len(),2508);
   code[2236]=Op::Write{address:3,value:0,next:2508};
   code[2384]=Op::Const{dst:3,value:350,next:2511};
   code[2408]=Op::Write{address:3,value:0,next:2520};
   code[2507]=Op::Branch{test:2,nonzero:2526,zero:1906};
   code.extend([
    Op::Const{dst:1,value:0,next:2509},
    Op::Const{dst:3,value:351,next:2510},
    Op::Write{address:3,value:1,next:2215},
    Op::Read{dst:0,address:3,next:2512},
    Op::Const{dst:1,value:1,next:2513},
    Op::Add{dst:0,lhs:0,rhs:1,next:2514},
    Op::Write{address:3,value:0,next:2515},
    Op::Const{dst:3,value:351,next:2516},
    Op::Write{address:3,value:1,next:2517},
    Op::Const{dst:3,value:347,next:2385},
    Op::Const{dst:0,value:0,next:2402}, // padding
    Op::Const{dst:0,value:0,next:2402}, // padding
    Op::Const{dst:3,value:351,next:2521},
    Op::Read{dst:0,address:3,next:2522},
    Op::Branch{test:0,nonzero:2409,zero:2523},
    Op::Const{dst:0,value:1,next:2524},
    Op::Const{dst:3,value:350,next:2525},
    Op::Write{address:3,value:0,next:2409},
    Op::Const{dst:3,value:350,next:2527},
    Op::Read{dst:0,address:3,next:2528},
    Op::Const{dst:1,value:9,next:2529},
    Op::LessThan{dst:2,lhs:0,rhs:1,next:2530},
    Op::Branch{test:2,nonzero:1906,zero:2389},
   ]);
   assert_eq!(code.len(),2531);
  }
  let quoted=policies.contains(&8);
  if quoted{
   // Same bookkeeping and initial graph for every quoted arm.
   // Sum announced offers matching the current failure record.
   // Past offers are not receivables or predictions of future demand.
   assert_eq!(code.len(),2531);
   code[2517]=Op::Const{dst:3,value:354,next:2531};
   code[2525]=Op::Write{address:3,value:0,next:2537};
   code[2526]=Op::Const{dst:3,value:347,next:2541};
   code.extend([
    Op::Read{dst:0,address:3,next:2532},
    Op::Const{dst:3,value:355,next:2533},
    Op::Read{dst:1,address:3,next:2534},
    Op::Add{dst:0,lhs:0,rhs:1,next:2535},
    Op::Write{address:3,value:0,next:2536},
    Op::Const{dst:3,value:347,next:2385},
    Op::Const{dst:3,value:354,next:2538},
    Op::Read{dst:0,address:3,next:2539},
    Op::Const{dst:3,value:355,next:2540},
    Op::Write{address:3,value:0,next:2409},
    Op::Read{dst:0,address:3,next:2542},
    Op::Const{dst:1,value:8,next:2543},
    Op::Sub{dst:2,lhs:0,rhs:1,next:2544},
    Op::Branch{test:2,nonzero:2554,zero:2545},
    Op::Const{dst:3,value:349,next:2546},
    Op::Read{dst:0,address:3,next:2547},
    Op::Add{dst:0,lhs:0,rhs:0,next:2548},
    Op::Add{dst:0,lhs:0,rhs:0,next:2549},
    Op::Const{dst:3,value:355,next:2550},
    Op::Read{dst:1,address:3,next:2551},
    Op::LessThan{dst:2,lhs:1,rhs:0,next:2552},
    Op::Branch{test:2,nonzero:1906,zero:2389},
    Op::Const{dst:0,value:0,next:2402}, // padding
    Op::Const{dst:3,value:350,next:2527},
   ]);
   assert_eq!(code.len(),2555);
  }
  let mut w=World::with_strict_capacity(768,2560,3584).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=demand.len() as u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy),(348,0),(349,0)]{set(&mut w,k,v);}
  if policies.contains(&7){set(&mut w,350,0);set(&mut w,351,0);}
  if quoted{set(&mut w,354,0);set(&mut w,355,0);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let reserve_activations=0_u64;let mut hard_failures=0_u64;let mut hard_sales=0_u64;let mut hard_recovered=false;let mut reserve_yields=0_u64;let mut memory_skips=0_u64;let mut retries=0_u64;let mut records=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;
  'life:
  for epoch in 0..customers{
   let training=false;let index=demand[epoch as usize];let p=&tasks[index];
   let reward=if index==1{hard_reward}else{1_000_000_i64};
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch+2; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
     if quoted{
      customer.code.nodes.extend([
       Op::Const{dst:3,value:354,next:186},
       Op::Const{dst:0,value:reward,next:187},
       Op::Write{address:3,value:0,next:180},
      ]);
      customer.pc=185;
     }
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let mut epoch_floor=None;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     assert_eq!(sales,prev_sales,"censored before payment in these frozen cases");
     attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];
     buyer_cost+=buyer_steps-prev_buyer-(wakes-prev_wakes);
     println!("{tag} CENSORED hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}if ev.pc==2193&&w.process(1).unwrap().pc==2403{crossed=true;}
     if (ev.pc==2396||ev.pc==2507||ev.pc==2530||ev.pc==2552)&&w.process(1).unwrap().pc==1906{assert!(policy==5||policy==6||policy==7||policy==8);memory_skips+=1;}
     if ev.pc==2401{assert!(policy==5||policy==7||policy==8);retries+=1;}
     if ev.pc==2408{assert!(crossed);records+=1;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-if quoted{7}else{4});deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-if quoted{7}else{4});draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if quoted&&ev.process==id&&*k==354{assert_eq!(*v,reward);}
     if ev.process==1&&*k==345{epoch_floor=Some(*v);assert_eq!(*v==0,policy==0);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("{tag} TRAIN_REFUSED stream={stream} initial={seller_initial} policy={policy} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);
    if index==1{if sold{hard_sales+=1;if hard_failures>0{hard_recovered=true;}}else{hard_failures+=1;}}assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("{tag} SALE hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} epoch={epoch} target={index} sold={sold} hits={hits} floor={epoch_floor:?} failed_signature_requests={} announced_offer_sum={} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",w.cell(350).unwrap_or(0),w.cell(355).unwrap_or(0),cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sunk,0);assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  let unserved=customers-attempted;
  let unarrived_reference=demand.iter().skip(attempted as usize).map(|&i|cold[i]).sum::<u64>();
  let full_reference=demand.iter().map(|&i|cold[i]).sum::<u64>();
  assert_eq!(reference+unarrived_reference,full_reference);
  assert_eq!(buyer_cost,buyer_steps+transfers-wakes);
  // The stranded deposit is an inventory lock, not burned compute.
  // Do not treat the counterfactual fallback as actual completed work.
  let full_fallback=fallback+unarrived_reference;
  println!("{tag} FULL hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} unserved={unserved} full_reference={full_reference} full_fallback={full_fallback} full_adjusted_world_saving={} pool={} ",full_reference as i64-total as i64-full_fallback as i64,w.available_compute_pool());
  println!("{tag} LIFE hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} attempted={attempted} stranded={stranded} hard_failures={hard_failures} hard_sales={hard_sales} hard_recovered={hard_recovered} reserve_yields={reserve_yields} memory_skips={memory_skips} retries={retries} records={records} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
 }
}


#[test]
fn c39_r24e_failure_memory_retry_gate(){
 r24e_failure_memory_lives("R24E",&[
  vec![0,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],
  vec![1,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3],
 ],&[3,5]);
}

// C39-R24f: same frozen R24e CIL on longer matched-multiset demand.
// R24e native 47514784902 source a7758b9: 24 tests pass. Policy3
// 12/16, net -1345833/-1345794; policy5 12/16, +572954/+572993.
// Both skipped two failures with memory and paid one larger retry;
// no hard acquisition. Identical buyers and counterfactual fallback.
// R24f evaluates whether the same policy eventually learns the
// previously failed hard recipe when earned compute arrives between
// retries. No change to CIL or initial budget; 40 requests per life.
// Same multiset: 28 easy, 8 hard, 2 each remaining known recipes.
// Three orders: easy accumulation then hard; interleaved financing;
// adverse all-hard-first (no subsequent hard opportunity).
// Same-code policy3 vs 5; exact inventory and work, all failures
// retained. In addition to sales, log whether hard acquisition ever
// succeeds AFTER a prior hard failure; no assertion of improvement.
// Deliberately constructed diagnostic horizon from known task costs;
// not a random or held-out workload, no autonomous demand generation.
// Independent customer fallback remains counterfactual. B3/B4 NOT_MET.
#[test]
fn c39_r24f_failure_memory_long_horizon(){
 let tail=[2_usize,3,2,3];
 let mut grouped=vec![0;28];grouped.extend([1;8]);grouped.extend(tail);
 let mut spaced=vec![1];
 spaced.extend([0;8]);spaced.push(1);
 spaced.extend([0;9]);spaced.push(1);
 spaced.extend([0;11]);spaced.extend([1;5]);spaced.extend(tail);
 let mut adverse=vec![1;8];adverse.extend([0;28]);adverse.extend(tail);
 let streams=[grouped,spaced,adverse];
 for demand in &streams{
  assert_eq!(demand.len(),40);
  for (target,count) in [28,8,2,2].into_iter().enumerate(){
   assert_eq!(demand.iter().filter(|&&x|x==target).count(),count);
  }
 }
 r24e_failure_memory_lives("R24F",&streams,&[3,5]);
}


// C39-R24g: opportunity cost of developing difficult capabilities.
// R24f native 47515518018 source 2189ed5: 25 tests passed.
// On grouped/spaced streams, failure-memory escalation acquired hard
// after 3 failures, sold 37/40 vs fixed cap 32/40. System adjusted
// savings 78832013/78832052 vs 36642817/36642856, but producer
// net +6934463/+6934502 vs +10534247/+10534286. On adverse
// stream memory sold 32/40 with +24534517 vs 0/40 and -5970770.
// R24g replaces the inefficient repeated-attempt baseline with a
// one-record indefinite refusal policy after first failed investment.
// Both policies use identical initial source and capacity (2508 nodes).
// Identical 40-request prefix (28 easy,8 hard,2 each other tasks);
// append 24 requests, either easy or hard. Prefix causal comparison
// reveals producer opportunity cost; tail tests whether expensive
// capability becomes profitable when demand persists. All prices
// fixed 1M, no future demand information. Policy6 is not optimal:
// negative record replacement can erase refusal; no frontier resumption.
// Full-adjusted system cost imputes independent completion of refusals.
// Constructed horizon based on known costs, not a held-out evaluation.
// No claim of autonomous ROI learning or B3/B4 attainment.
#[test]
fn c39_r24g_capability_investment_amortization(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let streams=[transient,persistent];
 assert_eq!(streams[0].len(),64);assert_eq!(streams[1].len(),64);
 assert_eq!(&streams[0][..40],&streams[1][..40]);
 r24e_failure_memory_lives("R24G",&streams,&[5,6]);
}


// C39-R24h: demand-conditioned learning investment.
// R24g native 47516049998 source 4f2d054: 26 tests pass. Transient
// retry/refusal seller nets +30792359/+48388923, persistent
// +30795863/+24487083. Same 40-request prefix; future tail unknown.
// R24h adds a paid counter keyed to the existing one-record exact
// 24-label failed signature. Start count at 1 on first failure,
// increment on matched cold requests (including rejected ones),
// preserve through failed retries, reset on replacement. Policy7
// delays retry until 9 observed requests and then uses identical
// balance/spend gate. Policy5 and6 are same-source controls.
// Threshold chosen after R24g (known 8-request prefix): diagnostic
// construction, NOT learned or blind. Add two matched-multiset
// 64-request sequences with hard demand interspersed early/late;
// preserve original transient/persistent controls. No future labels
// or demand totals given to actor, no new resource endowment.
// Counting realized demand is not forecasting remaining demand.
// Full-adjusted world saving imputes independent solve, not executed.
// B3/B4 NOT_MET, generic CI red.
#[test]
fn c39_r24h_demand_conditioned_investment(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let mut early=vec![0;12];early.extend([1;16]);early.extend([0;16]);early.extend([1;16]);early.extend([2,3,2,3]);
 let mut alternating=Vec::new();
 for _ in 0..28{alternating.extend([0,1]);}
 alternating.extend([1;4]);alternating.extend([2,3,2,3]);
 let streams=[transient,persistent,early,alternating];
 for demand in &streams{assert_eq!(demand.len(),64);}
 for demand in &streams[1..]{
  for (target,count) in [28,32,2,2].into_iter().enumerate(){
   assert_eq!(demand.iter().filter(|&&x|x==target).count(),count);
  }
 }
 r24e_failure_memory_lives("R24H",&streams,&[5,6,7]);
}


// C39-R24i: willingness-to-pay sensitivity, no new seller policy.
// R24h native 47516348050 source 4a0c3ad: 27 tests pass. At transient
// demand policy7 matched refusal (-35 credits); persistent seller
// nets p5 +30795638,p6 +24486668,p7 +23807110. Early and alternating
// policy7 same service outcomes as p5, slightly more expensive.
// Thus fixed count threshold not a general improvement.
// R24i preserves p5/p6 native code, same 64-request streams as R24g.
// Hard-task customer reward is 1M/3M/5M, others remain 1M. The
// external scripted buyer terms define each treatment; no difficulty
// flag or price schedule is passed to seller. Native buyer still pays
// only after verification. Both seller policies use same offers and
// budget; premium stays below observed independent hard solving cost.
// This establishes economic sensitivity, not endogenous price setting,
// autonomous bargaining or prediction. Each world retains accounting of
// all customer payments, resource expenditure and unmet demand.
// No claimed generalization (known workloads), B3/B4 NOT_MET.
#[test]
fn c39_r24i_capability_reward_sensitivity(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let streams=[transient,persistent];
 assert_eq!(&streams[0][..40],&streams[1][..40]);
 // R24g already covers 1M in both streams. Do not rerun duplicate
 // treatment here; use 3M/5M and historical 1M reference.
 for hard_reward in [3_000_000,5_000_000]{
  r24_paid_demand_lives("R24I",&streams,&[5,6],hard_reward);
 }
}


// C39-R24j: native offer-value exposure and price-aware retry admission.
// R24i native 47518980674 source d9587be: 28 tests pass. In transient
// demand, retry net +40.792M at 3M price and +50.792M at 5M vs refusal
// +48.389M; crossover ~4.519M at identical outcomes (5 hard sales).
// Persistent 3M/5M retry nets +88.796M/+146.796M vs +24.487M.
// No change in system computation at each price; transfers redistribute.
// R24j buyer pays 3 instructions to announce its reward before parking;
// verified transfer still conditional on correct solution. Seller reads
// current offer only; all arms pay identical announcement protocol.
// Policy8 accumulates announced offer values matching the failed
// training signature, resets on new failed signature, retains sum on
// repeat failure. Retry only if sum >= 4*last measured failed spend
// AND existing balance gate permits. Policy5/6/7 same-source controls.
// Announced offers are not binding commitments; past lost offers cannot
// be collected; threshold 4 is a diagnostic heuristic, not a learned
// demand forecast, not proof of ROI. Prices trusted in this cooperative
// environment; dishonest and volatile offers not tested. Initial
// budget, task stream, grammar, and storage capacity unchanged.
// Compare 1M/5M hard offers in same transient/persistent streams, all
// easy offers 1M. No host-written quote or future horizon supplied.
// B3/B4 NOT_MET; generic CI red.
#[test]
fn c39_r24j_native_announced_offer_gate(){
 let mut prefix=vec![0;28];prefix.extend([1;8]);prefix.extend([2,3,2,3]);
 let mut transient=prefix.clone();transient.extend([0;24]);
 let mut persistent=prefix;persistent.extend([1;24]);
 let streams=[transient,persistent];
 for hard_reward in [1_000_000,5_000_000]{
  r24_paid_demand_lives("R24J",&streams,&[5,6,7,8],hard_reward);
 }
}

// C39-R24k: actual customer-funded exploration, not a quote heuristic.
// R24j native job 145698538745: 29 tests passed. Offer-sum policy8
// failed to recover hard capability at persistent 1M offers, and
// transient 5M net +35.807M vs refusal +48.389M and retry +50.792M.
// Observed offers alone neither fund exploration nor guarantee demand.
// R24k returns to R24c cold start, no reserve, initial seller 6M.
// Same hard-first demand order, hard reward 6M, easy/other reward 1M.
// First hard buyer makes 0/2M/5M upfront actual native transfer;
// pays remaining reward only on verified result. Total successful price
// identical across arms; no new compute; all buyer endowments identical.
// Easy-first without advance is diagnostic reference only, not an
// additional matched treatment. Upfront paid even on failure and
// separately accounted as lost advance. All remaining buyer deposit
// can strand on seller exhaustion; inventory lock not burned compute.
// No refunds, trust guarantees, autonomous lending or seller selection;
// cooperative externally scripted financing, not general ROI learning.
// R24k is a resource exchange mechanism test, not B3/B4 attainment.
// Generic CI manifest remains red.
#[test]
fn c39_r24k_customer_financed_cold_start(){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,2,3,2,3]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let sleeping=true;
 for seller_initial in [6_000_000_u64]{
 for (stream,demand) in streams.iter().enumerate(){
 for advance in [0_i64,2_000_000,5_000_000]{
 if stream==0&&advance!=0{continue;}
 let policy=0_i64;
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  let mut w=World::with_strict_capacity(768,2560,3328).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=16_u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy)]{set(&mut w,k,v);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let mut reserve_activations=0_u64;let mut reserve_yields=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;let mut advances=0_u64;let mut lost_advances=0_u64;
  'life:
  for epoch in 0..customers{
   let training=false;let index=demand[epoch as usize];let p=&tasks[index];
   let reward=if index==1{6_000_000_i64}else{1_000_000};
   let upfront=if epoch==0&&index==1{advance}else{0};
   let final_fee=reward-upfront;
   let deposit=buyer_initial-upfront as u64-8;
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch+2; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(final_fee);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
          // Four identical paid nodes in every arm, including zero transfer.
     customer.code.nodes.extend([
      Op::Const{dst:2,value:1,next:186},
      Op::Const{dst:3,value:upfront,next:187},
      Op::TransferCompute{recipient:2,amount:3,next:188},
      Op::Const{dst:0,value:0,next:180},
     ]);
     customer.pc=185;
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_advances=advances;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     assert_eq!(sales,prev_sales,"censored before payment in these frozen cases");
     attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];
     let paid_advance=advances-prev_advances;
     lost_advances+=paid_advance;
     buyer_cost+=buyer_steps-prev_buyer+paid_advance-(wakes-prev_wakes);
     println!("R24K CENSORED stream={stream} initial={seller_initial} advance={advance} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}if ev.pc==2193&&w.process(1).unwrap().pc==1906{crossed=true;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,deposit);deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),deposit);draws+=1;}
     let gain=w.process(1).unwrap().credits-before;
     if ev.pc==187{assert_eq!(gain,upfront as u64);advances+=gain;transfers+=gain;}
     else if gain>0{assert_eq!(gain,final_fee as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if ev.process==1&&*k==345{assert_eq!(policy,2);assert!(!training);assert!(transfers>0);assert_eq!(*v,1_000_000);reserve_activations+=1;assert_eq!(reserve_activations,1);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("R24K TRAIN_REFUSED stream={stream} initial={seller_initial} advance={advance} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);assert_eq!(sales-prev_sales,u64::from(sold));
    assert_eq!(advances-prev_advances,upfront as u64);
    let fee=upfront as u64+if sold{final_fee as u64}else{0};
    if !sold{lost_advances+=upfront as u64;}
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("R24K SALE stream={stream} initial={seller_initial} advance={advance} epoch={epoch} target={index} sold={sold} hits={hits} upfront={upfront} final_fee={final_fee} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sunk,0);assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  let unserved=customers-attempted;
  let unarrived_reference=demand.iter().skip(attempted as usize).map(|&i|cold[i]).sum::<u64>();
  let full_reference=demand.iter().map(|&i|cold[i]).sum::<u64>();
  assert_eq!(reference+unarrived_reference,full_reference);
  assert_eq!(buyer_cost,buyer_steps+transfers-wakes);
  // The stranded deposit is an inventory lock, not burned compute.
  // Do not treat the counterfactual fallback as actual completed work.
  let full_fallback=fallback+unarrived_reference;
  println!("R24K FULL stream={stream} initial={seller_initial} advance={advance} unserved={unserved} full_reference={full_reference} full_fallback={full_fallback} full_adjusted_world_saving={} pool={} ",full_reference as i64-total as i64-full_fallback as i64,w.available_compute_pool());
  println!("R24K LIFE stream={stream} initial={seller_initial} advance={advance} attempted={attempted} stranded={stranded} reserve_yields={reserve_yields} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} advances={advances} lost_advances={lost_advances} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
 }
}

