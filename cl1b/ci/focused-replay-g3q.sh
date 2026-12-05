# G3Q-C1-P0: an independently implemented source interpreter must
# agree with the Rust original's published aggregate evidence.
# This is NOT an event-by-event native observer.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p0_paid_bank_deployment'; then
  native_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p0_paid_bank_deployment_summary.json
  if [ -f "${native_summary}" ] && python3 ../cl1b/analysis/g3q_c1_p0_native_summary_crosscheck.py "${native_summary}" \
    > cl1b-ci-evidence/g3q_c1_p0_native_summary_crosscheck.json \
    2> cl1b-ci-evidence/g3q_c1_p0_native_summary_crosscheck.stderr.log; then
    echo "PASS source-model/native-summary=g3q_c1_p0" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL source-model/native-summary=g3q_c1_p0" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P1-L1 independent frozen-source replay vs same-source Rust aggregate.
# The observer is aggregate-only, never claimed as per-event replay.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l1_rule_arithmetic'; then
  native_p1=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l1_native_rule_arithmetic.json
  if [ -f "${native_p1}" ] && python3 ../cl1b/analysis/g3q_c1_p1_l1_native_aggregate_replay.py "${native_p1}" \
    > cl1b-ci-evidence/g3q_c1_p1_l1_native_aggregate_replay.json \
    2> cl1b-ci-evidence/g3q_c1_p1_l1_native_aggregate_replay.stderr.log; then
    echo "PASS source-model/native-aggregate=g3q_c1_p1_l1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL source-model/native-aggregate=g3q_c1_p1_l1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P1-L2-M0: independently interpret the frozen CIL meta bytecode and
# reject native Rust aggregate results that contradict source physics.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l2_m0_three_meta_word_executor'; then
  native_l2=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m0_native_three_word_executor.json
  if [ -f "${native_l2}" ] && python3 ../cl1b/analysis/g3q_c1_p1_l2_m0_source_replay.py "${native_l2}" \
    > cl1b-ci-evidence/g3q_c1_p1_l2_m0_source_crosscheck.json \
    2> cl1b-ci-evidence/g3q_c1_p1_l2_m0_source_crosscheck.stderr.log; then
    echo "PASS native/source-aggregate=g3q_c1_p1_l2_m0" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native/source-aggregate=g3q_c1_p1_l2_m0" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P1-L2-M1: actor paid a complete 64-rule certificate and then
# actually reread its own retained bank into three dynamic meta slots.
# Independent source replay checks aggregate only, NOT per-native-event.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l2_m1_certified_bank_reexecution'; then
  native_m1=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m1_paid_certified_bank_reexecution.json
  if [ -f "${native_m1}" ] && python3 ../cl1b/analysis/g3q_c1_p1_l2_m1_independent_prefix_replay.py "${native_m1}" \
    > cl1b-ci-evidence/g3q_c1_p1_l2_m1_independent_prefix_replay.json \
    2> cl1b-ci-evidence/g3q_c1_p1_l2_m1_independent_prefix_replay.stderr.log; then
    echo "PASS native/source-aggregate=g3q_c1_p1_l2_m1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native/source-aggregate=g3q_c1_p1_l2_m1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P1-L2-M1 stronger original native verification: source-parse
# frozen CIL and reexecute EVERY paid original native PID instruction
# against PC, all four registers, private credits, cell presence
# and exact storage. Two independent source-preload arms, no oracle.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l2_m1_certified_bank_reexecution'; then
  m1_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m1_paid_certified_bank_reexecution.json
  m1_original=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m1_paid_prefix_original.jsonl
  m1_control=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m1_paid_prefix_bank_tail_address_mutant.jsonl
  if [ -f "${m1_summary}" ] && [ -f "${m1_original}" ] && [ -f "${m1_control}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l2_m1_independent_native_step_replay.py \
      "${m1_summary}" "${m1_original}" "${m1_control}" \
    > cl1b-ci-evidence/g3q_c1_p1_l2_m1_independent_native_step_replay.json \
    2> cl1b-ci-evidence/g3q_c1_p1_l2_m1_independent_native_step_replay.stderr.log; then
    echo "PASS independent-native-step-replay=g3q_c1_p1_l2_m1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL independent-native-step-replay=g3q_c1_p1_l2_m1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# P1-L2-M2: a single original PID1 must causally PatchNext itself,
# interpret its own retained complete meta-rule, and then naturally Halt.
# Independently replay all 48,298 charged native steps and the edited
# executable edge; reject any missing original evidence or divergence.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l2_m2_self_terminal_rule_cycle'; then
  m2_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m2_native_self_terminal_meta_cycle.json
  m2_base=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m2_original_paid_steps_original.jsonl
  m2_mutant=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l2_m2_original_paid_steps_preload_tail_bank_address_mutant.jsonl
  if [ -f "${m2_summary}" ] && [ -f "${m2_base}" ] && [ -f "${m2_mutant}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l2_m2_independent_native_terminal_replay.py \
      "${m2_summary}" "${m2_base}" "${m2_mutant}" \
    > cl1b-ci-evidence/g3q_c1_p1_l2_m2_independent_native_terminal_replay.json \
    2> cl1b-ci-evidence/g3q_c1_p1_l2_m2_independent_native_terminal_replay.stderr.log; then
    echo "PASS native-independent-every-step=g3q_c1_p1_l2_m2" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-independent-every-step=g3q_c1_p1_l2_m2" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# L3-F0: original PID1 must autonomously search and reuse a paid
# three-meta-opcode task policy under authentic hidden task shifts.
# The harness only writes feedback cell20 AFTER native Write11.
# Reparse frozen source; replay every charged Rust CIL step and
# all six source-identical arms' interleaved environment feedback.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_f0_feedback_relearning'; then
  f0_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_f0_native_feedback_relearning.json
  if [ -f "${f0_summary}" ] && \
     python3 ../cl1b/analysis/g3q_c1_p1_l3_f0_independent_feedback_native_replay.py \
     "${f0_summary}" cl1b-ci-evidence \
     > cl1b-ci-evidence/g3q_c1_p1_l3_f0_independent_feedback_native_replay.json \
     2> cl1b-ci-evidence/g3q_c1_p1_l3_f0_independent_feedback_native_replay.stderr.log; then
    echo "PASS native-independent-feedback-replay=g3q_c1_p1_l3_f0" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-independent-feedback-replay=g3q_c1_p1_l3_f0" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# L3-F1 matched 122-node retention ON/OFF control (two researcher
# pre-load opcode differences); independently replay all eight native
# original CIL+external-feedback streams and preserve worse-case.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_f1_matched_retention_ablation'; then
  f1_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_f1_native_retention_ablation.json
  if [ -f "${f1_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_f1_independent_native_retention_ablation_replay.py \
      "${f1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_f1_independent_native_retention_ablation_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_f1_independent_native_retention_ablation_replay.stderr.log; then
    echo "PASS native-source-retention=f1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-source-retention=f1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# L3-F2: paid exact-source observable aliases across two hidden
# environments. Independently verify all 990 original CIL steps and
# eight environment feedback transitions; demand actual World identity
# while true task goal successes are opposed 4 versus 0.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_f2_feedback_truth_alias'; then
  f2_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_f2_native_feedback_truth_alias.json
  if [ -f "${f2_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_f2_independent_native_observational_alias_replay.py \
      "${f2_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_f2_independent_native_observational_alias_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_f2_independent_native_observational_alias_replay.stderr.log; then
    echo "PASS native-full-world-alias=f2" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-full-world-alias=f2" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I0: first original PID1 integrating source-paid three-mode coverage
# certificate, reject-only unsafe gate, authentic hidden task service,
# feedback Read20, task shift and learned finite-policy retention.
# Reexecute EVERY original charged CIL step and external feedback event.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i0_certified_feedback_integrated'; then
  i0_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i0_native_certified_feedback.json
  if [ -f "${i0_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i0_independent_native_certified_feedback_replay.py \
      "${i0_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i0_independent_native_certified_feedback_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i0_independent_native_certified_feedback_replay.stderr.log; then
    echo "PASS native-integrated-cert-feedback=i0" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-integrated-cert-feedback=i0" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I1 original PID1 pays to change executable Const6 only AFTER
# its own unsafe rule certificate, then re-certs and adapts to a
# hidden task. Falsifier: disabled native source editing prevents
# this progress. Independently replay all 12,317 original paid
# instructions, code literal changes and interleaved feedback.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i1_native_self_repair'; then
  i1_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i1_native_source_self_repair.json
  if [ -f "${i1_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i1_independent_native_self_repair_replay.py \
      "${i1_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i1_independent_native_self_repair_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i1_independent_native_self_repair_replay.stderr.log; then
    echo "PASS native-source-self-repair=i1" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-source-self-repair=i1" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I2: 180/180 native original PID1 reads its bank51 gene to choose
# a paid executable PatchConst target after failed coverage, retains
# one-repair attempt and halts on recertification failure. Exactly
# nine preregistered source-genotype/truth/disabled-edit arms;
# independent reexecution of every native paid instruction, edited
# source literal, data/credit inventory and external feedback.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i2_data_repair_failfast'; then
  i2_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i2_native_data_repair_and_failfast.json
  if [ -f "${i2_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i2_independent_native_data_repair_failfast_replay.py \
      "${i2_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i2_independent_native_data_repair_failfast_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i2_independent_native_data_repair_failfast_replay.stderr.log; then
    echo "PASS native-bank-conditioned-repair-failfast=i2" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-bank-conditioned-repair-failfast=i2" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I3 exact-source 176-node original PID1 after complete witness
# isolation. ALL64 three-word genotypes are natively paid/replayed,
# plus genuine inverted feedback and disabled-edit controls.
# Every actor's CIL instruction, register, cell presence/value,
# private compute, source literal mutation and external SetCell20
# must match the independent signed finite-program interpreter.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i3_exhaustive64_isolation'; then
  i3_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i3_native_exhaustive64_summary.json
  if [ -f "${i3_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i3_independent_original_native_exhaustive64_replay.py \
      "${i3_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i3_independent_original_native_exhaustive64_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i3_independent_original_native_exhaustive64_replay.stderr.log; then
    echo "PASS native-exhaustive64-witness-isolation=i3" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-exhaustive64-witness-isolation=i3" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I4: 180-node original PID1 derives its repair location directly
# from its own paid structural coverage witness residual: one-mode
# failures edit tail PC6, two-mode failures edit middle PC3.
# Independent exact-source interpreter must verify all 64 original
# founder genotypes + three controls, every charged native step,
# both executable gene bytes, all three reset flags and external
# post-Write11 feedback. Fail closed on any missing or extra row.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i4_observed_repair_choice'; then
  i4_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i4_native_exhaustive64_observation_repair.json
  if [ -f "${i4_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i4_independent_native_observed_repair_replay.py \
      "${i4_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i4_independent_native_observed_repair_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i4_independent_native_observed_repair_replay.stderr.log; then
    echo "PASS native-evidence-conditioned-edit=i4" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-evidence-conditioned-edit=i4" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I5: 173-node original PID1 achieves the finite 32/40 upper
# bound for one-source-byte repair by classifying authentic paid
# witness failures (middle versus tail) and normalizing an invalid
# RESET3 first-gene patch value to0, with <=1 original paid edit.
# Independently source-reexecute 64 genotypes plus four causal
# controls, every charged original CIL step and feedback event.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i5_optimal_onebyte_repair'; then
  i5_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i5_native_optimal_repair.json
  if [ -f "${i5_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i5_independent_native_optimal_onebyte_replay.py \
      "${i5_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i5_independent_native_optimal_onebyte_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i5_independent_native_optimal_onebyte_replay.stderr.log; then
    echo "PASS native-finite-one-edit-optimal=i5" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-finite-one-edit-optimal=i5" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I6N is an IMPORTANT EXPECTED-NEGATIVE original-native case.
# Its PID1 really performs two paid code edits, but the second
# edit is missing a full flag7/8/9 isolation sweep. Preserve all
# native traces and PASS only when independently proven negative.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i6n_two_paid_repairs'; then
  i6n_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i6n_native_bounded_two_edit.json
  if [ -f "${i6n_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i6n_expected_negative_witness_isolation_audit.py \
      "${i6n_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i6n_expected_negative_witness_isolation_audit.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i6n_expected_negative_witness_isolation_audit.stderr.log; then
    echo "PASS native-detected-stale-witness-falsifier=i6n" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-detected-stale-witness-falsifier=i6n" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I6S corrected original PID1: 180/180 CIL source, actual paid Write11,
# after native I6R negative Write56 task-address falsification,
# <=2 paid executable patches, all 3 flag keys paid-reset BEFORE
# EACH patch and all64 genotypes structurally pass with 3 trials.
# Independently replay every original native CIL step and feedback.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i6s_two_paid_repairs_real_task'; then
  i6s_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i6s_native_bounded_two_edit.json
  if [ -f "${i6s_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i6s_independent_native_full_replay.py \
      "${i6s_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i6s_independent_native_full_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i6s_independent_native_full_replay.stderr.log; then
    echo "PASS native-two-fully-isolated-and-real-task=i6s" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-two-fully-isolated-and-real-task=i6s" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
# I6U: 180-node original PID1 unchanged CL0 16/180/300 physics.
# Three pre-registered four-stage hidden goal regimes x all64 source
# genotypes, + three controls: 195 independent original PID1 worlds.
# Native source patches and both complete flag reset cycles are
# charged; independently replay every VM instruction, actual Write11
# output, feedback SetCell20, private credits and source bytes.
if printf '%s\n' "${selected[@]}" | grep -qx 'cl1b_b56_f1d1k_g3q_c1_p1_l3_i6u_task_policy_shift'; then
  i6u_summary=cl1b-ci-evidence/b56_f1d1k_g3q_c1_p1_l3_i6u_native_task_policy_shift.json
  if [ -f "${i6u_summary}" ] && \
    python3 ../cl1b/analysis/g3q_c1_p1_l3_i6u_independent_native_three_regimes_replay.py \
      "${i6u_summary}" cl1b-ci-evidence \
      > cl1b-ci-evidence/g3q_c1_p1_l3_i6u_independent_native_three_regimes_replay.json \
      2> cl1b-ci-evidence/g3q_c1_p1_l3_i6u_independent_native_three_regimes_replay.stderr.log; then
    echo "PASS native-task-policy-three-regimes=i6u" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL native-task-policy-three-regimes=i6u" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
fi
