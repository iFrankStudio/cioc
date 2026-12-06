//! C39-R18b: repeated tool replacement with bounded reusable code slots.
use cl0_world::{EventKind, Intervention, Op, Process, World};
const CREDIT: u64 = 150_000;
fn actor() -> Vec<Op> {
    vec![
        Op::Const {
            dst: 3,
            value: 0,
            next: 305,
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
            value: 1000,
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
            dst: 3,
            value: 50,
            next: 7,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 8,
        },
        Op::Branch {
            test: 0,
            nonzero: 9,
            zero: 106,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 10,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 11,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 12,
        },
        Op::Const {
            dst: 0,
            value: 6,
            next: 13,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 14,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 15,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 16,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 17,
        },
        Op::Const {
            dst: 3,
            value: 99,
            next: 18,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 19,
        },
        Op::Sub {
            dst: 2,
            lhs: 0,
            rhs: 1,
            next: 20,
        },
        Op::Branch {
            test: 2,
            nonzero: 21,
            zero: 35,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 22,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 23,
        },
        Op::Read {
            dst: 2,
            address: 1,
            next: 24,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 25,
        },
        Op::LessThan {
            dst: 1,
            lhs: 2,
            rhs: 1,
            next: 26,
        },
        Op::Branch {
            test: 1,
            nonzero: 29,
            zero: 27,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 28,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 35,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 30,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 31,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 32,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 33,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 34,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 15,
        },
        Op::Const {
            dst: 3,
            value: 22,
            next: 36,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 37,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 38,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 39,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 40,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 41,
        },
        Op::Branch {
            test: 0,
            nonzero: 42,
            zero: 121,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 43,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 44,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 45,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 46,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 47,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 48,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 49,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 50,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 51,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 52,
        },
        Op::Const {
            dst: 0,
            value: 146,
            next: 53,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 54,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 71,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 56,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 57,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 58,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 59,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 60,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 61,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 62,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 63,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 64,
        },
        Op::Const {
            dst: 3,
            value: 99,
            next: 65,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 66,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 67,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 68,
        },
        Op::Const {
            dst: 0,
            value: 153,
            next: 69,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 70,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 71,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 72,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 73,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 74,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 75,
        },
        Op::Sub {
            dst: 2,
            lhs: 0,
            rhs: 1,
            next: 76,
        },
        Op::Branch {
            test: 2,
            nonzero: 77,
            zero: 94,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 78,
        },
        Op::Add {
            dst: 1,
            lhs: 0,
            rhs: 1,
            next: 79,
        },
        Op::Read {
            dst: 1,
            address: 1,
            next: 80,
        },
        Op::Const {
            dst: 2,
            value: 299,
            next: 81,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 82,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 378,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 84,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 85,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 86,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 87,
        },
        Op::Write {
            address: 3,
            value: 2,
            next: 88,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 89,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 90,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 91,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 92,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 93,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 71,
        },
        Op::Const {
            dst: 3,
            value: 23,
            next: 95,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 96,
        },
        Op::Const {
            dst: 2,
            value: 203,
            next: 97,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 98,
        },
        Op::Const {
            dst: 3,
            value: 24,
            next: 99,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 100,
        },
        Op::Branch {
            test: 0,
            nonzero: 106,
            zero: 101,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 102,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 103,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 104,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 105,
        },
        Op::Branch {
            test: 0,
            nonzero: 55,
            zero: 106,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 107,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 108,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 109,
        },
        Op::Const {
            dst: 3,
            value: 12,
            next: 110,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 111,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 112,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 113,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 114,
        },
        Op::Add {
            dst: 3,
            lhs: 3,
            rhs: 1,
            next: 115,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 116,
        },
        Op::Const {
            dst: 3,
            value: 13,
            next: 117,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 118,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 119,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 120,
        },
        Op::Branch {
            test: 0,
            nonzero: 121,
            zero: 9,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 122,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 123,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 124,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 125,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 126,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 127,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 128,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 129,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 130,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 131,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 132,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 133,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 134,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 135,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 136,
        },
        Op::Branch {
            test: 0,
            nonzero: 137,
            zero: 154,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 138,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 139,
        },
        Op::Branch {
            test: 0,
            nonzero: 147,
            zero: 140,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 141,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 142,
        },
        Op::Const {
            dst: 3,
            value: 12,
            next: 143,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 144,
        },
        Op::Const {
            dst: 3,
            value: 13,
            next: 145,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 146,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 148,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 149,
        },
        Op::Const {
            dst: 3,
            value: 12,
            next: 150,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 151,
        },
        Op::Const {
            dst: 3,
            value: 13,
            next: 152,
        },
        Op::Read {
            dst: 2,
            address: 3,
            next: 153,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 203,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 155,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 156,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 157,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 158,
        },
        Op::Sub {
            dst: 2,
            lhs: 0,
            rhs: 1,
            next: 159,
        },
        Op::Branch {
            test: 2,
            nonzero: 160,
            zero: 201,
        },
        Op::Const {
            dst: 1,
            value: 100,
            next: 161,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 162,
        },
        Op::Read {
            dst: 0,
            address: 0,
            next: 163,
        },
        Op::Const {
            dst: 3,
            value: 34,
            next: 164,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 165,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 166,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 167,
        },
        Op::Const {
            dst: 3,
            value: 12,
            next: 168,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 169,
        },
        Op::Const {
            dst: 3,
            value: 34,
            next: 170,
        },
        Op::Read {
            dst: 3,
            address: 3,
            next: 171,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 172,
        },
        Op::Branch {
            test: 3,
            nonzero: 173,
            zero: 183,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 174,
        },
        Op::Branch {
            test: 3,
            nonzero: 175,
            zero: 184,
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
            zero: 185,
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
            zero: 188,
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
            zero: 191,
        },
        Op::Sub {
            dst: 3,
            lhs: 3,
            rhs: 2,
            next: 182,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 192,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 193,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 193,
        },
        Op::Const {
            dst: 3,
            value: 13,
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
            rhs: 2,
            next: 193,
        },
        Op::Const {
            dst: 3,
            value: 13,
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
            rhs: 2,
            next: 193,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 193,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 193,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 194,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 195,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 196,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 197,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 198,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 199,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 200,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 154,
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
            value: 33,
            next: 204,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 205,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 206,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 207,
        },
        Op::Branch {
            test: 0,
            nonzero: 248,
            zero: 208,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 209,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 210,
        },
        Op::Const {
            dst: 1,
            value: 6,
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
            zero: 213,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 214,
        },
        Op::Const {
            dst: 3,
            value: 70,
            next: 215,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 216,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 217,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 218,
        },
        Op::Const {
            dst: 3,
            value: 71,
            next: 219,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 220,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 221,
        },
        Op::Const {
            dst: 3,
            value: 72,
            next: 222,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 223,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 224,
        },
        Op::Const {
            dst: 3,
            value: 73,
            next: 225,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 278,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 227,
        },
        Op::Const {
            dst: 3,
            value: 70,
            next: 228,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 229,
        },
        Op::Const {
            dst: 3,
            value: 12,
            next: 230,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 231,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 232,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 233,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 234,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 235,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 236,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 237,
        },
        Op::Sub {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 238,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 239,
        },
        Op::Const {
            dst: 3,
            value: 71,
            next: 240,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 241,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 242,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 243,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 244,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 245,
        },
        Op::Const {
            dst: 0,
            value: 1,
            next: 246,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 247,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 264,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 249,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 250,
        },
        Op::Branch {
            test: 0,
            nonzero: 274,
            zero: 251,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 252,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 253,
        },
        Op::Const {
            dst: 3,
            value: 72,
            next: 254,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 255,
        },
        Op::Const {
            dst: 3,
            value: 21,
            next: 256,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 257,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 258,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 259,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 260,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 261,
        },
        Op::Const {
            dst: 0,
            value: 2,
            next: 262,
        },
        Op::Const {
            dst: 3,
            value: 30,
            next: 263,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 264,
        },
        Op::Const {
            dst: 3,
            value: 20,
            next: 265,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 266,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 267,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 268,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 269,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 270,
        },
        Op::Const {
            dst: 3,
            value: 99,
            next: 271,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 272,
        },
        Op::Const {
            dst: 3,
            value: 32,
            next: 273,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 134,
        },
        Op::Const {
            dst: 3,
            value: 33,
            next: 275,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 276,
        },
        Op::Const {
            dst: 3,
            value: 73,
            next: 277,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 278,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 279,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 280,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 281,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 282,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 283,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 284,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 285,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 286,
        },
        Op::Const {
            dst: 1,
            value: 4,
            next: 287,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 288,
        },
        Op::Branch {
            test: 0,
            nonzero: 289,
            zero: 363,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 290,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 291,
        },
        Op::Const {
            dst: 1,
            value: 2,
            next: 292,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 293,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 294,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 106,
        },
        Op::Const {
            dst: 0,
            value: 99,
            next: 296,
        },
        Op::Const {
            dst: 3,
            value: 60,
            next: 297,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 298,
        },
        Op::Halt,
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
        },
        Op::Const {
            dst: 0,
            value: 2000,
            next: 306,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 307,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 308,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 309,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 310,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 311,
        },
        Op::Const {
            dst: 3,
            value: 0,
            next: 312,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 313,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 314,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 315,
        },
        Op::Const {
            dst: 3,
            value: 99,
            next: 316,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 317,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 318,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 319,
        },
        Op::Const {
            dst: 2,
            value: 1,
            next: 320,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 321,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 322,
        },
        Op::Const {
            dst: 3,
            value: 100,
            next: 323,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 324,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 325,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 326,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 327,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 328,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 329,
        },
        Op::Const {
            dst: 3,
            value: 101,
            next: 330,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 331,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 332,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 333,
        },
        Op::Const {
            dst: 2,
            value: 3,
            next: 334,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 335,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 336,
        },
        Op::Const {
            dst: 3,
            value: 102,
            next: 337,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 338,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 339,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 340,
        },
        Op::Const {
            dst: 2,
            value: 4,
            next: 341,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 342,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 343,
        },
        Op::Const {
            dst: 3,
            value: 103,
            next: 344,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 345,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 346,
        },
        Op::Read {
            dst: 1,
            address: 3,
            next: 347,
        },
        Op::Const {
            dst: 2,
            value: 5,
            next: 348,
        },
        Op::Add {
            dst: 1,
            lhs: 1,
            rhs: 2,
            next: 349,
        },
        Op::Read {
            dst: 0,
            address: 1,
            next: 350,
        },
        Op::Const {
            dst: 3,
            value: 104,
            next: 351,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 352,
        },
        Op::Const {
            dst: 0,
            value: 146,
            next: 353,
        },
        Op::Const {
            dst: 2,
            value: 203,
            next: 354,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 355,
        },
        Op::Const {
            dst: 0,
            value: 153,
            next: 356,
        },
        Op::PatchNext {
            node: 0,
            target: 2,
            next: 357,
        },
        Op::Const {
            dst: 0,
            value: 0,
            next: 358,
        },
        Op::Const {
            dst: 3,
            value: 10,
            next: 359,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 360,
        },
        Op::Const {
            dst: 0,
            value: 1000,
            next: 361,
        },
        Op::Const {
            dst: 3,
            value: 11,
            next: 362,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 6,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 364,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 365,
        },
        Op::Const {
            dst: 1,
            value: 1,
            next: 366,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 367,
        },
        Op::Const {
            dst: 3,
            value: 55,
            next: 368,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 369,
        },
        Op::Const {
            dst: 1,
            value: 24,
            next: 370,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 371,
        },
        Op::Branch {
            test: 0,
            nonzero: 372,
            zero: 295,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 373,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 374,
        },
        Op::Const {
            dst: 1,
            value: 6,
            next: 375,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 376,
        },
        Op::Const {
            dst: 3,
            value: 54,
            next: 377,
        },
        Op::Write {
            address: 3,
            value: 0,
            next: 312,
        },
        Op::Const {
            dst: 3,
            value: 50,
            next: 379,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 380,
        },
        Op::Const {
            dst: 2,
            value: 2,
            next: 381,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 382,
        },
        Op::Branch {
            test: 0,
            nonzero: 383,
            zero: 384,
        },
        Op::CloneNode {
            dst: 2,
            source: 1,
            next: 83,
        },
        Op::Const {
            dst: 3,
            value: 31,
            next: 385,
        },
        Op::Read {
            dst: 0,
            address: 3,
            next: 386,
        },
        Op::Add {
            dst: 2,
            lhs: 0,
            rhs: 0,
            next: 387,
        },
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 388,
        },
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 2,
            next: 389,
        },
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 1,
            next: 390,
        },
        Op::Const {
            dst: 0,
            value: 93,
            next: 391,
        },
        Op::Add {
            dst: 2,
            lhs: 2,
            rhs: 0,
            next: 83,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::Add {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::Sub {
            dst: 0,
            lhs: 0,
            rhs: 2,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 0,
            rhs: 1,
            next: 203,
        },
        Op::LessThan {
            dst: 0,
            lhs: 1,
            rhs: 0,
            next: 203,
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
fn check_chain(
    code: &[Op],
    original: &[Op],
    entry: usize,
    seq: &[i64],
    offset: usize,
    mode: usize,
) {
    let mut edge = match code[entry] {
        Op::Const { next, .. } => next,
        _ => panic!("entry"),
    };
    for (j, d) in seq.iter().enumerate() {
        if mode == 2 {
            assert_eq!(edge, 392 + 6 * (offset + j) + *d as usize);
        }
        let mut want = original[299 + *d as usize].clone();
        let next = match code[edge] {
            Op::Add { next, .. } | Op::Sub { next, .. } | Op::LessThan { next, .. } => next,
            _ => panic!("node"),
        };
        match &mut want {
            Op::Add { next: n, .. } | Op::Sub { next: n, .. } | Op::LessThan { next: n, .. } => {
                *n = next
            }
            _ => panic!("template"),
        };
        assert_eq!(code[edge], want);
        edge = next;
    }
    assert_eq!(edge, 203);
}
#[test]
fn c39_r18b_native_reusable_slots() {
    let streams: Vec<Vec<Vec<i64>>> = vec![
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![5, 3, 3, 1],
            vec![1, 0, 3, 0, 0],
            vec![2, 2, 5],
            vec![2, 1, 5, 4],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![5, 1, 5],
            vec![1, 4, 4, 4],
            vec![2, 2, 4, 1, 3],
            vec![3, 4, 2],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 2, 1, 0, 3],
            vec![0, 3, 2],
            vec![4, 0, 0, 1],
            vec![3, 4, 5, 3, 0],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 0, 1, 2, 0],
            vec![0, 4, 5],
            vec![2, 0, 1, 4],
            vec![1, 2, 5, 4, 3],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 3, 0, 4],
            vec![2, 2, 2, 3, 3],
            vec![2, 0, 2],
            vec![4, 1, 3, 1],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![4, 5, 2],
            vec![3, 4, 2, 1],
            vec![3, 4, 3, 5, 0],
            vec![3, 1, 5],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![5, 0, 5],
            vec![1, 4, 3, 4],
            vec![1, 2, 4, 0, 3],
            vec![3, 3, 2],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![2, 2, 0, 5, 3],
            vec![0, 2, 2],
            vec![3, 5, 5, 1],
            vec![2, 4, 5, 2, 0],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 2, 4, 1],
            vec![3, 4, 2, 1, 0],
            vec![1, 3, 5],
            vec![0, 1, 0, 4],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 2, 5, 4],
            vec![1, 2, 2, 2, 3],
            vec![1, 5, 2],
            vec![4, 1, 2, 1],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![4, 4, 2],
            vec![3, 4, 1, 1],
            vec![2, 4, 3, 4, 0],
            vec![3, 0, 5],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 4, 0, 3, 0],
            vec![5, 5, 5],
            vec![5, 5, 2, 4],
            vec![4, 0, 4, 5, 3],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 2, 0, 4, 3],
            vec![0, 1, 2],
            vec![3, 5, 4, 1],
            vec![1, 4, 5, 1, 0],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 2, 3, 1],
            vec![2, 4, 2, 0, 0],
            vec![1, 2, 5],
            vec![0, 0, 5, 4],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![4, 1, 5],
            vec![5, 3, 4, 4],
            vec![4, 0, 3, 1, 3],
            vec![2, 4, 2],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![4, 3, 2],
            vec![3, 4, 0, 1],
            vec![1, 4, 3, 3, 0],
            vec![2, 5, 5],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![2, 4, 0, 2, 0],
            vec![5, 4, 5],
            vec![5, 5, 1, 4],
            vec![3, 0, 4, 4, 3],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![5, 2, 0, 4],
            vec![4, 0, 1, 3, 3],
            vec![1, 0, 2],
            vec![2, 0, 3, 1],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 2, 2, 1],
            vec![1, 4, 1, 5, 0],
            vec![1, 1, 5],
            vec![0, 0, 4, 4],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![4, 0, 5],
            vec![5, 3, 3, 4],
            vec![3, 0, 3, 0, 3],
            vec![2, 3, 2],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 5, 5, 5, 3],
            vec![5, 2, 2],
            vec![1, 4, 5, 1],
            vec![4, 2, 4, 2, 0],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 4, 0, 1, 0],
            vec![5, 3, 5],
            vec![5, 5, 0, 4],
            vec![2, 0, 4, 3, 3],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![5, 1, 5, 4],
            vec![3, 0, 1, 2, 3],
            vec![0, 5, 2],
            vec![2, 0, 2, 1],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 4, 2],
            vec![1, 3, 1, 1],
            vec![4, 2, 2, 4, 0],
            vec![2, 0, 5],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 5, 5],
            vec![5, 3, 2, 4],
            vec![2, 0, 2, 5, 3],
            vec![2, 2, 2],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![2, 5, 5, 4, 3],
            vec![5, 1, 2],
            vec![1, 4, 4, 1],
            vec![3, 2, 4, 1, 0],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 1, 3, 1],
            vec![4, 2, 1, 0, 0],
            vec![0, 2, 5],
            vec![3, 5, 5, 4],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![5, 1, 4, 4],
            vec![2, 0, 1, 1, 3],
            vec![0, 4, 2],
            vec![2, 0, 1, 1],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 3, 2],
            vec![1, 3, 0, 1],
            vec![3, 2, 2, 3, 0],
            vec![1, 5, 5],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![4, 1, 5, 2, 0],
            vec![4, 4, 5],
            vec![3, 4, 1, 4],
            vec![4, 4, 3, 4, 3],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 5, 5, 3, 3],
            vec![5, 0, 2],
            vec![1, 4, 3, 1],
            vec![2, 2, 4, 0, 0],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![1, 1, 2, 1],
            vec![3, 2, 0, 5, 0],
            vec![0, 1, 5],
            vec![3, 5, 4, 4],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 0, 5],
            vec![3, 2, 3, 4],
            vec![4, 4, 2, 0, 3],
            vec![1, 3, 2],
        ],
        vec![
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 2, 2],
            vec![1, 2, 5, 1],
            vec![2, 2, 2, 2, 0],
            vec![1, 4, 5],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 1, 5, 1, 0],
            vec![4, 3, 5],
            vec![3, 4, 0, 4],
            vec![3, 4, 3, 3, 3],
            vec![],
            vec![4],
            vec![0, 1, 2, 3, 0],
            vec![5, 4, 5, 4, 5],
            vec![3, 0, 5, 4],
            vec![4, 4, 0, 2, 3],
            vec![5, 5, 2],
            vec![5, 5, 2, 1],
        ],
    ];
    let cols: [[i64; 2]; 4] = [[-4, 3], [-1, 0], [1, -2], [4, 4]];
    let original = actor();
    let mut stats = [[0_u64; 6]; 3];
    for (i, recipes) in streams.iter().enumerate() {
        for mode in 0..3 {
            let mut w = World::with_strict_capacity(256, 512, 768);
            w.load(Process::new(1, original.clone(), CREDIT)).unwrap();
            set(&mut w, 50, mode as i64);
            for (j, p) in recipes.iter().enumerate() {
                set(&mut w, 2000 + 6 * j as i64, p.len() as i64);
                for k in 0..5 {
                    set(
                        &mut w,
                        2001 + 6 * j as i64 + k as i64,
                        *p.get(k).unwrap_or(&0),
                    );
                }
            }
            for (j, [x, y]) in cols.iter().copied().enumerate() {
                set(&mut w, 1000 + 2 * j as i64, x);
                set(&mut w, 1001 + 2 * j as i64, y);
            }
            let (mut steps, mut peak, mut clones, mut patches, mut count) =
                (0_u64, w.occupied_units(), 0_u64, 0_u64, 0_usize);
            loop {
                assert!(steps < CREDIT);
                let pr = w.process(1).unwrap();
                let op = pr.code.nodes[pr.pc].clone();
                assert!(w.step());
                steps += 1;
                assert_eq!(w.total_compute_inventory(), Some(CREDIT - steps));
                peak = peak.max(w.occupied_units());
                let ev = w.events().last().unwrap();
                assert!(!matches!(&ev.kind, EventKind::Trapped(_)));
                if matches!(op, Op::CloneNode { .. }) {
                    clones += 1;
                }
                if matches!(op, Op::PatchNext { .. }) {
                    patches += 1;
                }
                if let EventKind::CellWritten { key: 60, value } = &ev.kind {
                    if *value == 99 {
                        assert_eq!(count, 96);
                        break;
                    }
                    assert_eq!(*value, (count % 4) as i64);
                    let task = w.cell(55).unwrap() as usize;
                    assert_eq!(task, count / 4);
                    let p = &recipes[task];
                    let [x, y] = cols[count % 4];
                    let lin = w.cell(70).unwrap();
                    let b = w.cell(71).unwrap();
                    let lo = w.cell(72).unwrap();
                    let hi = w.cell(73).unwrap();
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
                            eval(p, a, x, y),
                            "stream {i} mode {mode} task {task}"
                        );
                    }
                    if mode != 0 {
                        let n = p.iter().position(|d| *d >= 4).unwrap_or(p.len());
                        let pr = w.process(1).unwrap();
                        check_chain(&pr.code.nodes, &original, 146, &p[..n], 0, mode);
                        check_chain(
                            &pr.code.nodes,
                            &original,
                            153,
                            if n == p.len() { &p[n..] } else { &p[n + 1..] },
                            n + 1,
                            mode,
                        );
                    }
                    count += 1;
                }
            }
            let nodes = w.process(1).unwrap().code.nodes.len();
            assert_eq!(nodes, original.len() + clones as usize);
            if mode != 1 {
                assert_eq!(clones, 0);
            }
            assert_eq!(w.process(1).unwrap().credits, CREDIT - steps);
            let s = &mut stats[mode];
            s[0] += steps;
            s[1] = s[1].max(peak as u64);
            s[2] += clones;
            s[3] += patches;
            s[4] += count as u64;
            s[5] = s[5].max(nodes as u64);
        }
    }
    println!("R18B [steps,peak,clones,patches,profiles,maxNodes] {stats:?}");
    assert_eq!(
        stats,
        [
            [386156, 601, 0, 576, 1152, 422],
            [233148, 670, 786, 1836, 1152, 490],
            [238650, 602, 0, 1836, 1152, 422]
        ]
    );
}
