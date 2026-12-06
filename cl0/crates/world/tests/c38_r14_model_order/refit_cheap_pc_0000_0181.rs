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
        Op::Const { dst: 0, value: 12, next: 47 }, // 46
        Op::Write { address: 0, value: 1, next: 48 }, // 47
        Op::Const { dst: 3, value: 0, next: 162 }, // 48
        Op::Const { dst: 0, value: 51, next: 50 }, // 49
        Op::Read { dst: 1, address: 0, next: 51 }, // 50
        Op::Const { dst: 0, value: 16, next: 52 }, // 51
        Op::Write { address: 0, value: 1, next: 53 }, // 52
        Op::Const { dst: 0, value: 10, next: 54 }, // 53
        Op::Const { dst: 1, value: 1, next: 55 }, // 54
        Op::Const { dst: 2, value: 2, next: 56 }, // 55
        Op::Const { dst: 3, value: price, next: 57 }, // 56
        Op::TransferCompute { recipient: 2, amount: 3, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Read { dst: 1, address: 0, next: 60 }, // 59
        Op::Branch { test: 1, nonzero: 59, zero: 61 }, // 60
        Op::Const { dst: 0, value: 11, next: 62 }, // 61
        Op::Read { dst: 1, address: 0, next: 63 }, // 62
        Op::Const { dst: 0, value: 12, next: 64 }, // 63
        Op::Write { address: 0, value: 1, next: 65 }, // 64
        Op::Const { dst: 0, value: 21, next: 66 }, // 65
        Op::Read { dst: 1, address: 0, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 70 }, // 69
        Op::Branch { test: 3, nonzero: 71, zero: 154 }, // 70
        Op::Branch { test: 1, nonzero: 75, zero: 72 }, // 71
        Op::Const { dst: 0, value: 21, next: 73 }, // 72
        Op::Write { address: 0, value: 2, next: 74 }, // 73
        Op::Const { dst: 3, value: 0, next: 154 }, // 74
        Op::SenseOwnCredits { dst: 1, next: 76 }, // 75
        Op::Const { dst: 2, value: 220+3*price, next: 77 }, // 76
        Op::LessThan { dst: 3, lhs: 1, rhs: 2, next: 78 }, // 77
        Op::Branch { test: 3, nonzero: 154, zero: 79 }, // 78
        Op::Const { dst: 1, value: 0, next: 80 }, // 79
        Op::Const { dst: 0, value: 21, next: 81 }, // 80
        Op::Write { address: 0, value: 1, next: 82 }, // 81
        Op::Const { dst: 1, value: 0, next: 83 }, // 82
        Op::Const { dst: 0, value: 16, next: 84 }, // 83
        Op::Write { address: 0, value: 1, next: 85 }, // 84
        Op::Const { dst: 0, value: 10, next: 86 }, // 85
        Op::Const { dst: 1, value: 1, next: 87 }, // 86
        Op::Const { dst: 2, value: 2, next: 88 }, // 87
        Op::Const { dst: 3, value: price, next: 89 }, // 88
        Op::TransferCompute { recipient: 2, amount: 3, next: 90 }, // 89
        Op::Write { address: 0, value: 1, next: 91 }, // 90
        Op::Read { dst: 1, address: 0, next: 92 }, // 91
        Op::Branch { test: 1, nonzero: 91, zero: 93 }, // 92
        Op::Const { dst: 0, value: 11, next: 94 }, // 93
        Op::Read { dst: 1, address: 0, next: 95 }, // 94
        Op::Const { dst: 0, value: 35, next: 96 }, // 95
        Op::Write { address: 0, value: 1, next: 97 }, // 96
        Op::Const { dst: 1, value: 1, next: 98 }, // 97
        Op::Const { dst: 0, value: 16, next: 99 }, // 98
        Op::Write { address: 0, value: 1, next: 100 }, // 99
        Op::Const { dst: 0, value: 10, next: 101 }, // 100
        Op::Const { dst: 1, value: 1, next: 102 }, // 101
        Op::Const { dst: 2, value: 2, next: 103 }, // 102
        Op::Const { dst: 3, value: price, next: 104 }, // 103
        Op::TransferCompute { recipient: 2, amount: 3, next: 105 }, // 104
        Op::Write { address: 0, value: 1, next: 106 }, // 105
        Op::Read { dst: 1, address: 0, next: 107 }, // 106
        Op::Branch { test: 1, nonzero: 106, zero: 108 }, // 107
        Op::Const { dst: 0, value: 11, next: 109 }, // 108
        Op::Read { dst: 1, address: 0, next: 110 }, // 109
        Op::Const { dst: 0, value: 35, next: 111 }, // 110
        Op::Read { dst: 2, address: 0, next: 112 }, // 111
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 113 }, // 112
        Op::Const { dst: 0, value: 33, next: 114 }, // 113
        Op::Write { address: 0, value: 3, next: 115 }, // 114
        Op::Const { dst: 0, value: 32, next: 116 }, // 115
        Op::Write { address: 0, value: 2, next: 117 }, // 116
        Op::Const { dst: 1, value: 2, next: 118 }, // 117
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
        Op::Const { dst: 0, value: 33, next: 131 }, // 130
        Op::Read { dst: 2, address: 0, next: 132 }, // 131
        Op::Const { dst: 0, value: 32, next: 133 }, // 132
        Op::Read { dst: 3, address: 0, next: 134 }, // 133
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 135 }, // 134
        Op::Add { dst: 3, lhs: 3, rhs: 2, next: 136 }, // 135
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 137 }, // 136
        Op::Branch { test: 3, nonzero: 154, zero: 138 }, // 137
        Op::Const { dst: 1, value: 1, next: 139 }, // 138
        Op::Const { dst: 0, value: 30, next: 140 }, // 139
        Op::Write { address: 0, value: 1, next: 141 }, // 140
        Op::Const { dst: 0, value: 32, next: 142 }, // 141
        Op::Read { dst: 1, address: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 33, next: 144 }, // 143
        Op::Read { dst: 2, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 100, next: 146 }, // 145
        Op::Read { dst: 3, address: 0, next: 147 }, // 146
        Op::Write { address: 0, value: 1, next: 148 }, // 147
        Op::Const { dst: 3, value: 110, next: 149 }, // 148
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 150 }, // 149
        Op::Branch { test: 3, nonzero: 151, zero: 154 }, // 150
        Op::Const { dst: 3, value: 1, next: 152 }, // 151
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 153 }, // 152
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 146 }, // 153
        Op::Const { dst: 0, value: 12, next: 155 }, // 154
        Op::Read { dst: 1, address: 0, next: 156 }, // 155
        Op::Const { dst: 0, value: 51, next: 157 }, // 156
        Op::Read { dst: 2, address: 0, next: 158 }, // 157
        Op::Const { dst: 0, value: 100, next: 159 }, // 158
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 160 }, // 159
        Op::Write { address: 0, value: 1, next: 161 }, // 160
        Op::Const { dst: 3, value: 0, next: 162 }, // 161
        Op::Const { dst: 0, value: 51, next: 163 }, // 162
        Op::Read { dst: 1, address: 0, next: 164 }, // 163
        Op::Const { dst: 0, value: 16, next: 165 }, // 164
        Op::Write { address: 0, value: 1, next: 166 }, // 165
        Op::Const { dst: 0, value: 10, next: 167 }, // 166
        Op::Const { dst: 1, value: 2, next: 168 }, // 167
        Op::Write { address: 0, value: 1, next: 169 }, // 168
        Op::Read { dst: 1, address: 0, next: 170 }, // 169
        Op::Branch { test: 1, nonzero: 169, zero: 171 }, // 170
        Op::Const { dst: 0, value: 11, next: 172 }, // 171
        Op::Read { dst: 1, address: 0, next: 173 }, // 172
        Op::Branch { test: 1, nonzero: 174, zero: 49 }, // 173
        Op::Const { dst: 0, value: 12, next: 175 }, // 174
        Op::Read { dst: 1, address: 0, next: 176 }, // 175
        Op::Const { dst: 0, value: 13, next: 177 }, // 176
        Op::Write { address: 0, value: 1, next: 178 }, // 177
        Op::Const { dst: 1, value: 1, next: 179 }, // 178
        Op::Const { dst: 0, value: 14, next: 180 }, // 179
        Op::Write { address: 0, value: 1, next: 181 }, // 180
        Op::Const { dst: 3, value: 0, next: 41 }, // 181
]
