//! C39-R9b — integrated native generation, retained observations and live construction.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const TRAIN: [[i64; 3]; 24] = [
    [0, 0, 0],
    [1, 2, -1],
    [-2, 1, 3],
    [3, -2, 1],
    [-1, -3, -2],
    [2, 0, 3],
    [0, 3, -3],
    [4, 1, -2],
    [-4, 2, 1],
    [1, -1, 0],
    [0, -2, 2],
    [2, 3, 4],
    [5, -4, 2],
    [-3, -1, 4],
    [3, 3, 3],
    [-2, -2, -2],
    [-3, 0, 4],
    [0, 1, -2],
    [-4, 0, 0],
    [0, 1, 2],
    [-3, 0, -4],
    [1, 1, -4],
    [7, -5, 3],
    [-6, 4, -7],
];
const CREDIT: u64 = 3_000_000;
fn actor() -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: 0,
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
            dst: 3,
            value: 11,
            next: 4,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 5,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 6,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 7,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 79,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 9,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 10,
        },
        Op::Branch {
            test: 0,
            nonzero: 66,
            zero: 11,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 12,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 13,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 14,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 15,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 16,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 17,
        },
        Op::Branch {
            test: 3,
            nonzero: 18,
            zero: 75,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 19,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 20,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 21,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 22,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 23,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 24,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 25,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 26,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 27,
        },
        Op::Const {
            dst: 0,
            value: -1,
            next: 28,
        },
        Op::Write {
            address: 1,
            value: 0,
            next: 29,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 30,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 31,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 32,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 33,
        },
        Op::Read {
            dst: 2,
            address: 1,
            next: 34,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 35,
        },
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 1,
            next: 36,
        },
        Op::Branch {
            test: 0,
            nonzero: 38,
            zero: 37,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 43,
        },
        Op::Const {
            dst: 1,
            value: 99,
            next: 39,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 40,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 41,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 42,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 43,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 0,
            next: 44,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 0,
            next: 45,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 0,
            next: 46,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 47,
        },
        Op::Const {
            dst: 1,
            value: 200,
            next: 48,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 49,
        },
        Op::Read {
            dst: 2,
            address: 0,
            next: 50,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 51,
        },
        Op::Sub {
            dst: 3,
            lhs: 2,
            rhs: 1,
            next: 52,
        },
        Op::Branch {
            test: 3,
            nonzero: 53,
            zero: 72,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 54,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 55,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 56,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 57,
        },
        Op::Write {
            address: 1,
            value: 2,
            next: 58,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 59,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 60,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 61,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 62,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 63,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 64,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 65,
        },
        Op::Branch {
            test: 3,
            nonzero: 23,
            zero: 5,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 67,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 68,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 69,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 70,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 71,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 29,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 73,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 74,
        },
        Op::Branch {
            test: 0,
            nonzero: 66,
            zero: 11,
        },
        Op::Const {
            dst: 0,
            value: -1,
            next: 76,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 77,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 78,
        },
        Op::Halt,
        Op::Const {
            dst: 0,
            value: 1000,
            next: 80,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 81,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 82,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 83,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 84,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 85,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 86,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 87,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 88,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 89,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 90,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 91,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 92,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 93,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 94,
        },
        Op::Const {
            dst: 2,
            value: 0,
            next: 95,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 96,
        },
        Op::Branch {
            test: 3,
            nonzero: 97,
            zero: 277,
        },
        Op::Const {
            dst: 3,
            value: 100,
            next: 98,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 99,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 100,
        },
        Op::Branch {
            test: 3,
            nonzero: 101,
            zero: 111,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 102,
        },
        Op::Branch {
            test: 3,
            nonzero: 103,
            zero: 114,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 104,
        },
        Op::Branch {
            test: 3,
            nonzero: 105,
            zero: 117,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 106,
        },
        Op::Branch {
            test: 3,
            nonzero: 107,
            zero: 120,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 108,
        },
        Op::Branch {
            test: 3,
            nonzero: 109,
            zero: 123,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 110,
        },
        Op::Branch {
            test: 3,
            nonzero: 126,
            zero: 126,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 112,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 113,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 129,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 115,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 116,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 129,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 118,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 119,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 129,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 121,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 122,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 129,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 124,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 125,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 129,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 127,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 128,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 129,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 130,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 131,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 132,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 133,
        },
        Op::Branch {
            test: 3,
            nonzero: 134,
            zero: 277,
        },
        Op::Const {
            dst: 3,
            value: 101,
            next: 135,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 136,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 137,
        },
        Op::Branch {
            test: 3,
            nonzero: 138,
            zero: 148,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 139,
        },
        Op::Branch {
            test: 3,
            nonzero: 140,
            zero: 151,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 141,
        },
        Op::Branch {
            test: 3,
            nonzero: 142,
            zero: 154,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 143,
        },
        Op::Branch {
            test: 3,
            nonzero: 144,
            zero: 157,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 145,
        },
        Op::Branch {
            test: 3,
            nonzero: 146,
            zero: 160,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 147,
        },
        Op::Branch {
            test: 3,
            nonzero: 163,
            zero: 163,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 149,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 150,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 152,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 153,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 155,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 156,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 158,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 159,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 161,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 162,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 164,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 165,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 167,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 168,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 169,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 170,
        },
        Op::Branch {
            test: 3,
            nonzero: 171,
            zero: 277,
        },
        Op::Const {
            dst: 3,
            value: 102,
            next: 172,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 173,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 174,
        },
        Op::Branch {
            test: 3,
            nonzero: 175,
            zero: 185,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 176,
        },
        Op::Branch {
            test: 3,
            nonzero: 177,
            zero: 188,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 178,
        },
        Op::Branch {
            test: 3,
            nonzero: 179,
            zero: 191,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 180,
        },
        Op::Branch {
            test: 3,
            nonzero: 181,
            zero: 194,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 182,
        },
        Op::Branch {
            test: 3,
            nonzero: 183,
            zero: 197,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 184,
        },
        Op::Branch {
            test: 3,
            nonzero: 200,
            zero: 200,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 186,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 187,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 189,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 190,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 192,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 193,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 195,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 196,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 198,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 199,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 201,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 202,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 204,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 205,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 206,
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
            zero: 277,
        },
        Op::Const {
            dst: 3,
            value: 103,
            next: 209,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 210,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 211,
        },
        Op::Branch {
            test: 3,
            nonzero: 212,
            zero: 222,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 213,
        },
        Op::Branch {
            test: 3,
            nonzero: 214,
            zero: 225,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 215,
        },
        Op::Branch {
            test: 3,
            nonzero: 216,
            zero: 228,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 217,
        },
        Op::Branch {
            test: 3,
            nonzero: 218,
            zero: 231,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 219,
        },
        Op::Branch {
            test: 3,
            nonzero: 220,
            zero: 234,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 221,
        },
        Op::Branch {
            test: 3,
            nonzero: 237,
            zero: 237,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 223,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 224,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 240,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 226,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 227,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 240,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 229,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 230,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 240,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 232,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 233,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 240,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 235,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 236,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 240,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 238,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 239,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 240,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 241,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 242,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 243,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 244,
        },
        Op::Branch {
            test: 3,
            nonzero: 245,
            zero: 277,
        },
        Op::Const {
            dst: 3,
            value: 104,
            next: 246,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 247,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 248,
        },
        Op::Branch {
            test: 3,
            nonzero: 249,
            zero: 259,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 250,
        },
        Op::Branch {
            test: 3,
            nonzero: 251,
            zero: 262,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 252,
        },
        Op::Branch {
            test: 3,
            nonzero: 253,
            zero: 265,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 254,
        },
        Op::Branch {
            test: 3,
            nonzero: 255,
            zero: 268,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 256,
        },
        Op::Branch {
            test: 3,
            nonzero: 257,
            zero: 271,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 258,
        },
        Op::Branch {
            test: 3,
            nonzero: 274,
            zero: 274,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 260,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 261,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 277,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 263,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 264,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 277,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 266,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 267,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 277,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 269,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 270,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 277,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 272,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 273,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 277,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 275,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 276,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 277,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 278,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 279,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 280,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 281,
        },
        Op::Read {
            dst: 2,
            address: 1,
            next: 282,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 2,
            next: 283,
        },
        Op::Branch {
            test: 3,
            nonzero: 8,
            zero: 284,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 285,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 286,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 287,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 288,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 289,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 290,
        },
        Op::Const {
            dst: 1,
            value: 1128,
            next: 291,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 292,
        },
        Op::Branch {
            test: 3,
            nonzero: 82,
            zero: 293,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 294,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 295,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 296,
        },
        Op::Const {
            dst: 0,
            value: 335,
            next: 297,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 298,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 299,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 300,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 301,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 302,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 303,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 304,
        },
        Op::Branch {
            test: 3,
            nonzero: 305,
            zero: 322,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 306,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 307,
        },
        Op::Read {
            dst: 1,
            address: 1,
            next: 308,
        },
        Op::Const {
            dst: 2,
            value: 341,
            next: 309,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 310,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 311,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 312,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 313,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 314,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 315,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 316,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 317,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 318,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 319,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 320,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 321,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 299,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 323,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 324,
        },
        Op::Const {
            dst: 2,
            value: 336,
            next: 325,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 326,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 327,
        },
        Op::Const {
            dst: 3,
            value: 61,
            next: 328,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 329,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 330,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 331,
        },
        Op::Const {
            dst: 3,
            value: 51,
            next: 332,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 333,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 334,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 335,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 336,
        },
        Op::Const {
            dst: 3,
            value: 53,
            next: 337,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 338,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 339,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 340,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 329,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 336,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 336,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 336,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 336,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 336,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 336,
        },
    ]
}
fn table(canonical: bool) -> Vec<i64> {
    let mut out = Vec::new();
    for row in 0..7 {
        let allowed: &[i64] = if !canonical || row == 0 || row >= 5 {
            &[0, 1, 2, 3, 4, 5]
        } else {
            match row {
                1 => &[0, 2, 3, 4, 5],
                2 => &[1, 2, 3, 4, 5],
                3 => &[2, 4, 5],
                4 => &[3, 4, 5],
                _ => unreachable!(),
            }
        };
        for d in 0..8 {
            out.push(allowed.iter().copied().find(|x| *x >= d).unwrap_or(6));
        }
    }
    out
}
fn normal(p: &[i64]) -> bool {
    p.windows(2).all(|w| {
        let (a, b) = (w[0], w[1]);
        !((a == 0 && b == 1)
            || (a == 1 && b == 0)
            || (a == 2 && b < 4 && b != 2)
            || (a == 3 && b < 4 && b != 3))
    })
}
fn expected(canonical: bool) -> Vec<Vec<i64>> {
    let mut out = Vec::new();
    for n in 0..=5 {
        for k in 0..6_usize.pow(n) {
            let p: Vec<_> = (0..n)
                .map(|i| (k / 6_usize.pow(n - i - 1) % 6) as i64)
                .collect();
            if !canonical || normal(&p) {
                out.push(p)
            }
        }
    }
    out
}

fn recipe(n: usize, k: usize) -> Vec<usize> {
    (0..n)
        .map(|i| k / 6_usize.pow((n - i - 1) as u32) % 6)
        .collect()
}
fn evaluate(r: &[usize], v: [i64; 3]) -> i64 {
    let [mut a, x, y] = v;
    for &d in r {
        a = match d {
            0 => a + x,
            1 => a - x,
            2 => a + y,
            3 => a - y,
            4 => i64::from(a < x),
            5 => i64::from(x < a),
            _ => unreachable!(),
        };
    }
    a
}
fn target(n: usize, k: usize, v: [i64; 3]) -> i64 {
    if n > 0 {
        return evaluate(&recipe(n, k), v);
    }
    let [a, x, y] = v;
    match k {
        0 => a + x * y,
        1 => (a + x + y).abs() % 2,
        2 => a * a + x - y,
        3 => {
            if a > 5 {
                x - y
            } else {
                a + 3 * x
            }
        }
        _ => unreachable!(),
    }
}
fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}

fn grid(lo: i64, hi: i64) -> Vec<[i64; 3]> {
    let mut g = Vec::new();
    for a in (lo..=hi).step_by(2) {
        for x in (lo..=hi).step_by(2) {
            for y in (lo..=hi).step_by(2) {
                let v = [a, x, y];
                if !TRAIN.contains(&v) {
                    g.push(v)
                }
            }
        }
    }
    g
}

#[test]
fn c39_r9b_native_integrated_normal_forms() {
    let raw = grid(-8, 8);
    let test = grid(-9, 9);
    let pool: Vec<_> = (0..8).map(|i| raw[(i * 137 + 17) % raw.len()]).collect();
    let original = actor();
    let initial = original.len();
    let mut stats = [[0_u64; 9]; 2];
    for (
        n,
        k,
        canonical,
        want_steps,
        want_training,
        want_count,
        want_probes,
        want_outputs,
        want_errors,
        want_clones,
        want_patches,
        want_status,
    ) in [
        (3, 19, false, 15091, 2117, 5, 8, 998, 0, 1, 2, "accepted"),
        (3, 19, true, 15091, 2117, 5, 8, 998, 0, 1, 2, "accepted"),
        (
            3, 156, false, 58471, 43501, 190, 8, 998, 0, 3, 4, "accepted",
        ),
        (3, 156, true, 42229, 27259, 113, 8, 998, 0, 3, 4, "accepted"),
        (3, 77, false, 30276, 15306, 61, 8, 998, 0, 3, 4, "accepted"),
        (3, 77, true, 26568, 11598, 43, 8, 998, 0, 3, 4, "accepted"),
        (
            3, 214, false, 70963, 55993, 198, 8, 998, 0, 3, 4, "accepted",
        ),
        (3, 214, true, 50958, 35988, 120, 8, 998, 0, 3, 4, "accepted"),
        (
            3, 135, false, 58061, 43091, 179, 8, 998, 0, 3, 4, "accepted",
        ),
        (3, 135, true, 41402, 26432, 103, 8, 998, 0, 3, 4, "accepted"),
        (3, 56, false, 14703, 1729, 3, 8, 998, 0, 1, 2, "accepted"),
        (3, 56, true, 14703, 1729, 3, 8, 998, 0, 1, 2, "accepted"),
        (
            3, 193, false, 66790, 51820, 232, 8, 998, 0, 3, 4, "accepted",
        ),
        (3, 193, true, 49316, 34346, 146, 8, 998, 0, 3, 4, "accepted"),
        (3, 114, false, 15091, 2117, 5, 8, 998, 0, 1, 2, "accepted"),
        (3, 114, true, 15091, 2117, 5, 8, 998, 0, 1, 2, "accepted"),
        (3, 35, false, 25671, 11699, 43, 8, 998, 0, 2, 3, "accepted"),
        (3, 35, true, 24296, 10324, 35, 8, 998, 0, 2, 3, "accepted"),
        (3, 172, false, 37203, 22233, 78, 8, 998, 0, 3, 4, "accepted"),
        (3, 172, true, 32185, 17215, 57, 8, 998, 0, 3, 4, "accepted"),
        (3, 93, false, 15091, 2117, 5, 8, 998, 0, 1, 2, "accepted"),
        (3, 93, true, 15091, 2117, 5, 8, 998, 0, 1, 2, "accepted"),
        (3, 14, false, 28829, 13859, 58, 8, 998, 0, 3, 4, "accepted"),
        (3, 14, true, 25430, 10460, 41, 8, 998, 0, 3, 4, "accepted"),
        (4, 83, false, 20735, 6763, 25, 8, 998, 0, 2, 3, "accepted"),
        (4, 83, true, 19927, 5955, 20, 8, 998, 0, 2, 3, "accepted"),
        (4, 220, false, 17841, 3869, 12, 8, 998, 0, 2, 3, "accepted"),
        (4, 220, true, 17685, 3713, 11, 8, 998, 0, 2, 3, "accepted"),
        (
            4, 357, false, 179429, 163461, 617, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 357, true, 107838, 91870, 327, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 494, false, 169976, 154008, 574, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 494, true, 102471, 86503, 305, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 631, false, 237111, 221143, 881, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 631, true, 130208, 114240, 436, 8, 998, 0, 4, 5, "accepted",
        ),
        (4, 768, false, 17466, 3494, 11, 8, 998, 0, 2, 3, "accepted"),
        (4, 768, true, 17310, 3338, 10, 8, 998, 0, 2, 3, "accepted"),
        (4, 905, false, 24059, 10087, 37, 8, 998, 0, 2, 3, "accepted"),
        (4, 905, true, 22684, 8712, 29, 8, 998, 0, 2, 3, "accepted"),
        (
            4, 1042, false, 70963, 55993, 198, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            4, 1042, true, 50958, 35988, 120, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            4, 1179, false, 392599, 376631, 1439, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 1179, true, 212892, 196924, 712, 8, 998, 0, 4, 5, "accepted",
        ),
        (4, 20, false, 16806, 2834, 8, 8, 998, 0, 2, 3, "accepted"),
        (4, 20, true, 16806, 2834, 8, 8, 998, 0, 2, 3, "accepted"),
        (
            4, 157, false, 111761, 95793, 412, 8, 998, 0, 4, 5, "accepted",
        ),
        (4, 157, true, 70949, 54981, 227, 8, 998, 0, 4, 5, "accepted"),
        (4, 294, false, 18356, 4384, 16, 8, 998, 0, 2, 3, "accepted"),
        (4, 294, true, 18044, 4072, 14, 8, 998, 0, 2, 3, "accepted"),
        (4, 431, false, 25671, 11699, 43, 8, 998, 0, 2, 3, "accepted"),
        (4, 431, true, 24296, 10324, 35, 8, 998, 0, 2, 3, "accepted"),
        (4, 568, false, 23249, 9277, 36, 8, 998, 0, 2, 3, "accepted"),
        (4, 568, true, 21693, 7721, 28, 8, 998, 0, 2, 3, "accepted"),
        (
            4, 705, false, 164000, 148032, 605, 8, 998, 0, 4, 5, "accepted",
        ),
        (4, 705, true, 96518, 80550, 315, 8, 998, 0, 4, 5, "accepted"),
        (
            4, 842, false, 292942, 276974, 1102, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 842, true, 149648, 133680, 510, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 979, false, 309555, 293587, 1169, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 979, true, 160529, 144561, 553, 8, 998, 0, 4, 5, "accepted",
        ),
        (4, 1116, false, 22812, 8840, 38, 8, 998, 0, 2, 3, "accepted"),
        (4, 1116, true, 21441, 7469, 30, 8, 998, 0, 2, 3, "accepted"),
        (
            4, 1253, false, 80927, 65957, 217, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            4, 1253, true, 60690, 45720, 133, 8, 998, 0, 3, 4, "accepted",
        ),
        (4, 94, false, 17841, 3869, 12, 8, 998, 0, 2, 3, "accepted"),
        (4, 94, true, 17685, 3713, 11, 8, 998, 0, 2, 3, "accepted"),
        (4, 231, false, 12998, 1022, 1, 8, 998, 0, 0, 1, "accepted"),
        (4, 231, true, 12998, 1022, 1, 8, 998, 0, 0, 1, "accepted"),
        (
            4, 368, false, 170117, 154149, 628, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 368, true, 101916, 85948, 336, 8, 998, 0, 4, 5, "accepted",
        ),
        (4, 505, false, 19539, 5567, 22, 8, 998, 0, 2, 3, "accepted"),
        (4, 505, true, 18903, 4931, 18, 8, 998, 0, 2, 3, "accepted"),
        (
            4, 642, false, 253735, 237767, 902, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            4, 642, true, 142561, 126593, 451, 8, 998, 0, 4, 5, "accepted",
        ),
        (5, 251, false, 25671, 11699, 43, 8, 998, 0, 2, 3, "accepted"),
        (5, 251, true, 24296, 10324, 35, 8, 998, 0, 2, 3, "accepted"),
        (5, 388, false, 37203, 22233, 78, 8, 998, 0, 3, 4, "accepted"),
        (5, 388, true, 32185, 17215, 57, 8, 998, 0, 3, 4, "accepted"),
        (5, 525, false, 14515, 1541, 2, 8, 998, 0, 1, 2, "accepted"),
        (5, 525, true, 14515, 1541, 2, 8, 998, 0, 1, 2, "accepted"),
        (5, 662, false, 25511, 10541, 46, 8, 998, 0, 3, 4, "accepted"),
        (5, 662, true, 23958, 8988, 37, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 799, false, 621389, 604423, 2355, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 799, true, 281551, 264585, 992, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 936, false, 652477, 635511, 2422, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 936, true, 300004, 283038, 1044, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 1073, false, 80927, 65957, 217, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 1073, true, 60690, 45720, 133, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 1210, false, 457428, 441460, 1470, 8, 998, 12, 4, 5, "accepted",
        ),
        (
            5, 1210, true, 240840, 224872, 722, 8, 998, 12, 4, 5, "accepted",
        ),
        (5, 1347, false, 14703, 1729, 3, 8, 998, 0, 1, 2, "accepted"),
        (5, 1347, true, 14703, 1729, 3, 8, 998, 0, 1, 2, "accepted"),
        (
            5, 1484, false, 66790, 51820, 232, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 1484, true, 49316, 34346, 146, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 1621, false, 34839, 19869, 89, 8, 998, 0, 3, 4, "accepted",
        ),
        (5, 1621, true, 29530, 14560, 61, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 1758, false, 48444, 33474, 146, 8, 998, 0, 3, 4, "accepted",
        ),
        (5, 1758, true, 37184, 22214, 91, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 1895, false, 73012, 58042, 211, 8, 998, 17, 3, 4, "accepted",
        ),
        (
            5, 1895, true, 52860, 37890, 127, 8, 998, 17, 3, 4, "accepted",
        ),
        (
            5, 2032, false, 42169, 27199, 96, 8, 998, 0, 3, 4, "accepted",
        ),
        (5, 2032, true, 34557, 19587, 65, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 2169, false, 40174, 25204, 107, 8, 998, 0, 3, 4, "accepted",
        ),
        (5, 2169, true, 33399, 18429, 73, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 2306, false, 1075553, 1058587, 3862, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 2306, true, 485101, 468135, 1635, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 2443, false, 74569, 59599, 255, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 2443, true, 55689, 40719, 163, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 2580, false, 324838, 308870, 1184, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            5, 2580, true, 168811, 152843, 562, 8, 998, 0, 4, 5, "accepted",
        ),
        (
            5, 2717, false, 30276, 15306, 61, 8, 998, 0, 3, 4, "accepted",
        ),
        (5, 2717, true, 26568, 11598, 43, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 2854, false, 179705, 163737, 528, 8, 998, 28, 4, 5, "accepted",
        ),
        (
            5, 2854, true, 113921, 97953, 283, 8, 998, 28, 4, 5, "accepted",
        ),
        (
            5, 2991, false, 954655, 937689, 3467, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 2991, true, 426988, 410022, 1461, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 3128, false, 1320164, 1303198, 4684, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 3128, true, 549798, 532832, 1833, 8, 998, 0, 5, 6, "accepted",
        ),
        (
            5, 3265, false, 30632, 15662, 69, 8, 998, 0, 3, 4, "accepted",
        ),
        (5, 3265, true, 26660, 11690, 48, 8, 998, 0, 3, 4, "accepted"),
        (
            5, 3402, false, 57505, 42535, 191, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            5, 3402, true, 41818, 26848, 114, 8, 998, 0, 3, 4, "accepted",
        ),
        (
            0, 0, false, 2657782, 2657782, 9331, 0, 0, 0, 0, 0, "rejected",
        ),
        (
            0, 0, true, 1113306, 1113306, 3739, 0, 0, 0, 0, 0, "rejected",
        ),
        (
            0,
            1,
            false,
            3000000,
            3000000,
            9259,
            0,
            0,
            0,
            0,
            0,
            "search_budget",
        ),
        (
            0, 1, true, 1285325, 1285325, 3739, 0, 0, 0, 0, 0, "rejected",
        ),
        (
            0, 2, false, 2591424, 2591424, 9331, 0, 0, 0, 0, 0, "rejected",
        ),
        (
            0, 2, true, 1080603, 1080603, 3739, 0, 0, 0, 0, 0, "rejected",
        ),
        (
            0, 3, false, 2621469, 2621469, 9331, 5, 0, 0, 0, 0, "rejected",
        ),
        (
            0, 3, true, 1070458, 1070458, 3739, 5, 0, 0, 0, 0, "rejected",
        ),
    ] {
        let mut w = World::with_strict_capacity(224, 512, 768).with_native_executable_edit_trace();
        w.load(Process::new(1, original.clone(), CREDIT)).unwrap();
        for (i, x) in table(canonical).into_iter().enumerate() {
            set(&mut w, 200 + i as i64, x);
        }
        for (i, v) in TRAIN.iter().enumerate() {
            for (j, x) in [v[0], v[1], v[2], target(n, k, *v)].into_iter().enumerate() {
                set(&mut w, 1000 + 4 * i as i64 + j as i64, x);
            }
        }
        let want = expected(canonical);
        let (
            mut steps,
            mut training,
            mut count,
            mut probes,
            mut outputs,
            mut errors,
            mut clones,
            mut patches,
            mut peak,
        ) = (
            0_u64,
            0_u64,
            0_usize,
            0_usize,
            0_usize,
            0_usize,
            0_usize,
            0_usize,
            w.occupied_units(),
        );
        let mut status = "search_budget";
        let mut selected = Vec::new();
        while steps < CREDIT
            && (status == "search_budget" || status == "accepted" && outputs < test.len())
        {
            let p = w.process(1).unwrap();
            let op = p.code.nodes[p.pc].clone();
            let before = p.code.nodes.len();
            assert!(w.step());
            steps += 1;
            assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
            assert_eq!(w.available_compute_pool(), 0);
            let p = w.process(1).unwrap();
            assert!(!p.stopped);
            let e = w.events().last().unwrap();
            assert!(!matches!(&e.kind, EventKind::Trapped(_)));
            if matches!(op, Op::CloneNode { .. }) {
                clones += 1;
                assert_eq!(p.code.nodes.len(), before + 1);
            }
            if matches!(op, Op::PatchNext { .. }) {
                patches += 1;
            }
            let request = match &e.kind {
                EventKind::CellWritten { key: 20, value } if *value >= 1096 && *value < 1128 => {
                    Some(((*value - 1096) / 4) as usize)
                }
                _ => None,
            };
            if let EventKind::CellWritten { key: 60, value } = &e.kind {
                if *value == -1 {
                    assert_eq!(count, want.len());
                    status = "rejected";
                    training = steps;
                } else {
                    assert_eq!(*value, 1);
                    let len = w.cell(10).unwrap() as usize;
                    let digits: Vec<_> =
                        (0..len).map(|i| w.cell(100 + i as i64).unwrap()).collect();
                    assert_eq!(digits, want[count]);
                    count += 1;
                }
            } else if matches!(&e.kind, EventKind::CellWritten { key: 61, value: 1 }) {
                status = "accepted";
                training = steps;
                let len = w.cell(10).unwrap() as usize;
                selected = (0..len)
                    .map(|i| w.cell(100 + i as i64).unwrap() as usize)
                    .collect();
                assert_eq!(probes, 8);
                assert!(TRAIN
                    .iter()
                    .chain(pool.iter())
                    .all(|v| evaluate(&selected, *v) == target(n, k, *v)));
                assert_eq!(clones, len);
                assert_eq!(patches, len + 1);
                assert_eq!(p.code.nodes.len(), initial + len);
                match p.code.nodes[335] {
                    Op::Const { next, .. } => {
                        assert_eq!(next, if len == 0 { 336 } else { initial })
                    }
                    _ => panic!("entry"),
                };
                for i in 0..len {
                    let edge = if i + 1 == len { 336 } else { initial + i + 1 };
                    let mut op = original[341 + selected[i]].clone();
                    match &mut op {
                        Op::Add { next, .. } | Op::Sub { next, .. } | Op::LessThan { next, .. } => {
                            *next = edge
                        }
                        _ => panic!("template"),
                    };
                    assert_eq!(p.code.nodes[initial + i], op);
                }
                for (j, key) in [50, 51, 52].into_iter().enumerate() {
                    set(&mut w, key, test[0][j]);
                }
                set(&mut w, 54, 0);
            } else if matches!(&e.kind, EventKind::CellWritten { key: 54, value: 1 }) {
                assert_eq!(status, "accepted");
                let v = w.cell(53).unwrap();
                assert_eq!(v, evaluate(&selected, test[outputs]));
                errors += usize::from(v != target(n, k, test[outputs]));
                outputs += 1;
                if outputs < test.len() {
                    for (j, key) in [50, 51, 52].into_iter().enumerate() {
                        set(&mut w, key, test[outputs][j]);
                    }
                    set(&mut w, 54, 0);
                }
            }
            if let Some(i) = request {
                assert!(i <= probes);
                if i == probes {
                    let v = pool[i];
                    for (j, x) in [v[0], v[1], v[2], target(n, k, v)].into_iter().enumerate() {
                        let key = 1096 + 4 * i as i64 + j as i64;
                        assert!(w.cell(key).is_none());
                        set(&mut w, key, x);
                    }
                    probes += 1;
                }
            }
            peak = peak.max(w.occupied_units());
            assert!(peak <= 768);
        }
        if status == "search_budget" {
            training = steps;
        } else if status == "accepted" && outputs < test.len() {
            status = "production_budget";
        }
        for (i, v) in pool.iter().take(probes).enumerate() {
            for (j, x) in [v[0], v[1], v[2], target(n, k, *v)].into_iter().enumerate() {
                assert_eq!(w.cell(1096 + 4 * i as i64 + j as i64), Some(x));
            }
        }
        assert_eq!(
            (steps, training, count, probes, outputs, errors, clones, patches, status),
            (
                want_steps,
                want_training,
                want_count,
                want_probes,
                want_outputs,
                want_errors,
                want_clones,
                want_patches,
                want_status
            )
        );
        assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
        assert_eq!(w.graph_count(), 0);
        let s = &mut stats[usize::from(canonical)];
        s[match status {
            "accepted" => usize::from(errors > 0),
            "rejected" => 2,
            _ => 3,
        }] += 1;
        s[4] += steps;
        s[5] += training;
        s[6] += count as u64;
        s[7] = s[7].max(peak as u64);
        s[8] += probes as u64;
        println!("R9B n={n} k={k} canonical={canonical} {status} steps={steps} training={training} count={count} probes={probes} outputs={outputs} errors={errors} selected={selected:?} peak={peak}");
    }
    println!(
        "R9B AGG [correct,wrong,rejected,budget,steps,training,candidates,peak,probes] {stats:?}"
    );
}
