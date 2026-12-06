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
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 2, next: 33 }, // 32
        Op::Const { dst: 0, value: 15, next: 34 }, // 33
        Op::Read { dst: 1, address: 0, next: 35 }, // 34
        Op::Const { dst: 0, value: 100, next: 36 }, // 35
        Op::Write { address: 0, value: 1, next: 37 }, // 36
        Op::Const { dst: 3, value: 110, next: 38 }, // 37
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 39 }, // 38
        Op::Branch { test: 3, nonzero: 40, zero: 43 }, // 39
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
        Op::Const { dst: 3, value: 0, next: 143 }, // 50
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
        Op::Write { address: 0, value: 1, next: 67 }, // 66
        Op::Const { dst: 0, value: 51, next: 68 }, // 67
        Op::Read { dst: 2, address: 0, next: 69 }, // 68
        Op::Const { dst: 0, value: 100, next: 70 }, // 69
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 71 }, // 70
        Op::Read { dst: 2, address: 0, next: 72 }, // 71
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 73 }, // 72
        Op::Const { dst: 0, value: 22, next: 74 }, // 73
        Op::Write { address: 0, value: 3, next: 75 }, // 74
        Op::Const { dst: 1, value: 0, next: 76 }, // 75
        Op::Const { dst: 0, value: 21, next: 77 }, // 76
        Op::Write { address: 0, value: 1, next: 78 }, // 77
        Op::Const { dst: 0, value: 20, next: 79 }, // 78
        Op::Write { address: 0, value: 1, next: 80 }, // 79
        Op::Const { dst: 1, value: 0, next: 81 }, // 80
        Op::Const { dst: 0, value: 16, next: 82 }, // 81
        Op::Write { address: 0, value: 1, next: 83 }, // 82
        Op::Const { dst: 0, value: 10, next: 84 }, // 83
        Op::Const { dst: 1, value: 1, next: 85 }, // 84
        Op::Const { dst: 2, value: 2, next: 86 }, // 85
        Op::Const { dst: 3, value: price, next: 87 }, // 86
        Op::TransferCompute { recipient: 2, amount: 3, next: 88 }, // 87
        Op::Write { address: 0, value: 1, next: 89 }, // 88
        Op::Read { dst: 1, address: 0, next: 90 }, // 89
        Op::Branch { test: 1, nonzero: 89, zero: 91 }, // 90
        Op::Const { dst: 0, value: 11, next: 92 }, // 91
        Op::Read { dst: 1, address: 0, next: 93 }, // 92
        Op::Const { dst: 0, value: 23, next: 94 }, // 93
        Op::Write { address: 0, value: 1, next: 95 }, // 94
        Op::Const { dst: 0, value: 100, next: 96 }, // 95
        Op::Read { dst: 2, address: 0, next: 97 }, // 96
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 98 }, // 97
        Op::Const { dst: 0, value: 22, next: 99 }, // 98
        Op::Read { dst: 2, address: 0, next: 100 }, // 99
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 101 }, // 100
        Op::Branch { test: 3, nonzero: 135, zero: 102 }, // 101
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
        Op::Const { dst: 0, value: 101, next: 116 }, // 115
        Op::Read { dst: 2, address: 0, next: 117 }, // 116
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 118 }, // 117
        Op::Const { dst: 0, value: 22, next: 119 }, // 118
        Op::Read { dst: 2, address: 0, next: 120 }, // 119
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 121 }, // 120
        Op::Branch { test: 3, nonzero: 135, zero: 122 }, // 121
        Op::Const { dst: 0, value: 23, next: 123 }, // 122
        Op::Read { dst: 1, address: 0, next: 124 }, // 123
        Op::Const { dst: 0, value: 17, next: 125 }, // 124
        Op::Read { dst: 2, address: 0, next: 126 }, // 125
        Op::Const { dst: 0, value: 100, next: 127 }, // 126
        Op::Read { dst: 3, address: 0, next: 128 }, // 127
        Op::Write { address: 0, value: 1, next: 129 }, // 128
        Op::Const { dst: 3, value: 110, next: 130 }, // 129
        Op::Sub { dst: 3, lhs: 0, rhs: 3, next: 131 }, // 130
        Op::Branch { test: 3, nonzero: 132, zero: 135 }, // 131
        Op::Const { dst: 3, value: 1, next: 133 }, // 132
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 134 }, // 133
        Op::Add { dst: 1, lhs: 1, rhs: 2, next: 127 }, // 134
        Op::Const { dst: 0, value: 12, next: 136 }, // 135
        Op::Read { dst: 1, address: 0, next: 137 }, // 136
        Op::Const { dst: 0, value: 51, next: 138 }, // 137
        Op::Read { dst: 2, address: 0, next: 139 }, // 138
        Op::Const { dst: 0, value: 100, next: 140 }, // 139
        Op::Add { dst: 0, lhs: 0, rhs: 2, next: 141 }, // 140
        Op::Write { address: 0, value: 1, next: 142 }, // 141
        Op::Const { dst: 3, value: 0, next: 143 }, // 142
        Op::Const { dst: 0, value: 51, next: 144 }, // 143
        Op::Read { dst: 1, address: 0, next: 145 }, // 144
        Op::Const { dst: 0, value: 16, next: 146 }, // 145
        Op::Write { address: 0, value: 1, next: 147 }, // 146
        Op::Const { dst: 0, value: 10, next: 148 }, // 147
        Op::Const { dst: 1, value: 2, next: 149 }, // 148
        Op::Write { address: 0, value: 1, next: 150 }, // 149
        Op::Read { dst: 1, address: 0, next: 151 }, // 150
        Op::Branch { test: 1, nonzero: 150, zero: 152 }, // 151
        Op::Const { dst: 0, value: 11, next: 153 }, // 152
        Op::Read { dst: 1, address: 0, next: 154 }, // 153
        Op::Branch { test: 1, nonzero: 155, zero: 51 }, // 154
        Op::Const { dst: 0, value: 12, next: 156 }, // 155
        Op::Read { dst: 1, address: 0, next: 157 }, // 156
        Op::Const { dst: 0, value: 13, next: 158 }, // 157
        Op::Write { address: 0, value: 1, next: 159 }, // 158
        Op::Const { dst: 1, value: 1, next: 160 }, // 159
        Op::Const { dst: 0, value: 14, next: 161 }, // 160
        Op::Write { address: 0, value: 1, next: 162 }, // 161
        Op::Const { dst: 3, value: 0, next: 43 }, // 162
]
