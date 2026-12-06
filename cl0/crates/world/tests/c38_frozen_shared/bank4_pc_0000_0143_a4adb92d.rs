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
        Op::Sub { dst: 1, lhs: 1, rhs: 2, next: 31 }, // 30
        Op::Const { dst: 0, value: 17, next: 32 }, // 31
        Op::Write { address: 0, value: 1, next: 33 }, // 32
        Op::Const { dst: 1, value: 100, next: 34 }, // 33
        Op::Const { dst: 0, value: 20, next: 35 }, // 34
        Op::Write { address: 0, value: 1, next: 36 }, // 35
        Op::Const { dst: 0, value: 51, next: 37 }, // 36
        Op::Read { dst: 2, address: 0, next: 38 }, // 37
        Op::Const { dst: 0, value: 100, next: 39 }, // 38
        Op::Read { dst: 1, address: 0, next: 40 }, // 39
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 41 }, // 40
        Op::Branch { test: 3, nonzero: 42, zero: 54 }, // 41
        Op::Const { dst: 0, value: 102, next: 43 }, // 42
        Op::Read { dst: 1, address: 0, next: 44 }, // 43
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 45 }, // 44
        Op::Branch { test: 3, nonzero: 46, zero: 54 }, // 45
        Op::Const { dst: 0, value: 104, next: 47 }, // 46
        Op::Read { dst: 1, address: 0, next: 48 }, // 47
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 49 }, // 48
        Op::Branch { test: 3, nonzero: 50, zero: 54 }, // 49
        Op::Const { dst: 0, value: 106, next: 51 }, // 50
        Op::Read { dst: 1, address: 0, next: 52 }, // 51
        Op::Sub { dst: 3, lhs: 1, rhs: 2, next: 53 }, // 52
        Op::Branch { test: 3, nonzero: 65, zero: 54 }, // 53
        Op::Add { dst: 1, lhs: 0, rhs: 0, next: 55 }, // 54
        Op::Const { dst: 3, value: 0, next: 56 }, // 55
        Op::Add { dst: 1, lhs: 0, rhs: 3, next: 57 }, // 56
        Op::Const { dst: 0, value: 19, next: 58 }, // 57
        Op::Write { address: 0, value: 1, next: 59 }, // 58
        Op::Const { dst: 0, value: 19, next: 60 }, // 59
        Op::Read { dst: 0, address: 0, next: 61 }, // 60
        Op::Const { dst: 3, value: 1, next: 62 }, // 61
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 63 }, // 62
        Op::Read { dst: 1, address: 0, next: 64 }, // 63
        Op::Const { dst: 3, value: 0, next: 99 }, // 64
        Op::Const { dst: 0, value: 20, next: 66 }, // 65
        Op::Read { dst: 1, address: 0, next: 67 }, // 66
        Op::Const { dst: 0, value: 19, next: 68 }, // 67
        Op::Write { address: 0, value: 1, next: 69 }, // 68
        Op::Const { dst: 0, value: 51, next: 70 }, // 69
        Op::Read { dst: 2, address: 0, next: 71 }, // 70
        Op::Const { dst: 0, value: 19, next: 72 }, // 71
        Op::Read { dst: 0, address: 0, next: 73 }, // 72
        Op::Write { address: 0, value: 2, next: 74 }, // 73
        Op::Const { dst: 0, value: 19, next: 75 }, // 74
        Op::Read { dst: 1, address: 0, next: 76 }, // 75
        Op::Const { dst: 3, value: 2, next: 77 }, // 76
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 78 }, // 77
        Op::Const { dst: 3, value: 108, next: 79 }, // 78
        Op::Sub { dst: 3, lhs: 1, rhs: 3, next: 80 }, // 79
        Op::Branch { test: 3, nonzero: 82, zero: 81 }, // 80
        Op::Const { dst: 1, value: 100, next: 82 }, // 81
        Op::Const { dst: 0, value: 20, next: 83 }, // 82
        Op::Write { address: 0, value: 1, next: 84 }, // 83
        Op::Const { dst: 0, value: 51, next: 85 }, // 84
        Op::Read { dst: 2, address: 0, next: 86 }, // 85
        Op::Const { dst: 0, value: 15, next: 87 }, // 86
        Op::Read { dst: 1, address: 0, next: 88 }, // 87
        Op::Const { dst: 0, value: 17, next: 89 }, // 88
        Op::Read { dst: 3, address: 0, next: 90 }, // 89
        Op::Add { dst: 1, lhs: 1, rhs: 3, next: 91 }, // 90
        Op::Const { dst: 0, value: 1, next: 92 }, // 91
        Op::Sub { dst: 2, lhs: 2, rhs: 0, next: 93 }, // 92
        Op::Branch { test: 2, nonzero: 90, zero: 94 }, // 93
        Op::Const { dst: 0, value: 19, next: 95 }, // 94
        Op::Read { dst: 0, address: 0, next: 96 }, // 95
        Op::Const { dst: 3, value: 1, next: 97 }, // 96
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 98 }, // 97
        Op::Write { address: 0, value: 1, next: 99 }, // 98
        Op::Const { dst: 0, value: 12, next: 100 }, // 99
        Op::Write { address: 0, value: 1, next: 101 }, // 100
        Op::Const { dst: 3, value: 0, next: 124 }, // 101
        Op::Const { dst: 0, value: 51, next: 103 }, // 102
        Op::Read { dst: 1, address: 0, next: 104 }, // 103
        Op::Const { dst: 0, value: 16, next: 105 }, // 104
        Op::Write { address: 0, value: 1, next: 106 }, // 105
        Op::Const { dst: 0, value: 10, next: 107 }, // 106
        Op::Const { dst: 1, value: 1, next: 108 }, // 107
        Op::Const { dst: 2, value: 2, next: 109 }, // 108
        Op::Const { dst: 3, value: price, next: 110 }, // 109
        Op::TransferCompute { recipient: 2, amount: 3, next: 111 }, // 110
        Op::Write { address: 0, value: 1, next: 112 }, // 111
        Op::Read { dst: 1, address: 0, next: 113 }, // 112
        Op::Branch { test: 1, nonzero: 112, zero: 114 }, // 113
        Op::Const { dst: 0, value: 11, next: 115 }, // 114
        Op::Read { dst: 1, address: 0, next: 116 }, // 115
        Op::Const { dst: 0, value: 19, next: 117 }, // 116
        Op::Read { dst: 0, address: 0, next: 118 }, // 117
        Op::Const { dst: 3, value: 1, next: 119 }, // 118
        Op::Add { dst: 0, lhs: 0, rhs: 3, next: 120 }, // 119
        Op::Read { dst: 2, address: 0, next: 121 }, // 120
        Op::Write { address: 0, value: 1, next: 122 }, // 121
        Op::Const { dst: 0, value: 12, next: 123 }, // 122
        Op::Write { address: 0, value: 1, next: 124 }, // 123
        Op::Const { dst: 0, value: 51, next: 125 }, // 124
        Op::Read { dst: 1, address: 0, next: 126 }, // 125
        Op::Const { dst: 0, value: 16, next: 127 }, // 126
        Op::Write { address: 0, value: 1, next: 128 }, // 127
        Op::Const { dst: 0, value: 10, next: 129 }, // 128
        Op::Const { dst: 1, value: 2, next: 130 }, // 129
        Op::Write { address: 0, value: 1, next: 131 }, // 130
        Op::Read { dst: 1, address: 0, next: 132 }, // 131
        Op::Branch { test: 1, nonzero: 131, zero: 133 }, // 132
        Op::Const { dst: 0, value: 11, next: 134 }, // 133
        Op::Read { dst: 1, address: 0, next: 135 }, // 134
        Op::Branch { test: 1, nonzero: 136, zero: 102 }, // 135
        Op::Const { dst: 0, value: 12, next: 137 }, // 136
        Op::Read { dst: 1, address: 0, next: 138 }, // 137
        Op::Const { dst: 0, value: 13, next: 139 }, // 138
        Op::Write { address: 0, value: 1, next: 140 }, // 139
        Op::Const { dst: 1, value: 1, next: 141 }, // 140
        Op::Const { dst: 0, value: 14, next: 142 }, // 141
        Op::Write { address: 0, value: 1, next: 143 }, // 142
        Op::Const { dst: 3, value: 0, next: 36 }, // 143
]
