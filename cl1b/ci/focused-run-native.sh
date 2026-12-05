failures=0
for target in "${selected[@]}"; do
  echo "RUN ${target}" | tee -a cl1b-ci-evidence/summary.txt
  # pipefail retains cargo's failure even though stdout is archived.
  if cargo test --locked -p cl0-world --test "${target}" -- --nocapture \
    2>&1 | tee "cl1b-ci-evidence/${target}.log"; then
    echo "PASS ${target}" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL ${target}" | tee -a cl1b-ci-evidence/summary.txt
    failures=$((failures + 1))
  fi
done
# The new generic instruction uses private numeric codec helpers.
# Integration targets cover execution; library tests cover the
# on-disk/code-graph ABI and serde compatibility. Never silently omit.
if cargo test --locked -p cl0-world --lib b31_pool_sensor -- --nocapture \
  2>&1 | tee cl1b-ci-evidence/b31_pool_sensor_abi.log; then
  echo "PASS lib=b31_pool_sensor_abi" | tee -a cl1b-ci-evidence/summary.txt
else
  echo "FAIL lib=b31_pool_sensor_abi" | tee -a cl1b-ci-evidence/summary.txt
  failures=$((failures + 1))
fi
if cargo test --locked -p cl0-world --lib b34_trydraw -- --nocapture \
  2>&1 | tee cl1b-ci-evidence/b34_trydraw_abi.log; then
  echo "PASS lib=b34_trydraw_abi" | tee -a cl1b-ci-evidence/summary.txt
else
  echo "FAIL lib=b34_trydraw_abi" | tee -a cl1b-ci-evidence/summary.txt
  failures=$((failures + 1))
fi
