#!/usr/bin/env bash
set -euo pipefail
mkdir -p cl1b-ci-evidence
{
  echo "repository=iFrankStudio/cioc"
  echo "source_sha=${GITHUB_SHA}"
  echo "workflow_run_id=${GITHUB_RUN_ID}"
  echo "workflow_run_attempt=${GITHUB_RUN_ATTEMPT}"
  echo "runner_os=${RUNNER_OS}"
  echo "rustc=$(rustc --version)"
  echo "cargo=$(cargo --version)"
} > cl1b-ci-evidence/provenance.txt
# Ownership was audited by the routing job at this exact SHA.
mapfile -t targets < ../cl1b/ci/focused-native-targets.txt
mapfile -t standalone_targets < ../cl1b/ci/legacy-dedicated-native-targets.txt
while IFS=$'\t' read -r target workflow; do
  standalone_targets+=("${target}")
done < ../cl1b/ci/dedicated-native-targets.tsv
# The B49 observer needs the native trace generated in the same CI job.
# Select its native producer on every scoped run, instead of
# weakening the fail-closed observer by skipping a missing artifact.
# Only a changed test and its direct imports need routine validation.
# Full suite is available through workflow_dispatch, and required
# when kernel semantics, Cargo dependencies or this workflow change.
full=0
changed=()
if [ "${GITHUB_EVENT_NAME}" = "workflow_dispatch" ] ||
   [ -z "${DIFF_BASE_SHA}" ] ||
   [[ "${DIFF_BASE_SHA}" =~ ^0+$ ]]; then
  full=1
else
  if ! git cat-file -e "${DIFF_BASE_SHA}^{commit}" 2>/dev/null; then
    echo "Cannot resolve diff base; run full native suite" >&2
    full=1
  else
    while IFS= read -r name; do
      [ -z "${name}" ] || changed+=("${name}")
    done < <(git diff --name-only "${DIFF_BASE_SHA}" HEAD)
  fi
fi
selected=()
declare -A wanted=()
if [ "${full}" -eq 0 ]; then
  for changed_path in "${changed[@]}"; do
    case "${changed_path}" in
      cl0/crates/world/src/*|cl0/crates/world/Cargo.toml|cl0/Cargo.toml|cl0/Cargo.lock|cl1b/ci/*|.github/workflows/cl1b-focused.yml)
        full=1 ;;
      cl1b/analysis/cl1b_refill_causal_r1_independent_native_replay.py)
        wanted[cl1b_refill_causal_r1_native]=1 ;;
      cl1b/analysis/cl1b_policy_p4f6_independent_native_replay.py)
        wanted[cl1b_policy_p4f6_refill_native]=1 ;;
      cl1b/analysis/cl1b_policy_p4f5_independent_native_replay.py)
        wanted[cl1b_policy_p4f5_edit_budget_native]=1 ;;
      cl1b/analysis/cl1b_policy_p4f4_independent_native_replay.py)
        wanted[cl1b_policy_p4f4_event_gate_native]=1 ;;
      cl1b/analysis/cl1b_policy_p4f3_independent_native_replay.py)
        wanted[cl1b_policy_p4f3_online_native]=1 ;;
      cl1b/analysis/cl1b_policy_p4f1_independent_native_replay.py)
        wanted[cl1b_policy_p4f1_recoverable_native]=1 ;;
      cl1b/analysis/cl1b_policy_p4f0_independent_native_replay.py)
        wanted[cl1b_policy_p4f0_event_triggered_native]=1 ;;
      cl1b/analysis/cl1b_policy_p3_independent_native_eight_stage_replay.py)
        wanted[cl1b_policy_p3_eight_stage_native]=1 ;;
      cl1b/analysis/*.mjs)
        # Observer-only commits MUST exercise corresponding native
        # test(s). A zero-test green workflow is not native evidence.
        observer_file="${changed_path##*/}"
        study_prefix="${observer_file%%_*}"
        matching=0
        for declared in "${targets[@]}"; do
          if [[ "${declared}" == "cl1b_${study_prefix}_"* ]]; then
            wanted["${declared}"]=1
            matching=$((matching+1))
          fi
        done
        if [ "${matching}" -eq 0 ]; then
          echo "No native target matched modified observer ${observer_file}; fall back to FULL Rust suite" >&2
          full=1
        fi ;;
      cl0/crates/world/tests/cl1b_*.rs)
        # git diff --name-only includes deletions. A deleted/archived
        # historical test is no longer an executable native target.
        # The preceding exhaustive current-directory manifest audit
        # still fails closed for unregistered ACTIVE test files.
        if [ ! -f "../${changed_path}" ]; then
          echo "Archived or deleted native test: ${changed_path}; active manifest already audited"
          continue
        fi
        name="${changed_path##*/}"
        native_target="${name%.rs}"
        dedicated=0
        for scoped in "${standalone_targets[@]}"; do
          if [ "${scoped}" = "${native_target}" ]; then
            dedicated=1
            break
          fi
        done
        if [ "${dedicated}" -eq 1 ]; then
          echo "Dedicated native target: ${native_target}; separate campaign owns evidence"
          continue
        fi
        registered=0
        for declared in "${targets[@]}"; do
          if [ "${declared}" = "${native_target}" ]; then
            registered=1
            break
          fi
        done
        if [ "${registered}" -ne 1 ]; then
          echo "CL-1B test file ${name} is absent from the native target manifest; rejecting zero-test green CI" >&2
          exit 1
        fi
        wanted["${native_target}"]=1
        case "${name}" in
          cl1b_b10_freshness.rs) wanted[cl1b_b13_native_mutation_differential]=1 ;;
          cl1b_b14_search_policy_mutation.rs) wanted[cl1b_b15_policy_generalization]=1 ;;
          cl1b_b16_functional_challenge.rs) wanted[cl1b_b17_native_challenge_mutation]=1 ;;
          cl1b_b22_native_relay_assembly.rs) wanted[cl1b_b23_assembly_cost_vs_solo]=1 ;;
          cl1b_b31_pool_sensing.rs) wanted[cl1b_b33_sensor_freshness]=1 ;;
          cl1b_b35_multitrial_retention.rs) wanted[cl1b_b36_neutral_direct_pool_execution]=1 ;;
          cl1b_b38_functional_readback.rs) wanted[cl1b_b39_temporal_task_evidence]=1; wanted[cl1b_b40_postwrite_recheck]=1 ;;
          cl1b_b42_self_assembled_probe.rs) wanted[cl1b_b43_feedback_provenance]=1; wanted[cl1b_b44_causal_history_alias]=1; wanted[cl1b_b45_paid_last_writer]=1; wanted[cl1b_b46_same_writer_race]=1; wanted[cl1b_b49_dynamic_replay]=1 ;;
        esac ;;
    esac
  done
fi
# B52 adds a paid task-feedback source controller and its source-parsed
# independent interpreter; explicitly exercise the full 55/42 suite
# before publishing organism-level interpretation.
# B54 proves the same authored B53 nonce-check source can be fooled
# by an external bit mutation between verified serial/commit and
# the native paid feedback Read. Preserve exact step-level replay.
# B55a limited pilot is not the original full preregistered B55a study.
# Run the full 56 native targets and43 source-pinned independent observers.
# B55a feasibility is a narrowly labeled 5-arm/2-ecology/4-seed pilot;
# do not promote to preregistered full B55a Tier 1 success.
# Corrected B56-F0 strict origin audit: B51c already contained
# post-Write training feedback Read, so generated service linkage
# does NOT establish a wholly novel monitoring capability.
# B56-F0 source provenance and clone/patch audit: complete full
# 58-native +45-independent regression after scoped 11-native pass.
# All twelve event-backed observers require native artifacts from
# this exact source revision; B51d additionally imports B51c's
# unchanged CIL founder. Run all event producers in scoped jobs,
# failing closed rather than accepting a missing native trace.
if [ "${full}" -eq 0 ]; then
  wanted[cl1b_b49_dynamic_replay]=1
  wanted[cl1b_b50_feedback_vs_forced_clone]=1
  wanted[cl1b_b51b_native_candidate_composition]=1
  wanted[cl1b_b51c_paid_search_retention]=1
  wanted[cl1b_b51d_midlife_regime_shift]=1
  wanted[cl1b_b52_native_paid_revalidation]=1
  wanted[cl1b_b53_native_response_correlation]=1
  wanted[cl1b_b54_native_interleaving]=1
  wanted[cl1b_b55a_paid_monitor_choice_preflight]=1
  wanted[cl1b_b55b_online_monitor_rate_pilot]=1
  wanted[cl1b_b56_f0_paid_monitor_assembly]=1
  wanted[cl1b_b56_f1_founder_feedback_cut]=1
  # These always-on observers require SAME-SHA native producer traces,
  # even on changed-only CI runs. Do not permit false-green/false-red.
  wanted[cl1b_b56_f1b_two_native_monitor_routes]=1
  wanted[cl1b_b56_f1c_pilot_ordered_trial]=1
  wanted[cl1b_b56_f1d0_monitor_path_calibration]=1
  wanted[cl1b_b56_f1d1d_paid_graph_encode_preflight]=1
  wanted[cl1b_b56_f1d1f_same_pid_virtual_bytecode]=1
  wanted[cl1b_b56_f1d1g_same_pid_multi_bytecode]=1
  wanted[cl1b_b56_f1d1h_paid_candidate_retention]=1
  wanted[cl1b_b56_f1d1i_conditioned_mutation_rollback]=1
  wanted[cl1b_b56_f1d1j_paid_mutation_rule_memory]=1
  wanted[cl1b_b56_f1d1k_g1_two_level_meta_rule]=1
  wanted[cl1b_b56_f1d1k_g2s_noncommuting_meta_rule]=1
  wanted[cl1b_b56_f1d1k_g3p_paid_duplicate_repair]=1
  wanted[cl1b_b56_f1d1k_g3q_c0_paid_coverage_certificate]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p0_paid_bank_deployment]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l1_rule_arithmetic]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l2_m0_three_meta_word_executor]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l2_m1_certified_bank_reexecution]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l2_m2_self_terminal_rule_cycle]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_f0_feedback_relearning]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_f1_matched_retention_ablation]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_f2_feedback_truth_alias]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i0_certified_feedback_integrated]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i1_native_self_repair]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i2_data_repair_failfast]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i3_exhaustive64_isolation]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i4_observed_repair_choice]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i5_optimal_onebyte_repair]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i6n_two_paid_repairs]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i6s_two_paid_repairs_real_task]=1
  wanted[cl1b_b56_f1d1k_g3q_c1_p1_l3_i6u_task_policy_shift]=1
  wanted[cl1b_policy_p0_task_feedback_paid_code_edit]=1
  wanted[cl1b_policy_p1_paid_executable_search_stride]=1
  wanted[cl1b_policy_p2_relative_delta_original_native]=1
  wanted[cl1b_policy_p3_eight_stage_native]=1
  wanted[cl1b_policy_p4f0_event_triggered_native]=1
  wanted[cl1b_policy_p4f1_recoverable_native]=1
  wanted[cl1b_policy_p4f3_online_native]=1
  wanted[cl1b_policy_p4f4_event_gate_native]=1
  wanted[cl1b_policy_p4f5_edit_budget_native]=1
  wanted[cl1b_policy_p4f6_refill_native]=1
  wanted[cl1b_refill_selective_write_control_native]=1
  wanted[cl1b_refill_causal_r1_native]=1
  wanted[cl1b_refill_gate_g1_native]=1
  wanted[cl1b_refill_rule_g2_native]=1
  wanted[cl1b_g2_pc28_native_c1]=1
fi
for target in "${targets[@]}"; do
  if [ "${full}" -eq 1 ] || [ "${wanted[${target}]:-0}" -eq 1 ]; then
    selected+=("${target}")
  fi
done
if [ "${#selected[@]}" -eq 0 ]; then
  echo "Zero CL-1B native targets selected; fail closed rather than publishing a false-green verification" >&2
  exit 1
fi
# Detect silent omission of an integration target from the native
# full-campaign denominator. Update this deliberately with each Study.
if [ "${full}" -eq 1 ] && [ "${#selected[@]}" -ne 104 ]; then
  echo "Expected exactly 104 native CL-1B integration targets, got ${#selected[@]}" >&2
  exit 1
fi
{
  echo "scope=$(if [ "${full}" -eq 1 ]; then echo full; else echo changed-only; fi)"
  echo "selected_native_targets=${#selected[@]}"
  printf "changed_path=%s\n" "${changed[@]}"
} | tee -a cl1b-ci-evidence/summary.txt
source ../cl1b/ci/focused-run-native.sh
source ../cl1b/ci/focused-replay-g3q.sh
source ../cl1b/ci/focused-replay-policy.sh
echo "failed_target_count=${failures}" | tee -a cl1b-ci-evidence/summary.txt
if [ "${failures}" -ne 0 ]; then
  exit 1
fi
