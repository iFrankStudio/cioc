# POLICY-P0 orthogonal mechanism study: one uninterrupted original
# PID1 pays original executable task-Const edits PC1 in response
# to actual paid Write11 -> external SetCell20 -> paid Read20.
# Replay all eight native worlds, including edits-disabled,
# inverted-feedback and forced-zero-reward causal controls.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p0_task_feedback_paid_code_edit'; then
  p0_summary=cl1b-ci-evidence/cl1b_policy_p0_native_task_source_policy.json
  if [ -f "${p0_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p0_independent_native_paid_task_source_replay.py \
      "${p0_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p0_independent_native_paid_task_source_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p0_independent_native_paid_task_source_replay.stderr.log; then
    echo "PASS native-feedback-conditioned-task-code-edit=p0" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-feedback-conditioned-task-code-edit=p0" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# POLICY-P1 orthogonal algorithm-parameter mutation: original PID1
# paid Read20 after authentic Write11 calibrates executable
# candidate transition stride source PC46; six native worlds
# compare stride1/stride2 with identical disabled-source controls,
# inverted feedback, forced0, and complete exact-step replay.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p1_paid_executable_search_stride'; then
  p1_summary=cl1b-ci-evidence/cl1b_policy_p1_native_paid_executable_stride_adaptation.json
  if [ -f "${p1_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p1_independent_native_search_stride_replay.py \
      "${p1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p1_independent_native_search_stride_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p1_independent_native_search_stride_replay.stderr.log; then
    echo "PASS native-feedback-conditioned-executable-search-stride=p1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-feedback-conditioned-executable-search-stride=p1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P1-H81 exhaustive finite holdout: all 3^4 four-stage goals
# run TWICE in the same frozen original source and charged CL0 VM,
# with only native code-edit effect suppressed in matched controls.
# All 162 native worlds must be independently replayed at every
# original CIL step, task service and external feedback event.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p1_paid_executable_search_stride'; then
  h81_summary=cl1b-ci-evidence/cl1b_policy_p1_h81_native_full_cube.json
  if [ -f "${h81_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p1_h81_independent_native_complete_cube_replay.py \
      "${h81_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p1_h81_independent_native_complete_cube_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p1_h81_independent_native_complete_cube_replay.stderr.log; then
    echo "PASS native-complete-81-goal-policy-positive-negative-transfer=p1-h81" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-complete-81-goal-policy-positive-negative-transfer=p1-h81" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# POLICY-P2: actor-paid success goal34 history + relative signed
# delta calibration drives original executable search stride PC46.
# Native all81 pairs and six controls must match independent
# source re-execution of 168 separate original one-PID1 worlds,
# every register/PC/private credit/cell and actual task feedback.
# Includes the aggregate adverse-transfer result, not only cycles.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p2_relative_delta_original_native'; then
  p2_summary=cl1b-ci-evidence/cl1b_policy_p2_native_relative_policy_complete_cube.json
  if [ -f "${p2_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p2_independent_native_relative_delta_replay.py \
      "${p2_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p2_independent_native_relative_delta_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p2_independent_native_relative_delta_replay.stderr.log; then
    echo "PASS native-complete-81-goal-relative-delta-policy-transfer=p2" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-complete-81-goal-relative-delta-policy-transfer=p2" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P3: preregistered eight-stage lifetime transfer across three
# regimes; all 56 native original-PID worlds must match independent
# every-paid-opcode CIL source interpretation (not just aggregate).
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p3_eight_stage_native'; then
  p3_summary=cl1b-ci-evidence/cl1b_policy_p3_native_eight_stage_regime_transfer.json
  if [ -f "${p3_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p3_independent_native_eight_stage_replay.py \
      "${p3_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p3_independent_native_eight_stage_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p3_independent_native_eight_stage_replay.stderr.log; then
    echo "PASS native-eight-stage-regime-transfer=p3" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-eight-stage-regime-transfer=p3" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P4F0: source-identical original worlds causally suppress PatchNext only.
# Original PID pays self-armed failure-edge monitoring, conditional
# PatchConst fallback, all 110 world step-by-step source replay.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p4f0_event_triggered_native'; then
  p4_summary=cl1b-ci-evidence/cl1b_policy_p4f0_native_event_armed_110_worlds.json
  if [ -f "${p4_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p4f0_independent_native_replay.py \
      "${p4_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p4f0_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p4f0_independent_native_replay.stderr.log; then
    echo "PASS native-event-armed-110-worlds=p4f0" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-event-armed-110-worlds=p4f0" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P4F1: original PID pays to retain its learned stride, toggle
# fallback mode and restore earlier executable source after failures.
# All 182 original native worlds require independently reconstructed
# exact paid opcodes, source PC12/PC46 and data cells 35/36.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p4f1_recoverable_native'; then
  p4f1_summary=cl1b-ci-evidence/cl1b_policy_p4f1_native_recoverable_182_worlds.json
  if [ -f "${p4f1_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p4f1_independent_native_replay.py \
      "${p4f1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p4f1_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p4f1_independent_native_replay.stderr.log; then
    echo "PASS native-remembered-rollback-182-worlds=p4f1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-remembered-rollback-182-worlds=p4f1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P4F3 independent exact paid-original-CIL replay is fail closed.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p4f3_online_native'; then
  p4f3_summary=cl1b-ci-evidence/cl1b_policy_p4f3_native_218_worlds.json
  if [ -f "${p4f3_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p4f3_independent_native_replay.py \
      "${p4f3_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p4f3_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p4f3_independent_native_replay.stderr.log; then
    echo 'PASS native-original-218-worlds=p4f3' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-218-worlds=p4f3' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P4F4 original 326-world independent CIL replay, never green without exact traces.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p4f4_event_gate_native'; then
  p4f4_summary=cl1b-ci-evidence/cl1b_policy_p4f4_native_326_worlds.json
  if [ -f "${p4f4_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p4f4_independent_native_replay.py \
      "${p4f4_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p4f4_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p4f4_independent_native_replay.stderr.log; then
    echo 'PASS native-original-326-worlds=p4f4' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-326-worlds=p4f4' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P4F5 434-world original CIL independent replay of actor-paid one-online-edit budget.
# Full 98-target regression after correcting the inherited F4 PC133 observer assertion.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p4f5_edit_budget_native'; then
  p4f5_summary=cl1b-ci-evidence/cl1b_policy_p4f5_native_434_worlds.json
  if [ -f "${p4f5_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p4f5_independent_native_replay.py \
      "${p4f5_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p4f5_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p4f5_independent_native_replay.stderr.log; then
    echo 'PASS native-original-434-worlds=p4f5' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-434-worlds=p4f5' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P4F6 full 99-target source-pinned replay rerun after correcting independent Python counter shadowing.
# P4F6 fail-closed exact original 542-world paid CIL replay of bounded source budget replenishment.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_policy_p4f6_refill_native'; then
  p4f6_summary=cl1b-ci-evidence/cl1b_policy_p4f6_native_542_worlds.json
  if [ -f "${p4f6_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_policy_p4f6_independent_native_replay.py \
      "${p4f6_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_policy_p4f6_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_policy_p4f6_independent_native_replay.stderr.log; then
    echo 'PASS native-original-542-worlds=p4f6' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-542-worlds=p4f6' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# Surgical paid original-cell-write causal counterfactual: 472 original worlds,
# separate opcode interpreter and exact original-prefix/placebo provenance.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_refill_causal_r1_native'; then
  r1_summary=cl1b-ci-evidence/cl1b_refill_causal_r1_native_472_worlds.json
  if [ -f "${r1_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_refill_causal_r1_independent_native_replay.py \
      "${r1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_refill_causal_r1_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_refill_causal_r1_independent_native_replay.stderr.log; then
    echo 'PASS native-original-472-worlds=refill-causal-r1' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-472-worlds=refill-causal-r1' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# G1: original-native 184-world actor-side paid conditional policy,
# independent opcode-by-opcode replayer using PRE-NATIVE frozen source.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_refill_gate_g1_native'; then
  g1_summary=cl1b-ci-evidence/cl1b_refill_gate_g1_native_184_worlds.json
  if [ -f "${g1_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_refill_gate_g1_independent_native_replay.py \
      "${g1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_refill_gate_g1_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_refill_gate_g1_independent_native_replay.stderr.log; then
    echo 'PASS native-original-184-worlds=refill-gate-g1' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-184-worlds=refill-gate-g1' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# G2: original CIL PC28 PatchConst mutates the future PC173 decision
# parameter; original 184-world traces require complete separate
# interpreter replay with every private CIL instruction charged.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_refill_rule_g2_native'; then
  g2_summary=cl1b-ci-evidence/cl1b_refill_rule_g2_native_184_worlds.json
  if [ -f "${g2_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_refill_rule_g2_independent_native_replay.py \
      "${g2_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_refill_rule_g2_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_refill_rule_g2_independent_native_replay.stderr.log; then
    echo 'PASS native-original-184-worlds=refill-rule-g2' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-184-worlds=refill-rule-g2' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# C1: original-native selective PC28 PatchConst effect suppression at full fee.
# All 184 worlds must match independent frozen-source CIL interpretation;
# native placebo and pre-intervention prefixes are also fail-closed.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_g2_pc28_native_c1'; then
  c1_summary=cl1b-ci-evidence/cl1b_g2_pc28_c1_native_184_worlds.json
  if [ -f "${c1_summary}" ] && \
    python3 ../cl1b/analysis/cl1b_g2_pc28_c1_independent_native_replay.py \
      "${c1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/cl1b_g2_pc28_c1_independent_native_replay.json \
      2> cl1b-ci-evidence/cl1b_g2_pc28_c1_independent_native_replay.stderr.log; then
    echo 'PASS native-original-184-worlds=g2-pc28-c1' | tee -a cl1b-ci-evidence/summary.txt
  else
    echo 'FAIL native-original-184-worlds=g2-pc28-c1' | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
