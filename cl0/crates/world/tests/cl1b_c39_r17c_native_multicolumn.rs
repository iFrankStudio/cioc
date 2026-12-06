//! C39-R17c multi-column witness with persistent strategy mode.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 150_000;
fn actor() -> Vec<Op> {
    vec![
        Op::Const {
            dst: 0,
            value: -4,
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
            next: 346,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 4,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 5,
        },
        Op::Branch {
            test: 0,
            nonzero: 322,
            zero: 226,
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
            dst: 0,
            value: 70,
            next: 10,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 11,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 12,
        },
        Op::Const {
            dst: 3,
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
            dst: 0,
            value: 80,
            next: 17,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 18,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 19,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 20,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 21,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 22,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 23,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 24,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 25,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 26,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 42,
        },
        Op::Const {
            dst: 0,
            value: 100,
            next: 28,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 29,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 30,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 35,
        },
        Op::Const {
            dst: 0,
            value: 110,
            next: 32,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 33,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 34,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 35,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 36,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 37,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 38,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 39,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 40,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 41,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 42,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 43,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 44,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 45,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 46,
        },
        Op::Read {
            dst: 0,
            address: 0,
            next: 47,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 48,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 49,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 50,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 51,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 52,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 53,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 54,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 55,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 56,
        },
        Op::Sub {
            dst: 2,
            lhs: 0,
            rhs: 1,
            next: 57,
        },
        Op::Branch {
            test: 2,
            nonzero: 58,
            zero: 137,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 59,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 60,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 61,
        },
        Op::Read {
            dst: 0,
            address: 0,
            next: 62,
        },
        Op::Const {
            dst: 3,
            value: 27,
            next: 63,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 64,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 65,
        },
        Op::LessThan {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 66,
        },
        Op::Branch {
            test: 1,
            nonzero: 72,
            zero: 67,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 68,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 69,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 70,
        },
        Op::Sub {
            dst: 2,
            lhs: 0,
            rhs: 1,
            next: 71,
        },
        Op::Branch {
            test: 2,
            nonzero: 72,
            zero: 108,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 73,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 74,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 75,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 76,
        },
        Op::Const {
            dst: 3,
            value: 27,
            next: 77,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 78,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 79,
        },
        Op::Branch {
            test: 3,
            nonzero: 80,
            zero: 90,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 81,
        },
        Op::Branch {
            test: 3,
            nonzero: 82,
            zero: 91,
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
            zero: 92,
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
            zero: 95,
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
            zero: 98,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 89,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 99,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 100,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 100,
        },
        Op::Const {
            dst: 3,
            value: 51,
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
            rhs: 2,
            next: 100,
        },
        Op::Const {
            dst: 3,
            value: 51,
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
            rhs: 2,
            next: 100,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 100,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 100,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 101,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 102,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 103,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 104,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 105,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 106,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 107,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 52,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 109,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 110,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 111,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 112,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 113,
        },
        Op::Const {
            dst: 3,
            value: 27,
            next: 114,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 115,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 116,
        },
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 117,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 118,
        },
        Op::Const {
            dst: 3,
            value: 28,
            next: 119,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 120,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 121,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 122,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 123,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 124,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 125,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 126,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 127,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 128,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 129,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 130,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 131,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 132,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 133,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 134,
        },
        Op::Const {
            dst: 0,
            value: 2,
            next: 135,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 136,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 52,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 138,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 139,
        },
        Op::Branch {
            test: 0,
            nonzero: 140,
            zero: 213,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 141,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 142,
        },
        Op::Branch {
            test: 0,
            nonzero: 143,
            zero: 145,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 144,
        },
        Op::Branch {
            test: 0,
            nonzero: 175,
            zero: 158,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 34,
            next: 147,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 148,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 149,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 150,
        },
        Op::Const {
            dst: 3,
            value: 28,
            next: 151,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 152,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 153,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 154,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 155,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 156,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 157,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 182,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 159,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 160,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 161,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 162,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 163,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 164,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 165,
        },
        Op::Sub {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 166,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 167,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 168,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 169,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 170,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 171,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 172,
        },
        Op::Const {
            dst: 0,
            value: 3,
            next: 173,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 174,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 52,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 176,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 177,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 178,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 179,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 180,
        },
        Op::Const {
            dst: 3,
            value: 34,
            next: 181,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 182,
        },
        Op::Const {
            dst: 3,
            value: 34,
            next: 183,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 184,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 185,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 186,
        },
        Op::Write {
            address: 1,
            value: 0,
            next: 187,
        },
        Op::Const {
            dst: 3,
            value: 28,
            next: 188,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 189,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 190,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 191,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 192,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 193,
        },
        Op::Write {
            address: 1,
            value: 0,
            next: 194,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 195,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 196,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 197,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 198,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 199,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 200,
        },
        Op::Write {
            address: 1,
            value: 0,
            next: 201,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 202,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 29,
            next: 204,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 205,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 206,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 207,
        },
        Op::Write {
            address: 1,
            value: 0,
            next: 208,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 209,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 210,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 211,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 212,
        },
        Op::Branch {
            test: 0,
            nonzero: 226,
            zero: 13,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 214,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 215,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 216,
        },
        Op::Sub {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 217,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 218,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 219,
        },
        Op::Branch {
            test: 1,
            nonzero: 222,
            zero: 220,
        },
        Op::Const {
            dst: 3,
            value: 40,
            next: 221,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 31,
        },
        Op::Const {
            dst: 3,
            value: 40,
            next: 223,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 224,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 225,
        },
        Op::Branch {
            test: 0,
            nonzero: 314,
            zero: 328,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 227,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 228,
        },
        Op::Const {
            dst: 1,
            value: 5,
            next: 229,
        },
        Op::Sub {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 230,
        },
        Op::Branch {
            test: 1,
            nonzero: 231,
            zero: 318,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 373,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 233,
        },
        Op::Read {
            dst: 0,
            address: 0,
            next: 234,
        },
        Op::Branch {
            test: 0,
            nonzero: 235,
            zero: 308,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 236,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 237,
        },
        Op::Branch {
            test: 0,
            nonzero: 325,
            zero: 27,
        },
        Op::Const {
            dst: 3,
            value: 70,
            next: 239,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 240,
        },
        Op::Branch {
            test: 0,
            nonzero: 241,
            zero: 246,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 242,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 243,
        },
        Op::Const {
            dst: 3,
            value: 71,
            next: 244,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 245,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 256,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 247,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 248,
        },
        Op::Const {
            dst: 3,
            value: 71,
            next: 249,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 250,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 251,
        },
        Op::Branch {
            test: 0,
            nonzero: 252,
            zero: 254,
        },
        Op::Const {
            dst: 3,
            value: 72,
            next: 253,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 256,
        },
        Op::Const {
            dst: 3,
            value: 73,
            next: 255,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 256,
        },
        Op::Const {
            dst: 3,
            value: 40,
            next: 257,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 258,
        },
        Op::Const {
            dst: 3,
            value: 80,
            next: 259,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 260,
        },
        Op::Branch {
            test: 0,
            nonzero: 261,
            zero: 266,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 262,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 263,
        },
        Op::Const {
            dst: 3,
            value: 81,
            next: 264,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 265,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 276,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 267,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 268,
        },
        Op::Const {
            dst: 3,
            value: 81,
            next: 269,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 270,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 271,
        },
        Op::Branch {
            test: 0,
            nonzero: 272,
            zero: 274,
        },
        Op::Const {
            dst: 3,
            value: 82,
            next: 273,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 276,
        },
        Op::Const {
            dst: 3,
            value: 83,
            next: 275,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 276,
        },
        Op::Const {
            dst: 3,
            value: 40,
            next: 277,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 278,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 279,
        },
        Op::Branch {
            test: 0,
            nonzero: 314,
            zero: 280,
        },
        Op::Const {
            dst: 3,
            value: 70,
            next: 281,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 282,
        },
        Op::Const {
            dst: 3,
            value: 80,
            next: 283,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 284,
        },
        Op::Sub {
            dst: 2,
            lhs: 0,
            rhs: 1,
            next: 285,
        },
        Op::Branch {
            test: 2,
            nonzero: 308,
            zero: 286,
        },
        Op::Branch {
            test: 0,
            nonzero: 318,
            zero: 287,
        },
        Op::Const {
            dst: 0,
            value: 5,
            next: 288,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 289,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 290,
        },
        Op::Const {
            dst: 3,
            value: 71,
            next: 291,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 292,
        },
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 293,
        },
        Op::Branch {
            test: 3,
            nonzero: 294,
            zero: 298,
        },
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 0,
            next: 295,
        },
        Op::Branch {
            test: 3,
            nonzero: 296,
            zero: 298,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 297,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 298,
        },
        Op::Const {
            dst: 3,
            value: 81,
            next: 299,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 300,
        },
        Op::LessThan {
            dst: 3,
            lhs: 1,
            rhs: 2,
            next: 301,
        },
        Op::Branch {
            test: 3,
            nonzero: 302,
            zero: 306,
        },
        Op::LessThan {
            dst: 3,
            lhs: 2,
            rhs: 0,
            next: 303,
        },
        Op::Branch {
            test: 3,
            nonzero: 304,
            zero: 306,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 305,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 306,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 307,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 226,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 309,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 310,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 311,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 312,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 313,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 226,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 315,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 316,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 317,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 321,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 379,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 320,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 321,
        },
        Op::Halt,
        Op::Const {
            dst: 1,
            value: 1,
            next: 323,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 324,
        },
        Op::Branch {
            test: 0,
            nonzero: 226,
            zero: 6,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 326,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 327,
        },
        Op::Branch {
            test: 0,
            nonzero: 27,
            zero: 238,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 329,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 330,
        },
        Op::Branch {
            test: 0,
            nonzero: 331,
            zero: 308,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 332,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 333,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 334,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 335,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 336,
        },
        Op::Branch {
            test: 0,
            nonzero: 308,
            zero: 337,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 338,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 339,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 340,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 341,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 342,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 343,
        },
        Op::Const {
            dst: 1,
            value: 5,
            next: 344,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 345,
        },
        Op::Branch {
            test: 0,
            nonzero: 6,
            zero: 318,
        },
        Op::Const {
            dst: 0,
            value: 1000,
            next: 347,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 348,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 349,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 350,
        },
        Op::Const {
            dst: 3,
            value: 56,
            next: 351,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 352,
        },
        Op::Const {
            dst: 3,
            value: 53,
            next: 353,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 354,
        },
        Op::Const {
            dst: 1,
            value: 3,
            next: 355,
        },
        Op::Sub {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 356,
        },
        Op::Branch {
            test: 1,
            nonzero: 358,
            zero: 357,
        },
        Op::Const {
            dst: 0,
            value: 2,
            next: 358,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 359,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 360,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 361,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 362,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 363,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 364,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 365,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 366,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 367,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 368,
        },
        Op::Const {
            dst: 3,
            value: 51,
            next: 369,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 370,
        },
        Op::Const {
            dst: 0,
            value: -4,
            next: 371,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 372,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 3,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 374,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 375,
        },
        Op::Const {
            dst: 2,
            value: 6,
            next: 376,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 377,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 378,
        },
        Op::Read {
            dst: 0,
            address: 0,
            next: 234,
        },
        Op::Const {
            dst: 3,
            value: 56,
            next: 380,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 381,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 382,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 383,
        },
        Op::Const {
            dst: 3,
            value: 56,
            next: 384,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 385,
        },
        Op::Const {
            dst: 1,
            value: 16,
            next: 386,
        },
        Op::Sub {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 387,
        },
        Op::Branch {
            test: 1,
            nonzero: 388,
            zero: 409,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 389,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 390,
        },
        Op::Const {
            dst: 1,
            value: 11,
            next: 391,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 392,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 393,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 394,
        },
        Op::Const {
            dst: 3,
            value: 53,
            next: 395,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 396,
        },
        Op::Const {
            dst: 1,
            value: 3,
            next: 397,
        },
        Op::Sub {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 398,
        },
        Op::Branch {
            test: 1,
            nonzero: 399,
            zero: 401,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 400,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 360,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 402,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 403,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 404,
        },
        Op::Sub {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 405,
        },
        Op::Branch {
            test: 1,
            nonzero: 406,
            zero: 360,
        },
        Op::Const {
            dst: 0,
            value: 2,
            next: 407,
        },
        Op::Const {
            dst: 3,
            value: 52,
            next: 408,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 360,
        },
        Op::Const {
            dst: 0,
            value: 99,
            next: 319,
        },
    ]
}
fn eval(p: &[i64], mut a: i64, x: i64, y: i64) -> i64 {
    for d in p {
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
fn set(w: &mut World, key: i64, value: i64) {
    w.intervene(Intervention::SetCell { key, value }).unwrap();
}
#[test]
fn c39_r17c_native_multicolumn() {
    let pairs: Vec<(Vec<i64>, Vec<i64>)> = vec![
        (vec![0, 4, 2, 4], vec![0, 4, 2, 4]),
        (vec![1, 3, 5, 3], vec![1, 3, 5, 5]),
        (vec![2, 3, 2, 2], vec![4, 1, 3, 2]),
        (vec![3, 2, 5, 1], vec![5, 2, 1, 1]),
        (vec![4, 2, 2, 0], vec![4, 2, 2, 0]),
        (vec![5, 1, 4, 5], vec![5, 1, 4, 1]),
        (vec![0, 0, 1, 1, 4], vec![0, 2, 4, 0, 4]),
        (vec![0, 1, 0, 4, 3], vec![0, 3, 4, 4, 3]),
        (vec![0, 2, 0, 1, 2], vec![0, 2, 0, 1, 2]),
        (vec![0, 2, 5, 4, 1], vec![0, 2, 5, 4, 3]),
        (vec![0, 3, 5, 1, 0], vec![1, 1, 0, 4, 0]),
        (vec![0, 4, 4, 3, 5], vec![1, 2, 1, 1, 5]),
        (vec![0, 5, 4, 0, 4], vec![0, 5, 4, 0, 4]),
        (vec![1, 0, 3, 3, 3], vec![1, 0, 3, 3, 5]),
        (vec![1, 1, 3, 0, 2], vec![1, 5, 3, 1, 2]),
        (vec![1, 2, 2, 3, 1], vec![2, 0, 3, 5, 1]),
        (vec![1, 3, 2, 0, 0], vec![1, 3, 2, 0, 0]),
        (vec![1, 4, 1, 2, 5], vec![1, 4, 1, 2, 1]),
        (vec![1, 5, 0, 5, 4], vec![2, 3, 5, 4, 4]),
        (vec![2, 0, 0, 2, 3], vec![2, 5, 0, 2, 3]),
        (vec![2, 0, 5, 5, 2], vec![2, 0, 5, 5, 2]),
        (vec![2, 1, 5, 2, 1], vec![2, 1, 5, 2, 3]),
        (vec![2, 2, 4, 5, 0], vec![3, 2, 2, 2, 0]),
        (vec![2, 3, 4, 1, 5], vec![3, 3, 2, 5, 5]),
        (vec![2, 4, 3, 4, 4], vec![2, 4, 3, 4, 4]),
        (vec![2, 5, 3, 1, 3], vec![2, 5, 3, 1, 5]),
        (vec![3, 0, 2, 4, 2], vec![4, 0, 4, 5, 2]),
        (vec![3, 1, 2, 1, 1], vec![4, 1, 5, 3, 1]),
        (vec![3, 2, 1, 4, 0], vec![3, 2, 1, 4, 0]),
        (vec![3, 3, 1, 0, 5], vec![3, 3, 1, 0, 1]),
        (vec![3, 4, 0, 3, 4], vec![4, 5, 1, 2, 4]),
        (vec![3, 5, 0, 0, 3], vec![5, 0, 2, 0, 3]),
        (vec![3, 5, 5, 3, 2], vec![3, 5, 5, 3, 2]),
        (vec![4, 0, 5, 0, 1], vec![4, 0, 5, 0, 3]),
        (vec![4, 1, 4, 3, 0], vec![5, 3, 4, 0, 0]),
        (vec![4, 2, 3, 5, 5], vec![5, 4, 4, 3, 5]),
        (vec![4, 3, 3, 2, 4], vec![4, 3, 3, 2, 4]),
        (vec![4, 4, 2, 5, 3], vec![4, 4, 2, 5, 5]),
        (vec![4, 5, 2, 2, 2], vec![0, 5, 2, 1]),
        (vec![5, 0, 1, 5, 1], vec![2, 0, 0, 0]),
        (vec![5, 1, 1, 2, 0], vec![5, 1, 1, 2, 0]),
        (vec![5, 2, 0, 4, 5], vec![5, 2, 0, 4, 1]),
        (vec![5, 3, 0, 1, 4], vec![5, 1, 5, 3]),
        (vec![5, 3, 5, 4, 3], vec![0, 0, 2, 3, 2]),
        (vec![5, 4, 5, 1, 2], vec![5, 4, 5, 1, 2]),
        (vec![5, 5, 4, 4, 1], vec![5, 5, 4, 4, 3]),
        (vec![2, 5, 5], vec![0, 3, 4, 2, 5]),
        (vec![0, 2, 2, 4], vec![0, 4, 5, 0, 4]),
        (vec![1, 1, 5, 3], vec![1, 1, 5, 3]),
        (vec![2, 1, 2, 2], vec![2, 1, 2, 4]),
        (vec![3, 0, 5, 1], vec![1, 2, 1, 0, 1]),
        (vec![4, 0, 2, 0], vec![1, 3, 1, 4, 0]),
        (vec![4, 5, 4, 5], vec![4, 5, 4, 5]),
        (vec![5, 5, 1, 4], vec![5, 5, 1, 0]),
        (vec![0, 0, 4, 4, 3], vec![2, 0, 3, 3, 3]),
        (vec![0, 1, 4, 1, 2], vec![2, 1, 4, 1, 2]),
        (vec![0, 2, 3, 4, 1], vec![0, 2, 3, 4, 1]),
        (vec![0, 3, 3, 1, 0], vec![0, 3, 3, 1, 2]),
        (vec![0, 4, 2, 3, 5], vec![2, 5, 0, 0, 5]),
        (vec![0, 5, 2, 0, 4], vec![3, 0, 0, 4, 4]),
        (vec![1, 0, 1, 3, 3], vec![1, 0, 1, 3, 3]),
        (vec![1, 1, 1, 0, 2], vec![1, 1, 1, 0, 4]),
        (vec![1, 2, 0, 3, 1], vec![3, 3, 2, 4, 1]),
        (vec![1, 3, 0, 0, 0], vec![3, 4, 3, 2, 0]),
        (vec![1, 3, 5, 2, 5], vec![1, 3, 5, 2, 5]),
        (vec![1, 4, 4, 5, 4], vec![1, 4, 4, 5, 0]),
        (vec![1, 5, 4, 2, 3], vec![4, 1, 5, 1, 3]),
        (vec![2, 0, 3, 5, 2], vec![4, 2, 5, 5, 2]),
        (vec![2, 1, 3, 2, 1], vec![2, 1, 3, 2, 1]),
        (vec![2, 2, 2, 5, 0], vec![2, 2, 2, 5, 2]),
        (vec![2, 3, 2, 1, 5], vec![5, 0, 1, 4, 5]),
        (vec![2, 4, 1, 4, 4], vec![5, 1, 2, 2, 4]),
        (vec![2, 5, 1, 1, 3], vec![2, 5, 1, 1, 3]),
        (vec![3, 0, 0, 4, 2], vec![3, 0, 0, 4, 4]),
        (vec![3, 1, 0, 1, 1], vec![5, 4, 4, 2, 1]),
        (vec![3, 1, 5, 4, 0], vec![5, 5, 5, 0, 0]),
        (vec![3, 2, 5, 0, 5], vec![3, 2, 5, 0, 5]),
        (vec![3, 3, 4, 3, 4], vec![3, 3, 4, 3, 0]),
        (vec![3, 4, 4, 0, 3], vec![1, 5, 4, 2]),
        (vec![3, 5, 3, 3, 2], vec![3, 0, 2, 1]),
        (vec![4, 0, 3, 0, 1], vec![4, 0, 3, 0, 1]),
        (vec![4, 1, 2, 3, 0], vec![4, 1, 2, 3, 2]),
        (vec![4, 2, 1, 5, 5], vec![0, 0, 2, 1, 4]),
        (vec![4, 3, 1, 2, 4], vec![0, 1, 2, 5, 3]),
        (vec![4, 4, 0, 5, 3], vec![4, 4, 0, 5, 3]),
        (vec![4, 5, 0, 2, 2], vec![4, 5, 0, 2, 4]),
        (vec![4, 5, 5, 5, 1], vec![0, 4, 4, 5, 0]),
        (vec![5, 0, 5, 2, 0], vec![0, 5, 5, 2, 5]),
        (vec![5, 1, 4, 4, 5], vec![5, 1, 4, 4, 5]),
        (vec![5, 2, 4, 1, 4], vec![5, 2, 4, 1, 0]),
        (vec![5, 3, 3, 4, 3], vec![1, 3, 1, 2, 2]),
        (vec![5, 4, 3, 1, 2], vec![1, 4, 2, 0, 1]),
        (vec![5, 5, 2, 4, 1], vec![5, 5, 2, 4, 1]),
        (vec![0, 5, 5], vec![0, 5, 1]),
        (vec![0, 0, 2, 4], vec![2, 1, 3, 5, 4]),
        (vec![0, 5, 5, 3], vec![2, 2, 4, 3, 3]),
    ];
    let mut stats = [[0_u64; 8]; 4];
    for (i, (left, right)) in pairs.iter().enumerate() {
        for scenario in 0..3 {
            let cols: Vec<_> = (0..16)
                .map(|j| {
                    let k = (j * 17 + scenario * 23 + 11) % 81;
                    let x = (k / 9) as i64 - 4;
                    let y = (k % 9) as i64 - 4;
                    let mask = if scenario == 0 {
                        511
                    } else if scenario == 1 {
                        511 ^ ((i * 97 + j * 71 + 13) % 512)
                    } else if j < 4 {
                        0
                    } else {
                        1 << ((i * 7 + j * 3) % 9)
                    };
                    (x, y, mask)
                })
                .collect();
            let mut expected = (16_usize, 99_i64);
            'outer: for (j, (x, y, mask)) in cols.iter().copied().enumerate() {
                for a in -4_i64..=4 {
                    if mask & (1_usize << (a + 4)) != 0
                        && eval(left, a, x, y) != eval(right, a, x, y)
                    {
                        expected = (j, a);
                        break 'outer;
                    }
                }
            }
            for mode in 0..4 {
                let mut w = World::with_strict_capacity(256, 512, 768);
                w.load(Process::new(1, actor(), CREDIT)).unwrap();
                set(&mut w, 99, left.len() as i64);
                set(&mut w, 109, right.len() as i64);
                set(&mut w, 53, mode as i64);
                for (k, d) in left.iter().enumerate() {
                    set(&mut w, 100 + k as i64, *d);
                }
                for (k, d) in right.iter().enumerate() {
                    set(&mut w, 110 + k as i64, *d);
                }
                for (j, (x, y, mask)) in cols.iter().copied().enumerate() {
                    let b = 1000 + 11 * j as i64;
                    set(&mut w, b, x);
                    set(&mut w, b + 1, y);
                    for k in 0..9 {
                        set(&mut w, b + 2 + k as i64, i64::from(mask & (1 << k) != 0));
                    }
                }
                let (mut steps, mut peak, mut profiles) = (0_u64, w.occupied_units(), 0_u64);
                loop {
                    assert!(steps < CREDIT);
                    assert!(w.step());
                    steps += 1;
                    assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
                    peak = peak.max(w.occupied_units());
                    let e = w.events().last().unwrap();
                    assert!(!matches!(&e.kind, EventKind::Trapped(_)));
                    if let EventKind::CellWritten { key, value } = &e.kind {
                        if *key == 83 {
                            profiles += 1;
                            let (x, y, _) = cols[w.cell(56).unwrap() as usize];
                            for (base, p) in [(70, left), (80, right)] {
                                let lin = w.cell(base).unwrap();
                                let b = w.cell(base + 1).unwrap();
                                let lo = w.cell(base + 2).unwrap();
                                let hi = w.cell(base + 3).unwrap();
                                assert!([0, 1].contains(&lin));
                                for a in -4..=4 {
                                    assert_eq!(
                                        if lin == 1 {
                                            a + b
                                        } else if a < b {
                                            lo
                                        } else {
                                            hi
                                        },
                                        eval(p, a, x, y)
                                    );
                                }
                            }
                        }
                        if *key == 60 {
                            assert_eq!(
                                (w.cell(56).unwrap() as usize, *value),
                                expected,
                                "i={i} scenario={scenario} mode={mode}"
                            );
                            break;
                        }
                    }
                }
                assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
                let s = &mut stats[mode];
                s[0] += steps;
                s[1] = s[1].max(peak as u64);
                if expected.1 == 99 {
                    s[3] += 1;
                    s[5] += steps
                } else {
                    s[2] += 1;
                    s[4] += steps
                }
                s[6] += profiles;
                s[7] += (expected.0 + 1).min(16) as u64;
            }
        }
    }
    println!("R17C [steps,peak,found,none,foundSteps,noneSteps,profiles,columns] {stats:?}");
    assert_eq!(
        stats,
        [
            [3180919, 614, 216, 72, 370573, 2810346, 0, 1737],
            [1670082, 629, 216, 72, 557302, 1112780, 1737, 1737],
            [1845846, 629, 216, 72, 310187, 1535659, 1109, 1737],
            [1379801, 629, 216, 72, 305720, 1074081, 1179, 1737]
        ]
    );
}
