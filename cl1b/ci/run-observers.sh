#!/usr/bin/env bash
set -euo pipefail
mkdir -p cl1b-ci-evidence
node --version > cl1b-ci-evidence/observer-node-version.txt
mapfile -t observers < ../cl1b/ci/focused-observers.txt
if [ "${#observers[@]}" -ne 63 ]; then
  echo "Expected 63 named independent observers, got ${#observers[@]}" >&2
  exit 1
fi
observer_failures=0
for observer in "${observers[@]}"; do
  if node "../cl1b/analysis/${observer}.mjs" \
    > "cl1b-ci-evidence/${observer}.json" \
    2> "cl1b-ci-evidence/${observer}.stderr.log"; then
    echo "PASS observer=${observer}" | tee -a cl1b-ci-evidence/summary.txt
  else
    echo "FAIL observer=${observer}" | tee -a cl1b-ci-evidence/summary.txt
    observer_failures=$((observer_failures + 1))
  fi
done
echo "failed_observer_count=${observer_failures}" | tee -a cl1b-ci-evidence/summary.txt
if [ "${observer_failures}" -ne 0 ]; then
  exit 1
fi
