#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROJECT_DIR="${CONTRACT_SMOKE_ROOT:-${ROOT_DIR}}"

cd "$PROJECT_DIR"

RUN_LOG="$(mktemp)"
cleanup() {
  rm -f "$RUN_LOG"
}
trap cleanup EXIT

if cargo run --example schema_smoke > "$RUN_LOG" 2>&1; then
  :
else
  echo "schema_smoke failed. Last lines:"
  tail -n 80 "$RUN_LOG"
  exit 1
fi

schema_generated="false"
has_stakeholder="false"
has_skills="false"

if grep -Fq "contract_schema_generated: true" "$RUN_LOG"; then
  schema_generated="true"
fi

if grep -Fq "schema_contains_stakeholder_type: true" "$RUN_LOG"; then
  has_stakeholder="true"
fi

if grep -Fq "schema_contains_skills: true" "$RUN_LOG"; then
  has_skills="true"
fi

echo "contract_schema_generated: ${schema_generated}"
echo "schema_contains_stakeholder_type: ${has_stakeholder}"
echo "schema_contains_skills: ${has_skills}"
echo
echo "--- run output ---"
sed -n '1,120p' "$RUN_LOG"

if [[ "$schema_generated" != "true" || "$has_stakeholder" != "true" || "$has_skills" != "true" ]]; then
  exit 1
fi
