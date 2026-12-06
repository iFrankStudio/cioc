#![recursion_limit = "512"]
//! C21 frozen truly unseen 45-task paid-PC202 effect prospective native experiment.
//! Source-authored success-memory policy, NOT learned ROI / B3 / B4.
use cl0_world::{EventKind, Intervention, Op, Origin, Process, World};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{BufWriter, Write};

const C10: &str="../../../cl1b/studies/CL1B-G2-ACTOR-PAID-STATE-TRIGGERED-ROLLBACK-C10-frozen-274-worlds-v1.json";
const C14_FROZEN: &str="../../../cl1b/studies/CL1B-C14-NATIVE-FEEDBACK-ATTESTED-SUCCESS-SOURCE-RESTORATION-frozen-274-worlds-v1.json";
const C16_FROZEN: &str =
    "../../../cl1b/studies/CL1B-C16-SINGLE-USE-PAID-SUCCESS-CERTIFICATE-frozen-274-worlds-v1.json";
const C17_FROZEN: &str =
    "../../../cl1b/studies/CL1B-C17-ONE-SHOT-PAID-POSTEDIT-FEEDBACK-VETO-frozen-274-worlds-v1.json";
const C18_FROZEN: &str="../../../cl1b/studies/CL1B-C18-ACTOR-PAID-CACHED-SOURCE-DIFF-POSTEDIT-GATE-frozen-274-worlds-v2.json";
const C18B_FROZEN: &str =
    "../../../cl1b/studies/CL1B-C18B-KNOWN-C17-EXPOSURE-CALIBRATION-frozen-274-worlds-v1.json";
const C19A_FROZEN: &str =
    "../../../cl1b/studies/CL1B-C19A-KNOWN-C17-LIVE-SOURCE-CALIBRATION-frozen-274-worlds-v1.json";
const C19B_FROZEN: &str =
    "../../../cl1b/studies/CL1B-C19B-PROSPECTIVE-LIVE-SOURCE-HELDOUT-frozen-274-worlds-v1.json";
const C21_FROZEN: &str="../../../cl1b/studies/CL1B-C21-PROSPECTIVE-NEW-GOALS-PAID-TICKET-EFFECT-frozen-186-worlds-v2.json";
const CELLS: [i64; 20] = [
    11, 20, 21, 30, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 44, 45, 46, 47, 48,
];
const CREDIT: u64 = 6000;

include!("c19_c21_frozen_shared/source.rs");
include!("c21_paid_ticket_spend_new_heldout/trial.rs");
include!("c21_paid_ticket_spend_new_heldout/experiment.rs");
