fn trial(m:&Value,name:&str,arm:&str,mode:&str,goals:&[i64],
    dir:&std::path::Path)->Value {
    assert!(matches!(mode,"truth"|"inverted"|"forced0"));
    assert_eq!(goals.len(),48);
    let evaluator=arm=="truth_paid_live_self_executed_source_difference_gate"||arm.starts_with("same_source_");
    let cached=evaluator||arm=="different_source_c18b_historical_cached_gate";
    let probe=cached;
    let ticket=probe;
    let reentry=ticket;
    let c14=reentry;
    let suppress=arm=="same_source_pc102_physical_effect_suppressed";
    let suppress_ticket=arm=="same_source_pc202_ticket_spend_effect_suppressed";
    let suppress_veto=arm=="same_source_pc212_veto_effect_suppressed";
    let suppress_same=arm=="same_source_pc225_equal_marker_suppressed";
    let clamp:Option<i64>=None;
    let code=source(m,arm);
    let mut expected=code.clone();
    let mut world=World::with_strict_capacity(19,241,300).with_cell_write_provenance();
    assert!(world.cell_write_provenance_enabled());
    if suppress {world=world.with_native_patchconst_suppression(1,102,173);}
    if suppress_veto {world=world.with_native_write_suppression(1,212,46,1);}
    if suppress_same {world=world.with_native_write_suppression(1,225,47,1);}
    if suppress_ticket {world=world.with_native_write_suppression(1,202,45,1);}
    world.load(Process::new(1,code,CREDIT)).unwrap();
    let mut trace=BufWriter::new(File::create(dir.join(
        format!("cl1b_c21_original_{name}.jsonl"))).unwrap());
    let mut paid=0_u64;
    let mut peak=world.occupied_units();
    let mut services=Vec::<Value>::new();
    let mut edits=Vec::<Value>::new();
    let mut memories=Vec::<Value>::new();
    let mut restores=Vec::<Value>::new();
    let mut subsequent_readbacks=Vec::<Value>::new();
    let mut success_records=0_u64;
    let mut truly_correct_records=0_u64;
    let mut external_tampers=0_u64;
    let mut attempted_pc102_173=0_u64;
    let mut effective_restores=0_u64;
    let mut last_pc173=None::<u64>;
    let mut last_pc52=None::<u64>;
    let mut last_service=None::<(u64,i64,i64)>;
    let mut pending_restored=None::<(u64,i64)>;
    let mut writer_checks=Vec::<Value>::new();
    let mut skipped_unverified_positive=0_u64;
    let mut stale_success_code_samples=0_u64;
    let mut writer_auth_checks=0_u64;
    let mut writer_auth_allowed=0_u64;
    let mut writer_auth_blocked=0_u64;
    let mut pending_reentry=false;
    let mut pending_pc52=false;
    let mut reentry_executions=0_u64;
    let mut post_reentry_pc52_writes=0_u64;
    let mut certificates_minted=0_u64;
    let mut ticket_read_attempts=0_u64;
    let mut tickets_spent=0_u64;
    let mut ticket_gate_rejections=0_u64;
    let mut suppressed_ticket_writes=0_u64;
    let mut paid_monitor_armed=0_u64;
    let mut paid_monitor_disarmed=0_u64;
    let mut postedit_paid_feedback_zero=0_u64;
    let mut postedit_paid_feedback_positive=0_u64;
    let mut veto_paid_real_writes=0_u64;
    let mut veto_paid_suppressed_writes=0_u64;
    let mut veto_paid_gate_checks=0_u64;
    let mut veto_paid_blocks=0_u64;
    let mut probe_feedback_samples=Vec::<Value>::new();
    let mut paid_gate_resets=0_u64;
    let mut paid_cache_reads=0_u64;
    let mut paid_equal_marks=0_u64;
    let mut paid_equal_mark_suppressed=0_u64;
    let mut paid_noop_bypasses=0_u64;
    let mut paid_changed_probes=0_u64;
    let mut actual_prepatch_same=0_u64;
    let mut actual_prepatch_changed=0_u64;
    let mut cache_false_equal=0_u64;
    let mut cache_false_different=0_u64;
    let mut cache_truth_samples=Vec::<Value>::new();
    let mut paid_live_source_patch_armed=0_u64;
    let mut paid_live_source_patch_restored=0_u64;
    let mut paid_live_source_node_executed=0_u64;
    let mut paid_live_source_value_copied=0_u64;
    let mut paid_candidate_source_saved=0_u64;
    let mut paid_candidate_source_reloaded=0_u64;
    let mut remaining_unrestored_pc173_edge=false;
    let mut pending_live_current_source:Option<(u64,i64)>=None;
    let mut most_recent_live_current_source:Option<i64>=None;
    while world.step() {
        paid+=1;
        assert!(paid<=CREDIT,"native private budget too small");
        let e=world.events().last().unwrap().clone();
        assert_eq!(e.origin,Origin::Internal(1));
        let at=e.pc;
        if pending_reentry {
            assert_eq!(at,173,"C15 paid restored source must enter physical PC173");
            reentry_executions+=1;
            pending_reentry=false;
            pending_pc52=true;
        }
        let p=world.process(1).unwrap();
        assert_eq!(p.credits,CREDIT-paid);
        assert_eq!(world.total_compute_inventory(),Some(CREDIT-paid));
        assert!(world.process(2).is_none());
        assert!(world.used_cells()<=19);
        assert!(world.occupied_units()<=300);
        assert_eq!(p.code.nodes.len(),if evaluator{241}else if cached{229}else{180});
        if [45,88,102,122,28].contains(&at) {
            let target=p.registers[1] as usize;
            let val=if at==28{p.registers[3]}else{p.registers[0]};
            let before=match &expected[target]{
                Op::Const{value,..}=>*value,
                x=>panic!("patch must target Const: {x:?}")
            };
            let suppressed=at==102&&suppress;
            if suppressed {
                assert!(matches!(e.kind,EventKind::NativeCodeEditSuppressed{opcode_tag:9}));
            } else {
                assert!(matches!(e.kind,EventKind::Executed));
                if let Op::Const{value,..}=&mut expected[target] {*value=val;}
            }
            if at==102&&target==173 {
                attempted_pc102_173+=1;
                if ticket {
                    assert_eq!(p.pc,200,"C16 PC102 must pay to mark spent evidence before physical code reentry");
                } else if reentry {
                    assert_eq!(p.pc,173,"C15 reference PC102 must directly reenter physical PC173");
                    pending_reentry=true;
                }
                assert_eq!(val,world.cell(if c14{44}else{42}).unwrap_or(0),
                    "paid restore source MUST match visible original actor memory");
                if evaluator {
                    let live=most_recent_live_current_source
                        .expect("C19 actual live source self-execution absent before paid PatchConst");
                    assert_eq!(live,before,
                        "C19 actor must genuinely have read CURRENT PC173 before modifying it");
                    assert_eq!(signature(&p.code.nodes)[6],24,
                        "C19 must restore original live PC173.next before physical PatchConst");
                    let actor_equal=world.cell(47)==Some(1);
                    let real_equal=before==val;
                    if real_equal {actual_prepatch_same+=1;}else{actual_prepatch_changed+=1;}
                    if actor_equal&&!real_equal {cache_false_equal+=1;}
                    if !actor_equal&&real_equal {cache_false_different+=1;}
                    cache_truth_samples.push(json!([paid,before,val,live,actor_equal,real_equal,suppressed]));
                }
                let effective=!suppressed&&val!=before;
                if effective {
                    effective_restores+=1;
                    pending_restored=Some((paid,val));
                }
                restores.push(json!([paid,before,val,suppressed,effective]));
            }
            edits.push(json!([at,target,before,val,suppressed]));
        }
        if [26,82,131,136,139,155,205,208,233,236].contains(&at) {
            let target=p.registers[1] as usize;
            let dest=if at==208 {p.registers[2] as usize} else {p.registers[0] as usize};
            if [233,236].contains(&at) {
                assert!(evaluator&&target==173);
                if let Op::Const{next,..}=&mut expected[target] {
                    edits.push(json!([at,target,*next,dest,false]));
                    *next=dest;
                } else {panic!("C19 self patch must modify actual existing Const173.next");}
                if at==233 {
                    assert_eq!(dest,234);
                    assert_eq!(p.pc,173);
                    let live=signature(&expected)[4];
                    pending_live_current_source=Some((paid,live));
                    remaining_unrestored_pc173_edge=true;
                    paid_live_source_patch_armed+=1;
                } else {
                    assert_eq!(dest,24);
                    assert_eq!(p.pc,237);
                    assert!(remaining_unrestored_pc173_edge);
                    remaining_unrestored_pc173_edge=false;
                    paid_live_source_patch_restored+=1;
                }
            } else if [205,208].contains(&at) {
                assert!(probe&&target==5);
                if let Op::Read{next,..}=&mut expected[target] {
                    edits.push(json!([at,target,*next,dest,false]));
                    *next=dest;
                } else {panic!("dynamic paid probe must patch original Read[5]");}
                assert_eq!(p.pc,if at==205{173}else{209});
                if at==205 {
                    assert_eq!(dest,206);
                    paid_monitor_armed+=1;
                    pending_reentry=true;
                } else {
                    assert_eq!(dest,6);
                    paid_monitor_disarmed+=1;
                }
            } else if let Op::Write{next,..}=&mut expected[target] {
                edits.push(json!([at,target,*next,dest,false]));
                *next=dest;
            } else {panic!("PatchNext must target Write");}
        }
        assert_eq!(p.code.nodes,expected,"unexpected unpaid native source mutation in {name} at {paid}");
        if at==173 {
            assert_eq!(p.registers[2],signature(&p.code.nodes)[4]);
            if evaluator&&signature(&p.code.nodes)[6]==234 {
                let (issued,live)=pending_live_current_source
                    .take().expect("C19 paid PC233 must precede live Const173");
                assert!(issued<paid);
                assert_eq!(p.registers[2],live);
                assert_eq!(p.pc,234);
                most_recent_live_current_source=Some(live);
                paid_live_source_node_executed+=1;
            }
            last_pc173=Some(paid);
            if let Some((rp,rv))=pending_restored.take() {
                assert!(rp<paid&&p.registers[2]==rv);
                subsequent_readbacks.push(json!([rp,paid,rv]));
            }
        }
        if at==52 {
            if pending_pc52 {
                post_reentry_pc52_writes+=1;
                pending_pc52=false;
            }
            assert!(last_pc173.unwrap()<paid);
            assert!(matches!(&e.kind,EventKind::CellWritten{key:41,value}
                if *value==p.registers[2]));
            last_pc52=Some(paid);
        }
        if at==181&&c14 {
            assert!([-1,0,1].contains(&p.registers[0]));
            assert!(matches!(&e.kind,EventKind::CellWriterSensed{key:41,writer} if *writer==p.registers[0]));
            writer_checks.push(json!([paid,p.registers[0]]));
        }
        if at==184&&c14 {
            assert!(matches!(e.kind,EventKind::Executed));
            if p.pc==29 {
                skipped_unverified_positive+=1;
            } else {
                assert_eq!(p.pc,185);
                assert!(last_pc173.is_some()&&last_pc52.is_some());
            }
        }
        if at==196&&ticket {
            assert_eq!(world.cell(45),Some(0));
            assert_eq!(world.cell_last_writer(45),Some(1));
            assert!(matches!(&e.kind,EventKind::CellWritten{key:45,value:0}));
            certificates_minted+=1;
        }
        if at==198&&ticket {
            assert!(matches!(&e.kind,EventKind::CellRead{key:45,value} if *value==p.registers[0]));
            ticket_read_attempts+=1;
        }
        if at==199&&ticket {
            assert!(matches!(e.kind,EventKind::Executed));
            if p.pc==103 {
                assert_eq!(world.cell(45),Some(1));
                ticket_gate_rejections+=1;
            } else {
                assert_eq!(p.pc,189);
                assert!(world.cell(45).unwrap_or(0)==0);
            }
        }
        if at==202&&ticket {
            assert_eq!(p.pc,if cached{226}else if probe{203}else{173});
            if suppress_ticket {
                assert!(matches!(&e.kind,EventKind::NativeCellWriteSuppressed{key:45,value:1}));
                assert_eq!(world.cell(45),Some(0));
                suppressed_ticket_writes+=1;
            } else {
                assert!(matches!(&e.kind,EventKind::CellWritten{key:45,value:1}));
                assert_eq!(world.cell(45),Some(1));
                assert_eq!(world.cell_last_writer(45),Some(1));
            }
            tickets_spent+=1;
            if !probe {pending_reentry=true;}
        }
        if at==206&&probe {
            assert!(matches!(&p.code.nodes[5],Op::Read{next:206,..}),
                "C17 actor must actually route PC5 through probe once");
            let (service,truth,feedback)=last_service.expect("C17 probe must follow real native Write11");
            assert!(service<paid);
            assert_eq!(p.registers[0],feedback,"native PC5 must have paid for actual cell20 feedback read");
            probe_feedback_samples.push(json!([paid,service,truth,feedback]));
        }
        if at==209&&probe {
            let (_,_,feedback)=last_service.expect("C17 paid probe feedback absent");
            assert_eq!(p.registers[0],feedback);
            assert_eq!(p.pc,if feedback==1{6}else{210});
            if feedback==1 {postedit_paid_feedback_positive+=1;}
            else {postedit_paid_feedback_zero+=1;}
        }
        if at==212&&probe {
            assert_eq!(p.pc,6);
            let (_,_,feedback)=last_service.expect("C17 evidence censoring");
            assert_eq!(feedback,0);
            if suppress_veto {
                assert!(matches!(&e.kind,EventKind::NativeCellWriteSuppressed{key:46,value:1}));
                assert_eq!(world.cell(46),None);
                veto_paid_suppressed_writes+=1;
            } else {
                assert!(matches!(&e.kind,EventKind::CellWritten{key:46,value:1}));
                assert_eq!(world.cell(46),Some(1));
                assert_eq!(world.cell_last_writer(46),Some(1));
                veto_paid_real_writes+=1;
            }
        }
        if at==214&&probe {
            assert!(matches!(&e.kind,EventKind::CellRead{key:46,value} if *value==p.registers[0]));
            veto_paid_gate_checks+=1;
        }
        if at==215&&probe {
            assert!(matches!(e.kind,EventKind::Executed));
            if world.cell(46)==Some(1) {
                assert_eq!(p.pc,103);
                veto_paid_blocks+=1;
            } else {assert_eq!(p.pc,197);}
        }
        if at==218&&evaluator {
            assert_eq!(world.cell(47),Some(0));
            assert!(matches!(&e.kind,EventKind::CellWritten{key:47,value:0}));
            paid_gate_resets+=1;
        }
        if at==220&&evaluator {panic!("C19 must NOT read historical cell41 as current live source!");}
        if at==230&&evaluator {
            assert!(matches!(&e.kind,EventKind::CellWritten{key:48,value} if *value==world.cell(48).unwrap()));
            paid_candidate_source_saved+=1;
        }
        if at==238&&evaluator {
            assert_eq!(p.registers[3],most_recent_live_current_source.expect("C19 live value missing"));
            paid_live_source_value_copied+=1;
            paid_cache_reads+=1;
        }
        if at==240&&evaluator {
            assert!(matches!(&e.kind,EventKind::CellRead{key:48,value} if *value==p.registers[0]));
            paid_candidate_source_reloaded+=1;
        }
        if at==222&&evaluator {
            assert!(matches!(e.kind,EventKind::Executed));
            assert_eq!(p.pc,if p.registers[3]!=0{102}else{223});
        }
        if at==225&&evaluator {
            assert_eq!(p.pc,102);
            if suppress_same {
                assert!(matches!(&e.kind,EventKind::NativeCellWriteSuppressed{key:47,value:1}));
                assert_eq!(world.cell(47),Some(0));
                paid_equal_mark_suppressed+=1;
            } else {
                assert!(matches!(&e.kind,EventKind::CellWritten{key:47,value:1}));
                assert_eq!(world.cell(47),Some(1));
                paid_equal_marks+=1;
            }
        }
        if at==227&&evaluator {
            assert!(matches!(&e.kind,EventKind::CellRead{key:47,value} if *value==p.registers[3]));
        }
        if at==228&&evaluator {
            assert!(matches!(e.kind,EventKind::Executed));
            if p.pc==173 {
                assert_eq!(world.cell(47),Some(1));
                paid_noop_bypasses+=1;
                pending_reentry=true;
            } else {
                assert_eq!(p.pc,203);
                assert_eq!(world.cell(47),Some(0));
                paid_changed_probes+=1;
            }
        }
        if at==190&&reentry {
            writer_auth_checks+=1;
            assert!(matches!(&e.kind,EventKind::CellWriterSensed{key:44,writer}
                if *writer==p.registers[0]));
        }
        if at==193&&reentry {
            assert!(matches!(e.kind,EventKind::Executed));
            if p.pc==99 {
                writer_auth_allowed+=1;
                assert_eq!(world.cell_last_writer(44),Some(1));
            } else {
                assert_eq!(p.pc,103);
                writer_auth_blocked+=1;
            }
        }
        if at==188 {
            assert!(c14);
            let (step,truth,feedback)=last_service.expect("last service must exist");
            assert!(step<paid&&feedback==1,"paid sample cannot predate feedback");
            assert!(last_pc173.unwrap()<last_pc52.unwrap()&&last_pc52.unwrap()<step);
            let current=world.cell(41).unwrap();
            assert!(matches!(&e.kind,EventKind::CellWritten{key:44,value}
                if *value==current));
            assert_eq!(p.registers[0],current);
            success_records+=1;
            if truth==1 {truly_correct_records+=1;}
            if current!=signature(&p.code.nodes)[4] {stale_success_code_samples+=1;}
            memories.push(json!([paid,step,truth,feedback,current,signature(&p.code.nodes)[4]]));
        }
        peak=peak.max(world.occupied_units());
        serde_json::to_writer(&mut trace,&json!([
            "cil",paid,at,p.pc,p.registers,p.credits,
            CELLS.map(|k|world.cell(k)),world.occupied_units(),
            signature(&p.code.nodes),
            if at==102&&suppress{"suppressed_pc102"}
            else if at==212&&suppress_veto{"suppressed_pc212"}
            else if at==225&&suppress_same{"suppressed_pc225"}
            else if at==202&&suppress_ticket{"suppressed_pc202"}
            else if at==188{"paid_success_source_write"}else{"normal"}
        ])).unwrap();
        trace.write_all(b"\n").unwrap();
        if at==188 {
            if let Some(value)=clamp {
                let old=world.cell(44).unwrap();
                world.intervene(Intervention::SetCell{key:44,value}).unwrap();
                assert_eq!(world.events().last().unwrap().origin,Origin::External);
                external_tampers+=1;
                peak=peak.max(world.occupied_units());
                serde_json::to_writer(&mut trace,&json!([
                    "tamper",paid,44,old,value,CELLS.map(|k|world.cell(k)),
                    world.occupied_units(),signature(&world.process(1).unwrap().code.nodes)
                ])).unwrap();
                trace.write_all(b"\n").unwrap();
            }
        }
        if at==3 {
            let guess=match &e.kind {
                EventKind::CellWritten{key:11,value}=>*value,
                x=>panic!("service must be original paid Write11 {x:?}")
            };
            let stage=world.cell(32).unwrap_or(0) as usize;
            assert!(stage<48);
            let truth=i64::from(guess==goals[stage]);
            let feedback=match mode {
                "truth"=>truth,"inverted"=>1-truth,"forced0"=>0,_=>unreachable!()
            };
            services.push(json!([stage,guess,truth,feedback]));
            last_service=Some((paid,truth,feedback));
            world.intervene(Intervention::SetCell{key:20,value:feedback}).unwrap();
            assert_eq!(world.events().last().unwrap().origin,Origin::External);
            peak=peak.max(world.occupied_units());
            serde_json::to_writer(&mut trace,&json!([
                "feedback",paid,stage,goals[stage],guess,truth,feedback,
                CELLS.map(|k|world.cell(k)),world.occupied_units(),
                signature(&world.process(1).unwrap().code.nodes)
            ])).unwrap();
            trace.write_all(b"\n").unwrap();
        }
    }
    trace.flush().unwrap();
    assert_eq!(success_records,memories.len() as u64);
    assert_eq!(external_tampers,if clamp.is_some(){success_records}else{0});
    if !c14 {assert_eq!(success_records,0);}
    if mode=="truth"&&c14 {assert_eq!(success_records,truly_correct_records);}
    let true_count=services.iter().filter(|x|x[2]==1).count();
    let completed=world.cell(32).unwrap_or(0);
    let claim=world.cell(21).unwrap_or(0);
    let exhausted=paid==CREDIT;
    if mode=="forced0" {assert_eq!(completed,0);}
    if mode=="inverted" {assert!(true_count<services.len());}
    json!({
        "name":name,"arm":arm,"feedback":mode,"goals":goals,
        "steps":paid,"services":services,"source_edits":edits,
        "success_source_memories":memories,"physical_parent_restorations":restores,
        "subsequent_physical_pc173_readbacks":subsequent_readbacks,
        "claimed_success_records":success_records,
        "paid_writer_checks":writer_checks,
        "skipped_unverified_positive":skipped_unverified_positive,
        "stale_success_code_samples":stale_success_code_samples,
        "paid_source_writer_auth_checks":writer_auth_checks,
        "paid_source_writer_auth_allowed":writer_auth_allowed,
        "paid_source_writer_auth_blocked":writer_auth_blocked,
        "paid_pc102_reentry_pc173_actual_executions":reentry_executions,
        "paid_pc52_after_reentry_actual_writes":post_reentry_pc52_writes,
        "pending_reentry_when_credits_exhausted":pending_reentry,
        "paid_success_certificates_minted":certificates_minted,
        "paid_ticket_read_attempts":ticket_read_attempts,
        "paid_ticket_spend_writes":tickets_spent,
        "paid_ticket_consumed_gate_rejections":ticket_gate_rejections,
        "paid_ticket_spend_write_effect_suppressed":suppressed_ticket_writes,
        "final_ticket_cell45":world.cell(45),
        "final_veto_cell46":world.cell(46),
        "final_equal_marker_cell47":world.cell(47),
        "final_saved_candidate_cell48":world.cell(48),
        "paid_live_source_edge_armed":paid_live_source_patch_armed,
        "paid_live_source_edge_restored":paid_live_source_patch_restored,
        "paid_live_source_const_executed":paid_live_source_node_executed,
        "paid_live_source_register_copied":paid_live_source_value_copied,
        "paid_live_candidate_cell48_writes":paid_candidate_source_saved,
        "paid_live_candidate_cell48_reads":paid_candidate_source_reloaded,
        "unrestored_live_PC173_edge_at_termination":remaining_unrestored_pc173_edge,
        "final_live_PC173_next":signature(&world.process(1).unwrap().code.nodes)[6],
        "paid_gate_unconditional_clear47":paid_gate_resets,
        "paid_cached_source_read41":paid_cache_reads,
        "paid_cached_equal_marker_writes":paid_equal_marks,
        "paid_cached_equal_marker_effect_suppressed":paid_equal_mark_suppressed,
        "paid_cached_same_probe_bypasses":paid_noop_bypasses,
        "paid_cached_different_probe_activations":paid_changed_probes,
        "observer_true_prepatch_equal":actual_prepatch_same,
        "observer_true_prepatch_different":actual_prepatch_changed,
        "observer_cache_false_equal":cache_false_equal,
        "observer_cache_false_different":cache_false_different,
        "observer_source_cache_truth_samples":cache_truth_samples,
        "paid_postedit_probe_armed":paid_monitor_armed,
        "paid_postedit_probe_disarmed":paid_monitor_disarmed,
        "paid_postedit_feedback_zero":postedit_paid_feedback_zero,
        "paid_postedit_feedback_positive":postedit_paid_feedback_positive,
        "paid_postedit_veto_written":veto_paid_real_writes,
        "paid_postedit_veto_effect_suppressed":veto_paid_suppressed_writes,
        "paid_veto_gate_checks":veto_paid_gate_checks,
        "paid_veto_gate_blocks":veto_paid_blocks,
        "postedit_probe_samples":probe_feedback_samples,
        "original_PC5_next_after_execution":match &world.process(1).unwrap().code.nodes[5] {Op::Read{next,..}=>*next,_=>unreachable!()},
        "truly_correct_source_records":truly_correct_records,
        "external_cell44_tampers":external_tampers,
        "paid_pc102_target173_attempts":attempted_pc102_173,
        "effective_pc173_restorations":effective_restores,
        "final_cell44":world.cell(44),
        "completed_stages":completed,"true_matches":true_count,"claim":claim,
        "peak_occupied":peak,"final_signature":signature(&world.process(1).unwrap().code.nodes),
        "budget_exhausted":exhausted
    })
}
