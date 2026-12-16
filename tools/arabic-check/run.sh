#!/usr/bin/env bash
# Arabic render check for a Waraq app. Run it from the app repository's root:
#
#   bash <waraq-libs>/tools/arabic-check/run.sh [path/to/Cargo.toml]
#
# It uses the egui revision the app's Cargo.toml pins (or EGUI_GIT + EGUI_REV), starts from the
# app's Cargo.lock when there is one, and runs the tests in render.rs in a throwaway folder.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
manifest=${1:-Cargo.toml}
git_url=${EGUI_GIT:-}
rev=${EGUI_REV:-}
if [ -z "$rev" ]; then
  line=$(grep -E '^(egui|epaint) *= *\{ *git *=' "$manifest" | head -n 1 || true)
  [ -n "$line" ] || { echo "no 'egui = { git = …, rev = … }' line in $manifest; set EGUI_GIT and EGUI_REV"; exit 2; }
  git_url=$(sed -E 's/.*git *= *"([^"]+)".*/\1/' <<<"$line")
  rev=$(sed -E 's/.*rev *= *"([^"]+)".*/\1/' <<<"$line")
fi
[ -n "$git_url" ] || { echo "set EGUI_GIT as well as EGUI_REV"; exit 2; }
work="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/arabic-check"
rm -rf "$work"
mkdir -p "$work/tests" "$work/src"
sed -e "s|@EGUI_GIT@|$git_url|" -e "s|@EGUI_REV@|$rev|" "$here/Cargo.toml.in" >"$work/Cargo.toml"
cp "$here/render.rs" "$work/tests/render.rs"
: >"$work/src/lib.rs"
lock="$(dirname "$manifest")/Cargo.lock"
if [ -f "$lock" ]; then cp "$lock" "$work/Cargo.lock"; fi
echo "Arabic render check against $git_url @ $rev"
cargo test --manifest-path "$work/Cargo.toml" --test render
