#[test]
fn c38_r25z_native_calibration(){
    for latency in [0,32,48]{for a in [-2,2]{let b=3-a;
        for reg in ["affine","slow","fast","irregular","local","alias"]{
            for width in [7,28]{for price in [6,100]{
                for schedule in ["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst","shift_asc_sparse","shift_sparse_repeat","shift_reverse_repeat"]{let horizon=84;let reward=480;let initial=100000;
                    for mode in ["experience_arbitrary_stage_overlap","experience_arbitrary_stage_block","experience_arbitrary_stage_block_adapt_sham","experience_arbitrary_stage_block_adapt"]{
                        let r=trial(mode,a,b,reg,price,reward,initial,width,horizon,schedule,latency);
                        assert_eq!(r.correct,horizon);
                        if latency!=0&&reg!="local"&&reg!="alias"{assert_eq!(r.query_service,258+7*(latency as u64-32));assert_eq!(r.verify_service,266+7*(latency as u64-32));}
                        assert_eq!(r.producer as i64-initial as i64,reward*r.sales as i64-price*r.probes as i64-r.own_steps as i64);
                        if mode.starts_with("experience"){assert!(r.rebuilds+r.failed<=r.diagnostics);assert_eq!(r.probes,2+r.rejected+r.diagnostics*(if mode=="experience_refresh"{3}else{1}));}
                        if mode=="experience_refresh"{assert_eq!(r.reused,0);}
                        if mode!="experience_refresh"&&mode.starts_with("experience"){assert_eq!(r.reused,2*r.diagnostics);}
                        if mode.starts_with("experience_arbitrary"){assert_eq!(r.arithmetic,r.arithmetic_reject+r.diagnostics);}
                        if mode.starts_with("experience_arbitrary_recovery"){assert_eq!(r.recovery_opportunities,r.arithmetic+r.recovery_blocks);}
                        if mode.starts_with("experience_arbitrary_density"){assert_eq!(r.density_opportunities,r.arithmetic+r.density_blocks);}
                        if mode.starts_with("experience_arbitrary_span"){assert_eq!(r.span_opportunities,r.arithmetic+r.span_blocks);}
                        if mode.starts_with("experience_arbitrary_budget"){assert_eq!(r.budget_opportunities,r.arithmetic+r.budget_blocks);}
                        if mode=="experience_arbitrary_lazy"||mode=="experience_arbitrary_retain"{assert_eq!(r.cache_hits+r.cache_misses,horizon as u64);assert_eq!(r.cache_deletes,if mode.ends_with("_lazy"){width as u64*r.rebuilds}else{0});}
                        if mode=="experience_arbitrary_gate"||mode=="experience_arbitrary_partial"{assert_eq!(r.broad_writes,(if mode.ends_with("_partial"){(width+1)/2}else{width}) as u64*r.rebuilds);}
                        if mode.starts_with("experience_arbitrary_scope"){assert_eq!(r.scope_patches,2*r.rebuilds);assert_eq!(r.scope_writes,r.broad_writes);if mode.contains("_reopen"){assert_eq!(r.reopen_events,r.recovered_refresh);if mode.ends_with("_sham"){assert_eq!(r.retrials,0);assert_eq!(r.rerollback,0);}}}
                        if mode.contains("_attribution"){assert_eq!(r.attributions,r.attribution_match+r.attribution_mismatch);assert_eq!(r.attributions,r.memory_events+r.attribution_blocked);if mode.ends_with("_sham"){assert_eq!(r.attribution_blocked,0);}else{assert_eq!(r.attribution_blocked,r.attribution_mismatch);}}assert!(r.memory_expands<=r.memory_events);assert_eq!(r.retained_hits,r.retained_correct+r.stale_hits);
                        if reg=="affine"&&mode.starts_with("experience"){assert_eq!(r.probes,2);assert_eq!(r.diagnostics,0);}
                        if mode.contains("_stage"){assert_eq!(r.stage_count,r.diagnostics);assert_eq!(r.stage_writes,(width+4) as u64*(r.diagnostics-r.interrupt_aborts)+r.aborted_entries);if mode.ends_with("_sham")&&!mode.contains("_adapt"){assert_eq!(r.interrupt_aborts,0);}assert!(r.interrupt_aborts<=r.failed);if mode.contains("_block"){assert_eq!(r.checkpoints,r.diagnostics*(1-r.full_policy));if mode.contains("_adapt"){assert_eq!(r.policy_patches,2);assert_eq!(r.full_policy,u64::from(mode.ends_with("_adapt")&&r.measured>=128));}}assert_eq!(r.bank_commits,r.rebuilds);if mode.ends_with("_serial"){assert_eq!(r.overlap_steps,0);}}
                        println!("latency={latency} a={a} reg={reg} width={width} horizon={horizon} price={price} schedule={schedule} mode={mode} {r:?}");
                    }
                }
            }}
        }
    }
}
}
