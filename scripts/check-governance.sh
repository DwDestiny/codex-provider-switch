#!/usr/bin/env bash
# GEB-L3
# Input: repository tree under codex-provider-switch
# Output: exit 0 if governance limits pass, else exit 1 with report
# Pos: scripts/check-governance.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

fail=0

err() {
  echo "GOVERNANCE FAIL: $*" >&2
  fail=1
}

warn() {
  echo "GOVERNANCE WARN: $*" >&2
}

# --- thresholds (keep in sync with docs/06-项目工程规范.md) ---
RS_HARD=400
RS_SOFT=250
TS_HARD=300
SH_HARD=200
LIB_HARD=80
MAIN_HARD=100
MOD_RS_DEPTH_MAX=4

count_lines() {
  wc -l <"$1" | tr -d ' '
}

check_file_lines() {
  local file="$1" hard="$2" soft="$3" label="$4"
  local n
  n="$(count_lines "$file")"
  if [[ "$n" -gt "$hard" ]]; then
    err "$label $file has $n lines (hard max $hard)"
  elif [[ "$n" -gt "$soft" ]]; then
    warn "$label $file has $n lines (soft max $soft)"
  fi
}

echo "== governance: file size =="

while IFS= read -r -d '' f; do
  base="$(basename "$f")"
  if [[ "$base" == "lib.rs" ]]; then
    check_file_lines "$f" "$LIB_HARD" 60 "lib.rs"
  elif [[ "$base" == "mod.rs" ]]; then
    check_file_lines "$f" "$LIB_HARD" 60 "mod.rs"
  elif [[ "$base" == "main.rs" ]]; then
    check_file_lines "$f" "$MAIN_HARD" 80 "main.rs"
  else
    check_file_lines "$f" "$RS_HARD" "$RS_SOFT" "rust"
  fi
done < <(find crates apps -name '*.rs' -print0 2>/dev/null)

while IFS= read -r -d '' f; do
  check_file_lines "$f" "$TS_HARD" 200 "typescript"
done < <(find assets/injector/src -name '*.ts' -print0 2>/dev/null)

while IFS= read -r -d '' f; do
  check_file_lines "$f" "$SH_HARD" 120 "shell"
done < <(find scripts -name '*.sh' -print0 2>/dev/null)

echo "== governance: module depth (crates/*/src) =="

for crate in crates/*/; do
  [[ -d "${crate}src" ]] || continue
  while IFS= read -r -d '' f; do
    rel="${f#${crate}src/}"
    depth=$(( $(echo "$rel" | tr '/' '\n' | wc -l) ))
    if [[ "$depth" -gt "$MOD_RS_DEPTH_MAX" ]]; then
      err "depth $depth > $MOD_RS_DEPTH_MAX: $f"
    fi
  done < <(find "${crate}src" -name '*.rs' -print0)
done

echo "== governance: forbidden paths =="

if [[ -f crates/*/src/main.rs ]] 2>/dev/null; then
  err "main.rs must not live under crates/"
fi

if find crates -name main.rs -print -quit 2>/dev/null | grep -q .; then
  err "main.rs found under crates/"
fi

if [[ -d src ]] && [[ -f src/.gitkeep ]]; then
  warn "legacy src/ still present — use crates/ and apps/ only"
fi

echo "== governance: naming (rust modules snake_case) =="

while IFS= read -r -d '' f; do
  base="$(basename "$f" .rs)"
  if [[ "$base" =~ [A-Z] ]] && [[ "$base" != "lib" ]] && [[ "$base" != "mod" ]]; then
    err "rust file not snake_case: $f"
  fi
done < <(find crates apps -name '*.rs' ! -name 'lib.rs' ! -name 'mod.rs' ! -name 'main.rs' -print0 2>/dev/null)

echo "== governance: L3 headers =="

while IFS= read -r -d '' f; do
  if ! head -n 5 "$f" | grep -q 'GEB-L3'; then
    err "missing GEB-L3 header: $f"
  fi
done < <(find crates apps -name '*.rs' -print0 2>/dev/null)

while IFS= read -r -d '' f; do
  if ! head -n 8 "$f" | grep -q 'GEB-L3'; then
    err "missing GEB-L3 header: $f"
  fi
done < <(find assets/injector/src -name '*.ts' -print0 2>/dev/null)

echo "== governance: AGENTS.md (L2) =="

for dir in crates/cps-core crates/cps-bridge crates/cps-inject apps/cps-launcher assets/injector config docs scripts; do
  if [[ ! -f "$dir/AGENTS.md" ]]; then
    err "missing L2 AGENTS.md: $dir/"
  fi
done

if [[ "$fail" -ne 0 ]]; then
  echo "governance check FAILED" >&2
  exit 1
fi

echo "governance check OK"