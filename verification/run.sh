#!/usr/bin/env bash
# Checks the safety proofs that sit next to the `unsafe` code.
#
#   verification/run.sh [lean|agda|verus|kani]...
#
# With no argument every checker runs. Each needs its tool on PATH; see
# verification/README.md for the versions CI uses.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# Proof files live next to the Rust they cover, under these crates.
crates=(crates/ox_content_parser crates/ox_content_renderer)

proof_files() {
  find "${crates[@]}" -name "$1" -not -path '*/target/*' | sort
}

run_lean() {
  local file output
  for file in $(proof_files '*.lean'); do
    echo "lean  $file"
    # A `sorry` is only a warning in Lean, so it is checked for here.
    output="$(cd "$(dirname "$file")" && lean "$(basename "$file")" 2>&1)" || {
      echo "$output"
      return 1
    }
    if grep -q "sorry" <<<"$output"; then
      echo "$output"
      return 1
    fi
  done
}

run_agda() {
  local file
  for file in verification/agda/Unsafe/*.agda $(proof_files '*.agda'); do
    echo "agda  $file"
    agda "$file" >/dev/null
  done
}

run_verus() {
  local file stem
  for file in $(proof_files '*.verus.rs'); do
    stem="$(basename "$file" .verus.rs)"
    echo "verus $file"
    verus --crate-type=lib --crate-name "${stem}_verus" "$file"
  done
}

run_kani() {
  local crate
  for crate in "${crates[@]}"; do
    echo "kani  $crate"
    (cd "$crate" && cargo kani)
  done
}

checkers=("$@")
if [ ${#checkers[@]} -eq 0 ]; then
  checkers=(lean agda verus kani)
fi
for checker in "${checkers[@]}"; do
  case "$checker" in
    lean | agda | verus | kani) "run_$checker" ;;
    *)
      echo "unknown checker: $checker" >&2
      exit 2
      ;;
  esac
done
