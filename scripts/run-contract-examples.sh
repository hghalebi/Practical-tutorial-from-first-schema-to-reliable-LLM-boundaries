#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROJECT_DIR="${CONTRACT_EXAMPLES_ROOT:-${ROOT_DIR}}"

echo "Running contract verification tutorial examples from: $PROJECT_DIR"
echo

cd "$PROJECT_DIR"

examples_to_run=(
  schema_smoke
  openrouter_contract_basic
  manual_contract_repair
  native_retry
)

if [[ -z "${OPENROUTER_API_KEY:-}" ]]; then
  echo "WARN: OPENROUTER_API_KEY is not set."
  echo "   OpenRouter examples are listed as SKIP and the offline schema example still runs."
  echo
fi

passed=0
failed=0
skipped=0

for example in "${examples_to_run[@]}"; do
  run_log="$(mktemp)"

  if [[ "$example" != "schema_smoke" && -z "${OPENROUTER_API_KEY:-}" ]]; then
    echo "[SKIP] $example -> missing OPENROUTER_API_KEY"
    skipped=$((skipped + 1))
    rm -f "$run_log"
    continue
  fi

  echo "▶ cargo run --example $example"
  if cargo run --example "$example" > "$run_log" 2>&1; then
    passed=$((passed + 1))
    echo "   status: PASS"
    tail -n 40 "$run_log"
  else
    failed=$((failed + 1))
    echo "   status: FAIL"
    echo "   last lines:"
    tail -n 80 "$run_log"
  fi
  rm -f "$run_log"
  echo
done

echo "Summary: PASS=$passed  FAIL=$failed  SKIP=$skipped"
if [[ $failed -gt 0 ]]; then
  echo "One or more examples failed."
  exit 1
fi

echo "All runnable examples completed."
