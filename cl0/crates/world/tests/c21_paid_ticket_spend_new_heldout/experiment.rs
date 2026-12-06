#[test]
fn c21_45_new_goals_paid_ticket_effect_prospective_heldout() {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let parent:Value=serde_json::from_slice(&fs::read(root.join(C10)).unwrap()).unwrap();
    let frozen:Value=serde_json::from_slice(&fs::read(root.join(C14_FROZEN)).unwrap()).unwrap();
    let historical:Value=serde_json::from_slice(&fs::read(root.join(C16_FROZEN)).unwrap()).unwrap();
    let c17:Value=serde_json::from_slice(&fs::read(root.join(C17_FROZEN)).unwrap()).unwrap();
    let c18_v2:Value=serde_json::from_slice(&fs::read(root.join(C18_FROZEN)).unwrap()).unwrap();
    let c18b:Value=serde_json::from_slice(&fs::read(root.join(C18B_FROZEN)).unwrap()).unwrap();
    let c19a:Value=serde_json::from_slice(&fs::read(root.join(C19A_FROZEN)).unwrap()).unwrap();
    let c19b:Value=serde_json::from_slice(&fs::read(root.join(C19B_FROZEN)).unwrap()).unwrap();
    let policy:Value=serde_json::from_slice(&fs::read(root.join(C21_FROZEN)).unwrap()).unwrap();
    assert_eq!(frozen["study"],"CL1B-C14-NATIVE-FEEDBACK-ATTESTED-SUCCESS-SOURCE-RESTORATION");
    assert_eq!(historical["study"],"CL1B-C16-SINGLE-USE-PAID-SUCCESS-CERTIFICATE");
    assert_eq!(c17["study"],"CL1B-C17-ONE-SHOT-PAID-POSTEDIT-FEEDBACK-VETO");
    assert_eq!(c18_v2["study"],"CL1B-C18-ACTOR-PAID-CACHED-SOURCE-DIFF-POSTEDIT-GATE");
    assert_eq!(c18b["study"],"CL1B-C18B-KNOWN-C17-EXPOSURE-CALIBRATION");
    assert_eq!(c19a["study"],"CL1B-C19A-KNOWN-C17-LIVE-SOURCE-CALIBRATION");
    assert_eq!(c19b["study"],"CL1B-C19B-PROSPECTIVE-LIVE-SOURCE-HELDOUT");
    assert_eq!(policy["study"],"CL1B-C21-PROSPECTIVE-NEW-GOALS-PAID-TICKET-EFFECT-HELDOUT");
    assert_eq!(policy["status"],"PRE_NATIVE_FROZEN_V2_PRE_EXECUTION_RECOVER_MISSING_ARRAY");
    assert_eq!(policy["counts"]["cases"],45);
    assert_eq!(c19b["source_append_229_through_240"],c19a["source_append_229_through_240"],
        "Prospective C19b source cannot depend on C19a outcome");
    let exact_source=source(&parent,"truth_paid_live_self_executed_source_difference_gate");
    assert_eq!(exact_source.len(),241);
    for (i,n) in c19b["source_append_229_through_240"].as_array().unwrap().iter().enumerate() {
        assert_eq!(exact_source[229+i],decode(n));
    }
    assert_eq!(exact_source[218],Op::Write{address:2,value:3,next:229});
    assert_eq!(frozen["status"],"PRE_NATIVE_FROZEN");
    let cases=policy["cases"].as_array().unwrap();
    let arms=policy["arms"].as_array().unwrap();
    let controls=policy["false_feedback_controls"].as_array().unwrap();
    assert_eq!((cases.len(),arms.len(),controls.len()),(45,4,6));
    assert_eq!(policy["counts"]["total_worlds"],186);
    let mut old=std::collections::BTreeSet::new();
    for case in parent["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    for case in frozen["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    for case in historical["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    // Reject any 48-value goal schedule from historical frozen stages, including C19B.
    for case in c17["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    for case in c18_v2["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    for case in c18b["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    for case in c19a["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    for case in c19b["cases"].as_array().unwrap(){old.insert(case["goals"].to_string());}
    let mut fresh=std::collections::BTreeSet::new();
    let out_dir=root.join("../../cl1b-ci-evidence");
    fs::create_dir_all(&out_dir).unwrap();
    let mut records=Vec::new();
    let mut adversarial=Vec::new();
    let mut charged=0_u64;
    let mut success_records=0_u64;
    let mut genuine_restores=0_u64;
    let mut independent_gain_cases=0_u64;
    let mut sample_caused_changed_cases=0_u64;
    let mut arm_fees=std::collections::BTreeMap::<String,u64>::new();
    let mut arm_completed=std::collections::BTreeMap::<String,u64>::new();
    let mut arm_physical=std::collections::BTreeMap::<String,u64>::new();
    let mut incomplete=Vec::new();
    for case in cases {
        assert!(!old.contains(&case["goals"].to_string()));
        assert!(fresh.insert(case["goals"].to_string()));
        let base=case["name"].as_str().unwrap();
        let goals=case["goals"].as_array().unwrap().iter().map(|x|x.as_i64().unwrap()).collect::<Vec<_>>();
        let mut row=Vec::new();
        for a in arms {
            let arm=a.as_str().unwrap();
            let v=trial(&parent,&format!("{base}_{arm}"),arm,"truth",&goals,&out_dir);
            charged+=v["steps"].as_u64().unwrap();
            *arm_fees.entry(arm.to_string()).or_default()+=v["steps"].as_u64().unwrap();
            *arm_physical.entry(arm.to_string()).or_default()+=v["effective_pc173_restorations"].as_u64().unwrap();
            let ok=v["completed_stages"]==48&&v["true_matches"]==48&&v["claim"]==1
                &&v["budget_exhausted"]==false;
            if ok {*arm_completed.entry(arm.to_string()).or_default()+=1;}
            else {incomplete.push(v["name"].as_str().unwrap().to_string());}
            row.push(v);
        }
        for j in 1..3 {
            assert_eq!(source(&parent,arms[0].as_str().unwrap()),
                source(&parent,arms[j].as_str().unwrap()));
        }
        if row[0]["steps"]!=row[1]["steps"] ||
           row[0]["services"]!=row[1]["services"] {
            independent_gain_cases+=1;
        }
        // PC202 ticket-spend physical effect is the only difference between arms 0 and 1.
        // PC225 equal-marker physical effect is the only difference between arms 0 and 2.
        if row[0]["final_signature"]!=row[2]["final_signature"] ||
           row[0]["services"]!=row[2]["services"] ||
           row[0]["steps"]!=row[2]["steps"] {
            sample_caused_changed_cases+=1;
        }
        success_records+=row[0]["claimed_success_records"].as_u64().unwrap();
        genuine_restores+=row[0]["effective_pc173_restorations"].as_u64().unwrap();
        records.push(json!({"name":base,"family":case["family"],"arms":row}));
    }
    for c in controls {
        let arm=c["arm"].as_str().unwrap();
        let mode=c["feedback"].as_str().unwrap();
        let goal_case=cases.iter().find(|x|x["name"]==c["case"]).unwrap();
        let goals=goal_case["goals"].as_array().unwrap().iter().map(|x|x.as_i64().unwrap()).collect::<Vec<_>>();
        let v=trial(&parent,c["name"].as_str().unwrap(),arm,mode,&goals,&out_dir);
        charged+=v["steps"].as_u64().unwrap();
        adversarial.push(v);
    }
    let result=json!({
        "study":"CL1B-C21-PROSPECTIVE-NEW-GOALS-PAID-TICKET-EFFECT-HELDOUT",
        "status":"ORIGINAL_NATIVE_C21_GENUINELY_NEW_HELDOUT_B3_NOT_MET",
        "native_worlds":186,"true_worlds":180,"false_feedback_worlds":6,
        "frozen_genuinely_new_cases":45,"total_paid_cil":charged,
        "main_actor_paid_success_records":success_records,
        "main_actual_physical_pc173_restores":genuine_restores,
        "same_source_live_vs_suppressed_paid_or_feedback_difference_cases":independent_gain_cases,
        "same_source_live_vs_cached_equal_marker_effect_difference_cases":sample_caused_changed_cases,
        "arm_fees":arm_fees,"arm_completed_worlds":arm_completed,
        "arm_physical_restore_changes":arm_physical,
        "incomplete_true_world_names":incomplete,
        "records":records,"adversarial_records":adversarial
    });
    fs::write(out_dir.join("cl1b_c21_original_native_186_worlds.json"),
        serde_json::to_vec_pretty(&result).unwrap()).unwrap();
    // A zero-evidence result is a legitimate, preregistered negative, not a VM validation failure.
    // C16 must not synthesize PID1 writer provenance or delete such worlds.
    // A zero physical restoration result is likewise NOT_DEMONSTRATED, not a test infrastructure failure.
    println!("C21 FROZEN NEW-HELDOUT PC202 TICKET SPEND NATIVE worlds=186 paid={} success_records={} real_source_restores={} PC202_effect_cases={} PC225_effect_cases={} fees={:?} true_completion={:?} unfinished={} ",
        charged,success_records,genuine_restores,independent_gain_cases,sample_caused_changed_cases,
        result["arm_fees"],result["arm_completed_worlds"],incomplete.len());
}
