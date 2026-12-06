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
        Op::Const { dst: 0, value: 24, next: 47 }, // 46
        Op::Read { dst: 3, address: 0, next: 48 }, // 47
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 49 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 2, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 200, next: 52 }, // 51
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 53 }, // 52
        Op::Read { dst: 2, address: 0, next: 54 }, // 53
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 55 }, // 54
        Op::Const { dst: 0, value: 12, next: 56 }, // 55
        Op::Write { address: 0, value: 1, next: 57 }, // 56
        Op::Const { dst: 3, value: 0, next: 186 }, // 57
        Op::Const { dst: 0, value: 51, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Const { dst: 0, value: 16, next: 61 }, // 60
        Op::Write { address: 0, value: 1, next: 62 }, // 61
        Op::Const { dst: 0, value: 10, next: 63 }, // 62
        Op::Const { dst: 1, value: 1, next: 64 }, // 63
        Op::Const { dst: 2, value: 2, next: 65 }, // 64
        Op::Const { dst: 3, value: price, next: 66 }, // 65
        Op::TransferCompute { recipient: 2, amount: 3, next: 67 }, // 66
        Op::Write { address: 0, value: 1, next: 68 }, // 67
        Op::Read { dst: 1, address: 0, next: 69 }, // 68
        Op::Branch { test: 1, nonzero: 68, zero: 70 }, // 69
        Op::Const { dst: 0, value: 11, next: 71 }, // 70
        Op::Read { dst: 1, address: 0, next: 72 }, // 71
        Op::Const { dst: 0, value: 12, next: 73 }, // 72
        Op::Write { address: 0, value: 1, next: 74 }, // 73
        Op::Const { dst: 0, value: 51, next: 75 }, // 74
        Op::Read { dst: 2, address: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 100, next: 77 }, // 76
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 78 }, // 77
        Op::Read { dst: 1, address: 0, next: 79 }, // 78
        Op::Const { dst: 0, value: 24, next: 80 }, // 79
        Op::Read { dst: 3, address: 0, next: 81 }, // 80
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 82 }, // 81
        Op::Const { dst: 0, value: 12, next: 83 }, // 82
        Op::Read { dst: 2, address: 0, next: 84 }, // 83
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 22, next: 86 }, // 85
        Op::Write { address: 0, value: 3, next: 87 }, // 86
        Op::Branch { test: 3, nonzero: 88, zero: 169 }, // 87
        Op::Const { dst: 1, value: 0, next: 89 }, // 88
        Op::Const { dst: 0, value: 21, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Const { dst: 1, value: 0, next: 92 }, // 91
        Op::Const { dst: 0, value: 26, next: 93 }, // 92
        Op::Write { address: 0, value: 1, next: 94 }, // 93
        Op::Const { dst: 1, value: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 27, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 0, value: 28, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 26, next: 100 }, // 99
        Op::Read { dst: 1, address: 0, next: 101 }, // 100
        Op::Const { dst: 0, value: 16, next: 102 }, // 101
        Op::Write { address: 0, value: 1, next: 103 }, // 102
        Op::Const { dst: 0, value: 10, next: 104 }, // 103
        Op::Const { dst: 1, value: 1, next: 105 }, // 104
        Op::Const { dst: 2, value: 2, next: 106 }, // 105
        Op::Const { dst: 3, value: price, next: 107 }, // 106
        Op::TransferCompute { recipient: 2, amount: 3, next: 108 }, // 107
        Op::Write { address: 0, value: 1, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Branch { test: 1, nonzero: 109, zero: 111 }, // 110
        Op::Const { dst: 0, value: 11, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Const { dst: 0, value: 26, next: 114 }, // 113
        Op::Read { dst: 2, address: 0, next: 115 }, // 114
        Op::Const { dst: 0, value: 100, next: 116 }, // 115
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 117 }, // 116
        Op::Read { dst: 2, address: 0, next: 118 }, // 117
        Op::Const { dst: 0, value: 24, next: 119 }, // 118
        Op::Read { dst: 3, address: 0, next: 120 }, // 119
        Op::Add { dst: 2, lhs: 2, rhs: 3, next: 121 }, // 120
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 122 }, // 121
        Op::Const { dst: 0, value: 22, next: 123 }, // 122
        Op::Read { dst: 2, address: 0, next: 124 }, // 123
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 125 }, // 124
        Op::Branch { test: 3, nonzero: 135, zero: 126 }, // 125
        Op::Const { dst: 0, value: 27, next: 127 }, // 126
        Op::Read { dst: 1, address: 0, next: 128 }, // 127
        Op::Const { dst: 3, value: 1, next: 129 }, // 128
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 130 }, // 129
        Op::Const { dst: 0, value: 27, next: 131 }, // 130
        Op::Write { address: 0, value: 1, next: 132 }, // 131
        Op::Const { dst: 3, value: 2, next: 133 }, // 132
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 134 }, // 133
        Op::Branch { test: 3, nonzero: 135, zero: 155 }, // 134
        Op::Const { dst: 0, value: 28, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 3, value: 1, next: 138 }, // 137
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 139 }, // 138
        Op::Const { dst: 0, value: 28, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 3, value: 3, next: 142 }, // 141
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 143 }, // 142
        Op::Branch { test: 3, nonzero: 144, zero: 169 }, // 143
        Op::Const { dst: 0, value: 26, next: 145 }, // 144
        Op::Read { dst: 1, address: 0, next: 146 }, // 145
        Op::Const { dst: 3, value: 1, next: 147 }, // 146
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 148 }, // 147
        Op::Const { dst: 3, value: 3, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 152, zero: 151 }, // 150
        Op::Const { dst: 1, value: 0, next: 152 }, // 151
        Op::Const { dst: 0, value: 26, next: 153 }, // 152
        Op::Write { address: 0, value: 1, next: 154 }, // 153
        Op::Const { dst: 3, value: 0, next: 99 }, // 154
        Op::Const { dst: 0, value: 24, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 22, next: 158 }, // 157
        Op::Read { dst: 2, address: 0, next: 159 }, // 158
        Op::Add { dst: 3, lhs: 1, rhs: 2, next: 160 }, // 159
        Op::Const { dst: 0, value: 24, next: 161 }, // 160
        Op::Write { address: 0, value: 3, next: 162 }, // 161
        Op::Const { dst: 0, value: 203, next: 163 }, // 162
        Op::Delete { address: 0, next: 164 }, // 163
        Op::Const { dst: 3, value: 210, next: 165 }, // 164
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 166 }, // 165
        Op::Branch { test: 3, nonzero: 167, zero: 169 }, // 166
        Op::Const { dst: 3, value: 1, next: 168 }, // 167
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 163 }, // 168
        Op::Const { dst: 0, value: 51, next: 170 }, // 169
        Op::Read { dst: 2, address: 0, next: 171 }, // 170
        Op::Const { dst: 0, value: 100, next: 172 }, // 171
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 173 }, // 172
        Op::Read { dst: 1, address: 0, next: 174 }, // 173
        Op::Const { dst: 0, value: 24, next: 175 }, // 174
        Op::Read { dst: 3, address: 0, next: 176 }, // 175
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 177 }, // 176
        Op::Const { dst: 0, value: 12, next: 178 }, // 177
        Op::Read { dst: 2, address: 0, next: 179 }, // 178
        Op::Sub { dst: 3, lhs: 2, rhs: 1, next: 180 }, // 179
        Op::Const { dst: 0, value: 51, next: 181 }, // 180
        Op::Read { dst: 2, address: 0, next: 182 }, // 181
        Op::Const { dst: 0, value: 200, next: 183 }, // 182
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 184 }, // 183
        Op::Write { address: 0, value: 3, next: 185 }, // 184
        Op::Const { dst: 3, value: 0, next: 186 }, // 185
        Op::Const { dst: 0, value: 51, next: 187 }, // 186
        Op::Read { dst: 1, address: 0, next: 188 }, // 187
        Op::Const { dst: 0, value: 16, next: 189 }, // 188
        Op::Write { address: 0, value: 1, next: 190 }, // 189
        Op::Const { dst: 0, value: 10, next: 191 }, // 190
        Op::Const { dst: 1, value: 2, next: 192 }, // 191
        Op::Write { address: 0, value: 1, next: 193 }, // 192
        Op::Read { dst: 1, address: 0, next: 194 }, // 193
        Op::Branch { test: 1, nonzero: 193, zero: 195 }, // 194
        Op::Const { dst: 0, value: 11, next: 196 }, // 195
        Op::Read { dst: 1, address: 0, next: 197 }, // 196
        Op::Branch { test: 1, nonzero: 198, zero: 58 }, // 197
        Op::Const { dst: 0, value: 12, next: 199 }, // 198
        Op::Read { dst: 1, address: 0, next: 200 }, // 199
        Op::Const { dst: 0, value: 13, next: 201 }, // 200
        Op::Write { address: 0, value: 1, next: 202 }, // 201
        Op::Const { dst: 1, value: 1, next: 203 }, // 202
        Op::Const { dst: 0, value: 14, next: 204 }, // 203
        Op::Write { address: 0, value: 1, next: 205 }, // 204
        Op::Const { dst: 3, value: 0, next: 41 }, // 205
]
