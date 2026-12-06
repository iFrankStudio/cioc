//! C39-R5: on-demand sequential observation, retention and paid native resumption.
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

const CREDIT: u64 = 2_000_000;
fn actor(audit: usize) -> Vec<Op> {
    let mut code = vec![
        Op::Const {
            dst: 0,
            value: 3,
            next: 1,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 2,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 1000,
            next: 4,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 5,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 6,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 7,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 8,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 9,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 10,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 11,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 12,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 13,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 14,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 15,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 16,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 17,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 18,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 19,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 20,
        },
        Op::Branch {
            test: 3,
            nonzero: 21,
            zero: 31,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 22,
        },
        Op::Branch {
            test: 3,
            nonzero: 23,
            zero: 34,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 24,
        },
        Op::Branch {
            test: 3,
            nonzero: 25,
            zero: 37,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 26,
        },
        Op::Branch {
            test: 3,
            nonzero: 27,
            zero: 40,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 28,
        },
        Op::Branch {
            test: 3,
            nonzero: 29,
            zero: 43,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 30,
        },
        Op::Branch {
            test: 3,
            nonzero: 46,
            zero: 46,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 32,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 33,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 49,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 35,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 36,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 49,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 38,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 39,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 49,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 41,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 42,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 49,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 44,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 45,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 49,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 47,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 48,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 49,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 50,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 51,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 52,
        },
        Op::Branch {
            test: 3,
            nonzero: 53,
            zero: 63,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 54,
        },
        Op::Branch {
            test: 3,
            nonzero: 55,
            zero: 66,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 56,
        },
        Op::Branch {
            test: 3,
            nonzero: 57,
            zero: 69,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 58,
        },
        Op::Branch {
            test: 3,
            nonzero: 59,
            zero: 72,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 60,
        },
        Op::Branch {
            test: 3,
            nonzero: 61,
            zero: 75,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 62,
        },
        Op::Branch {
            test: 3,
            nonzero: 78,
            zero: 78,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 64,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 65,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 81,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 67,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 68,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 81,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 70,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 71,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 81,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 73,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 74,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 81,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 76,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 77,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 81,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 79,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 80,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 81,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 82,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 83,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 84,
        },
        Op::Branch {
            test: 3,
            nonzero: 85,
            zero: 95,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 86,
        },
        Op::Branch {
            test: 3,
            nonzero: 87,
            zero: 98,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 88,
        },
        Op::Branch {
            test: 3,
            nonzero: 89,
            zero: 101,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 90,
        },
        Op::Branch {
            test: 3,
            nonzero: 91,
            zero: 104,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 92,
        },
        Op::Branch {
            test: 3,
            nonzero: 93,
            zero: 107,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 94,
        },
        Op::Branch {
            test: 3,
            nonzero: 110,
            zero: 110,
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
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 113,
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
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 113,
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
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 113,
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
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 113,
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
            lhs: 0,
            rhs: 1,
            next: 113,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 111,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 112,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 113,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 115,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 116,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 117,
        },
        Op::Branch {
            test: 3,
            nonzero: 118,
            zero: 128,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 119,
        },
        Op::Branch {
            test: 3,
            nonzero: 120,
            zero: 131,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 121,
        },
        Op::Branch {
            test: 3,
            nonzero: 122,
            zero: 134,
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
            zero: 137,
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
            zero: 140,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 127,
        },
        Op::Branch {
            test: 3,
            nonzero: 143,
            zero: 143,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 129,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 130,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 132,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 133,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 135,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 136,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 138,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 139,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 141,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 142,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 144,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 145,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 25,
            next: 148,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 149,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 150,
        },
        Op::Branch {
            test: 3,
            nonzero: 151,
            zero: 161,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 152,
        },
        Op::Branch {
            test: 3,
            nonzero: 153,
            zero: 164,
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
            zero: 167,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 156,
        },
        Op::Branch {
            test: 3,
            nonzero: 157,
            zero: 170,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 158,
        },
        Op::Branch {
            test: 3,
            nonzero: 159,
            zero: 173,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 160,
        },
        Op::Branch {
            test: 3,
            nonzero: 176,
            zero: 176,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 162,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 163,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 165,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 166,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 168,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 169,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 171,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 172,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 174,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 175,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 177,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 178,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 179,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 180,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 181,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 182,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 183,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 184,
        },
        Op::Read {
            dst: 2,
            address: 1,
            next: 185,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 2,
            next: 186,
        },
        Op::Branch {
            test: 3,
            nonzero: 196,
            zero: 187,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 188,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 189,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 190,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 191,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 192,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 193,
        },
        Op::Const {
            dst: 1,
            value: 1096,
            next: 194,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 195,
        },
        Op::Branch {
            test: 3,
            nonzero: 6,
            zero: 287,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 221,
        },
        Op::Const {
            dst: 3,
            value: 25,
            next: 198,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 199,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 200,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 201,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 202,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Branch {
            test: 3,
            nonzero: 204,
            zero: 206,
        },
        Op::Const {
            dst: 3,
            value: 25,
            next: 205,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 207,
        },
        Op::Const {
            dst: 3,
            value: 25,
            next: 208,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 209,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 210,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 211,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 212,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 213,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 214,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 215,
        },
        Op::Branch {
            test: 3,
            nonzero: 216,
            zero: 218,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 217,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 219,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 220,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 221,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 222,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 223,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 224,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 225,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 226,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 227,
        },
        Op::Branch {
            test: 3,
            nonzero: 228,
            zero: 230,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 229,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 231,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 232,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 233,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 234,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 235,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 236,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 237,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 238,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 239,
        },
        Op::Branch {
            test: 3,
            nonzero: 240,
            zero: 242,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 241,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 243,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 244,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 245,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 246,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 247,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 248,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 249,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 250,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 251,
        },
        Op::Branch {
            test: 3,
            nonzero: 252,
            zero: 254,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 253,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 255,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 256,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 257,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 258,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 259,
        },
        Op::Const {
            dst: 1,
            value: 3,
            next: 260,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 261,
        },
        Op::Branch {
            test: 3,
            nonzero: 262,
            zero: 265,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 263,
        },
        Op::Sub {
            dst: 3,
            lhs: 0,
            rhs: 1,
            next: 264,
        },
        Op::Branch {
            test: 3,
            nonzero: 283,
            zero: 274,
        },
        Op::Const {
            dst: 0,
            value: 4,
            next: 266,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 267,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 268,
        },
        Op::Const {
            dst: 0,
            value: 113,
            next: 269,
        },
        Op::Const {
            dst: 2,
            value: 114,
            next: 270,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 271,
        },
        Op::Const {
            dst: 0,
            value: 196,
            next: 272,
        },
        Op::Const {
            dst: 2,
            value: 209,
            next: 273,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: 5,
            next: 275,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 276,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 277,
        },
        Op::Const {
            dst: 0,
            value: 146,
            next: 278,
        },
        Op::Const {
            dst: 2,
            value: 147,
            next: 279,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 280,
        },
        Op::Const {
            dst: 0,
            value: 196,
            next: 281,
        },
        Op::Const {
            dst: 2,
            value: 197,
            next: 282,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 3,
        },
        Op::Const {
            dst: 0,
            value: -1,
            next: 284,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 285,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 286,
        },
        Op::Halt,
        Op::Const {
            dst: 0,
            value: 16,
            next: 288,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 289,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 290,
        },
        Op::Const {
            dst: 2,
            value: 359,
            next: 291,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 292,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 293,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 294,
        },
        Op::Const {
            dst: 1,
            value: 0,
            next: 295,
        },
        Op::Add {
            dst: 0,
            lhs: 2,
            rhs: 1,
            next: 296,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 297,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 298,
        },
        Op::Const {
            dst: 2,
            value: 359,
            next: 299,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 300,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 301,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 302,
        },
        Op::Const {
            dst: 1,
            value: 0,
            next: 303,
        },
        Op::Add {
            dst: 0,
            lhs: 2,
            rhs: 1,
            next: 304,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 305,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 306,
        },
        Op::Const {
            dst: 2,
            value: 359,
            next: 307,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 308,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 309,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 310,
        },
        Op::Const {
            dst: 1,
            value: 0,
            next: 311,
        },
        Op::Add {
            dst: 0,
            lhs: 2,
            rhs: 1,
            next: 312,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 313,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 314,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 315,
        },
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 316,
        },
        Op::Branch {
            test: 3,
            nonzero: 317,
            zero: 338,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 318,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 319,
        },
        Op::Const {
            dst: 2,
            value: 359,
            next: 320,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 321,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 322,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 323,
        },
        Op::Const {
            dst: 1,
            value: 0,
            next: 324,
        },
        Op::Add {
            dst: 0,
            lhs: 2,
            rhs: 1,
            next: 325,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 326,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 327,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 328,
        },
        Op::Sub {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 329,
        },
        Op::Branch {
            test: 3,
            nonzero: 330,
            zero: 338,
        },
        Op::Const {
            dst: 3,
            value: 25,
            next: 331,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 332,
        },
        Op::Const {
            dst: 2,
            value: 359,
            next: 333,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 334,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 335,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 336,
        },
        Op::Const {
            dst: 1,
            value: 0,
            next: 337,
        },
        Op::Add {
            dst: 0,
            lhs: 2,
            rhs: 1,
            next: 338,
        },
        Op::Const {
            dst: 2,
            value: 179,
            next: 339,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 340,
        },
        Op::Const {
            dst: 0,
            value: 179,
            next: 341,
        },
        Op::Const {
            dst: 2,
            value: 354,
            next: 342,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 343,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 344,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 345,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 346,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 347,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 348,
        },
        Op::Const {
            dst: 3,
            value: 51,
            next: 349,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 350,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 351,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 352,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 353,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 16,
        },
        Op::Const {
            dst: 3,
            value: 53,
            next: 355,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 356,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 357,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 358,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 346,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 179,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 179,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 179,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 179,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 179,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 179,
        },
    ];
    assert_eq!(
        code[193],
        Op::Const {
            dst: 1,
            value: 1096,
            next: 194
        }
    );
    code[193] = Op::Const {
        dst: 1,
        value: 1096 + 4 * audit as i64,
        next: 194,
    };
    code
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
#[derive(Debug)]
struct Row {
    status: &'static str,
    steps: u64,
    training: u64,
    peak: usize,
    probes: usize,
    candidates: usize,
    probe_mismatches: usize,
    selected: Vec<usize>,
    outputs: usize,
    errors: usize,
    clones: usize,
    #[expect(dead_code, reason = "retained in frozen Debug evidence")]
    patches: usize,
}
fn trial(n: usize, k: usize, audit: usize, pool: &[[i64; 3]], test: &[[i64; 3]]) -> Row {
    let original = actor(audit);
    let initial = original.len();
    let mut w = World::with_strict_capacity(160, 512, 640).with_native_executable_edit_trace();
    w.load(Process::new(1, original.clone(), CREDIT)).unwrap();
    for (i, v) in TRAIN.iter().enumerate() {
        for (j, x) in [v[0], v[1], v[2], target(n, k, *v)].into_iter().enumerate() {
            set(&mut w, 1000 + 4 * i as i64 + j as i64, x);
        }
    }
    let (
        mut steps,
        mut training,
        mut peak,
        mut clones,
        mut patches,
        mut errors,
        mut outputs,
        mut candidates,
        mut revealed,
        mut probe_mismatches,
    ) = (
        0_u64,
        0_u64,
        w.occupied_units(),
        0_usize,
        0_usize,
        0_usize,
        0_usize,
        0_usize,
        0_usize,
        0_usize,
    );
    let mut selected = Vec::new();
    let mut status = "search_budget";
    let mut expansions = 0;
    while steps < CREDIT
        && (status == "search_budget" || status == "accepted" && outputs < test.len())
    {
        let p = w.process(1).unwrap();
        let pc = p.pc;
        let op = p.code.nodes[pc].clone();
        let before = p.code.nodes.len();
        if pc == 3 {
            candidates += 1;
        }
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
        if matches!(&e.kind,EventKind::CellWritten{key:29,value} if *value>3) {
            expansions += 1;
            assert_eq!(candidates, if expansions == 1 { 216 } else { 1512 });
        }
        if pc == 186 && p.pc == 196 && w.cell(20).unwrap_or(0) >= 1096 {
            probe_mismatches += 1;
        }
        // A paid guest Write to the sample pointer is the request. The environment
        // supplies one previously unseen observation, and never overwrites it.
        let request = match &e.kind {
            EventKind::CellWritten { key: 20, value }
                if *value >= 1096 && *value < 1096 + 4 * audit as i64 =>
            {
                Some(((*value - 1096) / 4) as usize)
            }
            _ => None,
        };
        if let EventKind::CellWritten { key: 60, value } = &e.kind {
            assert_eq!(training, 0);
            training = steps;
            assert!([1, -1].contains(value));
            status = if *value == 1 { "accepted" } else { "rejected" };
            if status == "accepted" {
                assert_eq!(revealed, audit);
                let len = w.cell(29).unwrap() as usize;
                assert!((3..=5).contains(&len));
                selected = (0..len)
                    .map(|i| w.cell(21 + i as i64).unwrap_or(0) as usize)
                    .collect();
                assert!(TRAIN
                    .iter()
                    .chain(pool.iter().take(revealed))
                    .all(|v| evaluate(&selected, *v) == target(n, k, *v)));
                assert_eq!(p.code.nodes.len(), initial + len);
                assert_eq!(clones, len);
                match p.code.nodes[16] {
                    Op::Const { next, .. } => assert_eq!(next, initial),
                    _ => panic!("entry"),
                };
                for i in 0..len {
                    let edge = if i + 1 == len { 179 } else { initial + i + 1 };
                    let mut expected = original[359 + selected[i]].clone();
                    match &mut expected {
                        Op::Add { next, .. } | Op::Sub { next, .. } | Op::LessThan { next, .. } => {
                            *next = edge
                        }
                        _ => panic!("template"),
                    };
                    assert_eq!(p.code.nodes[initial + i], expected);
                }
                for (j, key) in [50, 51, 52].into_iter().enumerate() {
                    set(&mut w, key, test[0][j]);
                }
                set(&mut w, 54, 0);
            } else {
                assert_eq!(candidates, 9288);
            }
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
            assert!(i <= revealed);
            if i == revealed {
                let v = pool[i];
                for (j, x) in [v[0], v[1], v[2], target(n, k, v)].into_iter().enumerate() {
                    let key = 1096 + 4 * i as i64 + j as i64;
                    assert!(w.cell(key).is_none());
                    set(&mut w, key, x);
                }
                revealed += 1;
            }
        }
        peak = peak.max(w.occupied_units());
        assert!(peak <= 640);
    }
    if status == "search_budget" {
        training = steps;
        assert_eq!(steps, CREDIT);
    } else {
        assert_eq!(
            patches,
            2 * expansions
                + if status == "accepted" {
                    selected.len() + 2
                } else {
                    0
                }
        );
    }
    if status == "accepted" && outputs != test.len() {
        assert_eq!(steps, CREDIT);
        status = "production_budget";
    }
    for (i, v) in pool.iter().take(revealed).enumerate() {
        for (j, x) in [v[0], v[1], v[2], target(n, k, *v)].into_iter().enumerate() {
            assert_eq!(w.cell(1096 + 4 * i as i64 + j as i64), Some(x));
        }
    }
    assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
    assert_eq!(w.graph_count(), 0);
    Row {
        status,
        steps,
        training,
        peak,
        probes: revealed,
        candidates,
        probe_mismatches,
        selected,
        outputs,
        errors,
        clones,
        patches,
    }
}
// R4 host oracle fixed before running native R5: (n,k,audit,recipe index,errors,scans,probes).
const EXPECTED: [(usize, usize, usize, i64, i64, usize, usize); 128] = [
    (3, 19, 0, 9, 0, 10, 0),
    (3, 19, 8, 9, 0, 10, 8),
    (3, 156, 0, 146, 0, 147, 0),
    (3, 156, 8, 146, 0, 147, 8),
    (3, 77, 0, 17, 0, 18, 0),
    (3, 77, 8, 17, 0, 18, 8),
    (3, 214, 0, 154, 0, 155, 0),
    (3, 214, 8, 154, 0, 155, 8),
    (3, 135, 0, 135, 0, 136, 0),
    (3, 135, 8, 135, 0, 136, 8),
    (3, 56, 0, 7, 0, 8, 0),
    (3, 56, 8, 7, 0, 8, 8),
    (3, 193, 0, 188, 0, 189, 0),
    (3, 193, 8, 188, 0, 189, 8),
    (3, 114, 0, 9, 0, 10, 0),
    (3, 114, 8, 9, 0, 10, 8),
    (3, 35, 0, 35, 0, 36, 0),
    (3, 35, 8, 35, 0, 36, 8),
    (3, 172, 0, 34, 0, 35, 0),
    (3, 172, 8, 34, 0, 35, 8),
    (3, 93, 0, 9, 0, 10, 0),
    (3, 93, 8, 9, 0, 10, 8),
    (3, 14, 0, 14, 0, 15, 0),
    (3, 14, 8, 14, 0, 15, 8),
    (4, 83, 0, 269, 0, 270, 0),
    (4, 83, 8, 269, 0, 270, 8),
    (4, 220, 0, 226, 0, 227, 0),
    (4, 220, 8, 226, 0, 227, 8),
    (4, 357, 0, 573, 0, 574, 0),
    (4, 357, 8, 573, 0, 574, 8),
    (4, 494, 0, 530, 0, 531, 0),
    (4, 494, 8, 530, 0, 531, 8),
    (4, 631, 0, 837, 0, 838, 0),
    (4, 631, 8, 837, 0, 838, 8),
    (4, 768, 0, 225, 0, 226, 0),
    (4, 768, 8, 225, 0, 226, 8),
    (4, 905, 0, 29, 0, 30, 0),
    (4, 905, 8, 29, 0, 30, 8),
    (4, 1042, 0, 154, 0, 155, 0),
    (4, 1042, 8, 154, 0, 155, 8),
    (4, 1179, 0, 1395, 0, 1396, 0),
    (4, 1179, 8, 1395, 0, 1396, 8),
    (4, 20, 0, 217, 0, 218, 0),
    (4, 20, 8, 217, 0, 218, 8),
    (4, 157, 0, 368, 0, 369, 0),
    (4, 157, 8, 368, 0, 369, 8),
    (4, 294, 0, 260, 0, 261, 0),
    (4, 294, 8, 260, 0, 261, 8),
    (4, 431, 0, 35, 0, 36, 0),
    (4, 431, 8, 35, 0, 36, 8),
    (4, 568, 0, 280, 0, 281, 0),
    (4, 568, 8, 280, 0, 281, 8),
    (4, 705, 0, 561, 0, 562, 0),
    (4, 705, 8, 561, 0, 562, 8),
    (4, 842, 0, 1058, 0, 1059, 0),
    (4, 842, 8, 1058, 0, 1059, 8),
    (4, 979, 0, 1125, 0, 1126, 0),
    (4, 979, 8, 1125, 0, 1126, 8),
    (4, 1116, 0, 282, 0, 283, 0),
    (4, 1116, 8, 282, 0, 283, 8),
    (4, 1253, 0, 173, 0, 174, 0),
    (4, 1253, 8, 173, 0, 174, 8),
    (4, 94, 0, 226, 0, 227, 0),
    (4, 94, 8, 226, 0, 227, 8),
    (4, 231, 0, 223, 0, 224, 0),
    (4, 231, 8, 223, 0, 224, 8),
    (4, 368, 0, 584, 0, 585, 0),
    (4, 368, 8, 584, 0, 585, 8),
    (4, 505, 0, 266, 0, 267, 0),
    (4, 505, 8, 266, 0, 267, 8),
    (4, 642, 0, 858, 0, 859, 0),
    (4, 642, 8, 858, 0, 859, 8),
    (5, 251, 0, 35, 0, 36, 0),
    (5, 251, 8, 35, 0, 36, 8),
    (5, 388, 0, 34, 0, 35, 0),
    (5, 388, 8, 34, 0, 35, 8),
    (5, 525, 0, 1, 0, 2, 0),
    (5, 525, 8, 1, 0, 2, 8),
    (5, 662, 0, 2, 0, 3, 0),
    (5, 662, 8, 2, 0, 3, 8),
    (5, 799, 0, 2311, 0, 2312, 0),
    (5, 799, 8, 2311, 0, 2312, 8),
    (5, 936, 0, 2378, 0, 2379, 0),
    (5, 936, 8, 2378, 0, 2379, 8),
    (5, 1073, 0, 173, 0, 174, 0),
    (5, 1073, 8, 173, 0, 174, 8),
    (5, 1210, 0, 1426, 12, 1427, 0),
    (5, 1210, 8, 1426, 12, 1427, 8),
    (5, 1347, 0, 7, 0, 8, 0),
    (5, 1347, 8, 7, 0, 8, 8),
    (5, 1484, 0, 188, 0, 189, 0),
    (5, 1484, 8, 188, 0, 189, 8),
    (5, 1621, 0, 45, 0, 46, 0),
    (5, 1621, 8, 45, 0, 46, 8),
    (5, 1758, 0, 102, 0, 103, 0),
    (5, 1758, 8, 102, 0, 103, 8),
    (5, 1895, 0, 167, 17, 168, 0),
    (5, 1895, 8, 167, 17, 168, 8),
    (5, 2032, 0, 52, 0, 53, 0),
    (5, 2032, 8, 52, 0, 53, 8),
    (5, 2169, 0, 63, 0, 64, 0),
    (5, 2169, 8, 63, 0, 64, 8),
    (5, 2306, 0, 3818, 0, 3819, 0),
    (5, 2306, 8, 3818, 0, 3819, 8),
    (5, 2443, 0, 211, 0, 212, 0),
    (5, 2443, 8, 211, 0, 212, 8),
    (5, 2580, 0, 1140, 0, 1141, 0),
    (5, 2580, 8, 1140, 0, 1141, 8),
    (5, 2717, 0, 17, 0, 18, 0),
    (5, 2717, 8, 17, 0, 18, 8),
    (5, 2854, 0, 484, 28, 485, 0),
    (5, 2854, 8, 484, 28, 485, 8),
    (5, 2991, 0, 3423, 0, 3424, 0),
    (5, 2991, 8, 3423, 0, 3424, 8),
    (5, 3128, 0, 752, 57, 753, 0),
    (5, 3128, 8, 4640, 0, 4641, 8),
    (5, 3265, 0, 25, 0, 26, 0),
    (5, 3265, 8, 25, 0, 26, 8),
    (5, 3402, 0, 147, 0, 148, 0),
    (5, 3402, 8, 147, 0, 148, 8),
    (0, 0, 0, -1, -1, 9288, 0),
    (0, 0, 8, -1, -1, 9288, 0),
    (0, 1, 0, -1, -1, 9288, 0),
    (0, 1, 8, -1, -1, 9288, 0),
    (0, 2, 0, -1, -1, 9288, 0),
    (0, 2, 8, -1, -1, 9288, 0),
    (0, 3, 0, 0, 190, 1, 0),
    (0, 3, 8, -1, -1, 9288, 5),
];
#[test]
fn c39_r5_native_retained_probes() {
    let raw = grid(-8, 8);
    let test = grid(-9, 9);
    assert_eq!((raw.len(), test.len()), (725, 998));
    let pool: Vec<_> = (0..8).map(|i| raw[(i * 137 + 17) % raw.len()]).collect();
    let mut stats = [[0_u64; 9]; 2];
    for (n, k, audit, picked, expected_errors, scans, probes) in EXPECTED {
        let r = trial(n, k, audit, &pool, &test);
        let s = &mut stats[usize::from(audit > 0)];
        s[4] += r.steps;
        s[5] += r.training;
        s[6] += r.probes as u64;
        s[7] += r.probe_mismatches as u64;
        s[8] = s[8].max(r.peak as u64);
        match r.status {
            "accepted" => {
                assert!(picked >= 0);
                assert_eq!(r.candidates, scans);
                assert_eq!(r.probes, probes);
                let len = r.selected.len();
                let idx = r.selected.iter().fold(0, |a, d| a * 6 + d)
                    + if len == 3 {
                        0
                    } else if len == 4 {
                        216
                    } else {
                        1512
                    };
                assert_eq!(idx as i64, picked);
                assert_eq!(r.errors as i64, expected_errors);
                assert_eq!(r.outputs, test.len());
                assert_eq!(r.clones, len);
                s[usize::from(r.errors > 0)] += 1;
            }
            "rejected" => {
                assert_eq!(picked, -1);
                assert_eq!(r.candidates, scans);
                assert_eq!(r.probes, probes);
                assert_eq!(r.clones, 0);
                s[2] += 1;
            }
            "search_budget" | "production_budget" => {
                assert_eq!(r.steps, CREDIT);
                s[3] += 1;
            }
            _ => panic!("status"),
        }
        println!("R5 n={n} k={k} audit={audit} {r:?}");
    }
    println!("R5 AGG [correct,wrong,reject,budget,steps,training,probes,probe_mismatches,peak] {stats:?}");
    assert_eq!(
        stats
            .iter()
            .map(|s| s[..4].iter().sum::<u64>())
            .collect::<Vec<_>>(),
        vec![64, 64]
    );
}
