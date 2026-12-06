//! C39-R10b isolated paid two-program semantic witness search.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 100_000;
const CATALOG: [[i64; 3]; 64] = [
    [2, -1, 2],
    [-1, -3, 3],
    [-3, 0, 1],
    [-3, -2, 1],
    [-1, -2, 0],
    [0, -1, 1],
    [-1, -2, 1],
    [0, -2, -2],
    [2, 2, -3],
    [3, -1, 3],
    [2, -2, 1],
    [-3, 3, 0],
    [-3, -2, 3],
    [-2, -2, -1],
    [0, -2, 0],
    [-2, 2, 2],
    [-1, -1, 2],
    [-2, -2, 3],
    [-3, 1, -2],
    [-3, 1, 0],
    [1, 2, 1],
    [-3, 0, 3],
    [1, 3, -2],
    [-2, -3, 3],
    [-3, 3, -2],
    [1, 0, 3],
    [1, -1, 1],
    [-2, -1, 2],
    [-3, -1, -2],
    [-2, 3, 2],
    [-1, 1, 3],
    [-3, 2, 1],
    [3, 3, -1],
    [0, 3, 1],
    [-3, -1, 0],
    [3, 1, -3],
    [0, 3, 0],
    [-2, 0, 1],
    [-2, 1, 2],
    [1, 2, -2],
    [-2, 2, 1],
    [1, 1, 3],
    [-3, 1, 1],
    [0, 2, -2],
    [-2, 0, -2],
    [-2, 2, -2],
    [-3, -2, -1],
    [-2, 0, -1],
    [-3, 3, -3],
    [3, -3, -2],
    [-3, 2, -3],
    [-2, -2, 1],
    [2, -2, -1],
    [0, -3, -1],
    [0, 1, -3],
    [-1, 2, 0],
    [-3, -3, 0],
    [-1, -2, -3],
    [0, -2, -1],
    [-2, -1, 0],
    [3, -1, 1],
    [3, 0, 2],
    [-3, -3, -2],
    [0, -1, -1],
];
fn actor() -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: 1000,
            next: 1,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 2,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 4,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 5,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 6,
        },
        Op::Const {
            dst: 0,
            value: 100,
            next: 7,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 8,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 9,
        },
        Op::Const {
            dst: 3,
            value: 99,
            next: 10,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 11,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 12,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 20,
        },
        Op::Const {
            dst: 0,
            value: 110,
            next: 14,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 15,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 16,
        },
        Op::Const {
            dst: 3,
            value: 109,
            next: 17,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 18,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 19,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 20,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 21,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 22,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 23,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 24,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 25,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 26,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 27,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 28,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 29,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 30,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 31,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 32,
        },
        Op::Const {
            dst: 2,
            value: 0,
            next: 33,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 34,
        },
        Op::Branch {
            test: 3,
            nonzero: 35,
            zero: 230,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 36,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 37,
        },
        Op::Const {
            dst: 2,
            value: 0,
            next: 38,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 39,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 40,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 41,
        },
        Op::Branch {
            test: 3,
            nonzero: 42,
            zero: 52,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 43,
        },
        Op::Branch {
            test: 3,
            nonzero: 44,
            zero: 55,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 45,
        },
        Op::Branch {
            test: 3,
            nonzero: 46,
            zero: 58,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 47,
        },
        Op::Branch {
            test: 3,
            nonzero: 48,
            zero: 61,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 49,
        },
        Op::Branch {
            test: 3,
            nonzero: 50,
            zero: 64,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 51,
        },
        Op::Branch {
            test: 3,
            nonzero: 67,
            zero: 67,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 53,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 54,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 56,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 57,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 59,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 60,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 62,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 63,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 65,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 66,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 68,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 69,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 71,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 72,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 73,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 74,
        },
        Op::Branch {
            test: 3,
            nonzero: 75,
            zero: 230,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 76,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 77,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 78,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 79,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 80,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 81,
        },
        Op::Branch {
            test: 3,
            nonzero: 82,
            zero: 92,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 83,
        },
        Op::Branch {
            test: 3,
            nonzero: 84,
            zero: 95,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 85,
        },
        Op::Branch {
            test: 3,
            nonzero: 86,
            zero: 98,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 87,
        },
        Op::Branch {
            test: 3,
            nonzero: 88,
            zero: 101,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 89,
        },
        Op::Branch {
            test: 3,
            nonzero: 90,
            zero: 104,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 91,
        },
        Op::Branch {
            test: 3,
            nonzero: 107,
            zero: 107,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 93,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 94,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 96,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 97,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 99,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 100,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 102,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 103,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 105,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 106,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 108,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 109,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 111,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 112,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 113,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 114,
        },
        Op::Branch {
            test: 3,
            nonzero: 115,
            zero: 230,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 116,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 117,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 118,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 119,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 120,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 121,
        },
        Op::Branch {
            test: 3,
            nonzero: 122,
            zero: 132,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 123,
        },
        Op::Branch {
            test: 3,
            nonzero: 124,
            zero: 135,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 125,
        },
        Op::Branch {
            test: 3,
            nonzero: 126,
            zero: 138,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 127,
        },
        Op::Branch {
            test: 3,
            nonzero: 128,
            zero: 141,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 129,
        },
        Op::Branch {
            test: 3,
            nonzero: 130,
            zero: 144,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 131,
        },
        Op::Branch {
            test: 3,
            nonzero: 147,
            zero: 147,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 133,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 134,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 136,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 137,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 139,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 140,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 142,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 143,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 145,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 146,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 148,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 149,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 151,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 152,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 153,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 154,
        },
        Op::Branch {
            test: 3,
            nonzero: 155,
            zero: 230,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 156,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 157,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 158,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 159,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 160,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 161,
        },
        Op::Branch {
            test: 3,
            nonzero: 162,
            zero: 172,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 163,
        },
        Op::Branch {
            test: 3,
            nonzero: 164,
            zero: 175,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 165,
        },
        Op::Branch {
            test: 3,
            nonzero: 166,
            zero: 178,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 167,
        },
        Op::Branch {
            test: 3,
            nonzero: 168,
            zero: 181,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 169,
        },
        Op::Branch {
            test: 3,
            nonzero: 170,
            zero: 184,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 171,
        },
        Op::Branch {
            test: 3,
            nonzero: 187,
            zero: 187,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 173,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 174,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 190,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 176,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 177,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 190,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 179,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 180,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 190,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 182,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 183,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 190,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 185,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 186,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 190,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 188,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 189,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 190,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 191,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 192,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 193,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 194,
        },
        Op::Branch {
            test: 3,
            nonzero: 195,
            zero: 230,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 196,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 197,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 198,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 199,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 200,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 201,
        },
        Op::Branch {
            test: 3,
            nonzero: 202,
            zero: 212,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 203,
        },
        Op::Branch {
            test: 3,
            nonzero: 204,
            zero: 215,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 205,
        },
        Op::Branch {
            test: 3,
            nonzero: 206,
            zero: 218,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 207,
        },
        Op::Branch {
            test: 3,
            nonzero: 208,
            zero: 221,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 209,
        },
        Op::Branch {
            test: 3,
            nonzero: 210,
            zero: 224,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 211,
        },
        Op::Branch {
            test: 3,
            nonzero: 227,
            zero: 227,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 213,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 214,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 230,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 216,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 217,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 230,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 219,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 220,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 230,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 222,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 223,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 230,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 225,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 226,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 230,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 228,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 229,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 230,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 231,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 232,
        },
        Op::Const {
            dst: 2,
            value: 100,
            next: 233,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 234,
        },
        Op::Branch {
            test: 3,
            nonzero: 237,
            zero: 235,
        },
        Op::Const {
            dst: 3,
            value: 40,
            next: 236,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 13,
        },
        Op::Const {
            dst: 3,
            value: 40,
            next: 238,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 239,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 240,
        },
        Op::Branch {
            test: 3,
            nonzero: 257,
            zero: 241,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 242,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 243,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 244,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 245,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 246,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 247,
        },
        Op::Const {
            dst: 3,
            value: 12,
            next: 248,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 249,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 250,
        },
        Op::Branch {
            test: 3,
            nonzero: 251,
            zero: 261,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 252,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 253,
        },
        Op::Const {
            dst: 1,
            value: 3,
            next: 254,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 255,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 256,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 6,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 258,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 259,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 260,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 264,
        },
        Op::Const {
            dst: 0,
            value: -1,
            next: 262,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 263,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 264,
        },
        Op::Halt,
    ]
}
fn eval(p: &[i64], v: [i64; 3]) -> i64 {
    let [mut a, x, y] = v;
    for d in p {
        a = match d {
            0 => a + x,
            1 => a - x,
            2 => a + y,
            3 => a - y,
            4 => i64::from(a < x),
            5 => i64::from(x < a),
            _ => unreachable!(),
        }
    }
    a
}
fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}
#[test]
fn c39_r10b_native_semantic_pair() {
    let fixtures: Vec<(Vec<i64>, Vec<i64>)> = vec![
        (vec![4, 5], vec![0, 0, 0, 4]),
        (vec![4, 5], vec![0, 0, 0, 4]),
        (vec![4, 3, 4], vec![0, 5, 3, 4]),
        (vec![1, 3, 5], vec![1, 1, 3, 5]),
        (vec![3, 3, 4], vec![0, 3, 3, 4]),
        (vec![3, 3, 5], vec![0, 3, 3, 5]),
        (vec![4, 3, 4], vec![0, 5, 3, 4]),
        (vec![2, 2, 5], vec![0, 2, 2, 5]),
        (vec![4, 5], vec![0, 0, 0, 4]),
        (vec![4, 3, 4], vec![0, 5, 3, 4]),
        (vec![5, 3, 4], vec![0, 4, 3, 4]),
        (vec![5, 3, 4], vec![0, 4, 3, 4]),
        (vec![4, 5], vec![0, 0, 0, 4]),
        (vec![2, 2, 5], vec![0, 2, 2, 5]),
        (vec![5, 3, 4], vec![0, 4, 3, 4]),
        (vec![0, 5, 2, 5], vec![1, 2, 2, 5]),
        (vec![4, 3, 4], vec![0, 5, 3, 4]),
        (vec![1, 3, 5], vec![1, 1, 3, 5]),
        (vec![4, 3, 4], vec![0, 5, 3, 4]),
        (vec![3, 3, 5], vec![0, 3, 3, 5]),
        (vec![3, 3, 4], vec![0, 3, 3, 4]),
        (vec![], vec![]),
        (vec![0, 1], vec![]),
        (vec![0, 2], vec![2, 0]),
        (vec![4, 4], vec![4, 4]),
        (vec![0, 5, 3, 3, 4], vec![5, 3, 3, 4]),
    ];
    for (i, limit, want_index, want_steps, want_peak) in [
        (0, 8, 0, 186, 474),
        (0, 64, 0, 186, 474),
        (1, 8, 0, 186, 474),
        (1, 64, 0, 186, 474),
        (2, 8, 0, 221, 475),
        (2, 64, 0, 221, 475),
        (3, 8, 3, 870, 475),
        (3, 64, 3, 870, 475),
        (4, 8, 4, 1099, 475),
        (4, 64, 4, 1099, 475),
        (5, 8, 4, 1119, 475),
        (5, 64, 4, 1119, 475),
        (6, 8, 0, 221, 475),
        (6, 64, 0, 221, 475),
        (7, 8, 3, 862, 475),
        (7, 64, 3, 862, 475),
        (8, 8, 0, 186, 474),
        (8, 64, 0, 186, 474),
        (9, 8, 0, 221, 475),
        (9, 64, 0, 221, 475),
        (10, 8, 0, 221, 475),
        (10, 64, 0, 221, 475),
        (11, 8, 0, 221, 475),
        (11, 64, 0, 221, 475),
        (12, 8, 0, 186, 474),
        (12, 64, 0, 186, 474),
        (13, 8, 3, 862, 475),
        (13, 64, 3, 862, 475),
        (14, 8, 0, 221, 475),
        (14, 64, 0, 221, 475),
        (15, 8, 2, 714, 476),
        (15, 64, 2, 714, 476),
        (16, 8, 0, 221, 475),
        (16, 64, 0, 221, 475),
        (17, 8, 3, 870, 475),
        (17, 64, 3, 870, 475),
        (18, 8, 0, 221, 475),
        (18, 64, 0, 221, 475),
        (19, 8, 4, 1119, 475),
        (19, 64, 4, 1119, 475),
        (20, 8, 4, 1099, 475),
        (20, 64, 4, 1099, 475),
        (21, 8, -1, 611, 468),
        (21, 64, -1, 4867, 468),
        (22, 8, -1, 867, 470),
        (22, 64, -1, 6915, 470),
        (23, 8, -1, 1155, 472),
        (23, 64, -1, 9219, 472),
        (24, 8, -1, 1347, 472),
        (24, 64, -1, 10755, 472),
        (25, 8, 5, 1590, 477),
        (25, 64, 5, 1590, 477),
    ] {
        let (left, right) = &fixtures[i];
        let mut w = World::with_strict_capacity(224, 512, 640);
        w.load(Process::new(1, actor(), CREDIT)).unwrap();
        set(&mut w, 99, left.len() as i64);
        set(&mut w, 109, right.len() as i64);
        set(&mut w, 12, limit as i64);
        for (j, d) in left.iter().enumerate() {
            set(&mut w, 100 + j as i64, *d);
        }
        for (j, d) in right.iter().enumerate() {
            set(&mut w, 110 + j as i64, *d);
        }
        for (j, v) in CATALOG.iter().enumerate() {
            for (k, x) in v.iter().enumerate() {
                set(&mut w, 1000 + 3 * j as i64 + k as i64, *x);
            }
        }
        let expected = CATALOG
            .iter()
            .take(limit)
            .position(|v| eval(left, *v) != eval(right, *v))
            .map(|i| i as i64)
            .unwrap_or(-1);
        assert_eq!(expected, want_index);
        let (mut steps, mut peak) = (0_u64, w.occupied_units());
        loop {
            assert!(steps < CREDIT);
            assert!(w.step());
            steps += 1;
            assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
            peak = peak.max(w.occupied_units());
            let e = w.events().last().unwrap();
            assert!(!matches!(&e.kind, EventKind::Trapped(_)));
            if let EventKind::CellWritten { key: 60, value } = &e.kind {
                assert_eq!(*value, expected);
                break;
            }
        }
        assert_eq!((steps, peak), (want_steps, want_peak));
        assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
        println!("R10B fixture={i} limit={limit} index={expected} steps={steps} peak={peak}");
    }
}
