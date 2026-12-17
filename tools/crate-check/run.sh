#!/usr/bin/env bash
# Builds and tests one crate of this repository on one app's egui revision, in a throwaway workspace: run.sh <crate-dir> <rev>
set -euo pipefail
crate=$1
rev=$2
root=$(cd "$(dirname "$0")/../.." && pwd)
work="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/crate-check"
rm -rf "$work"
mkdir -p "$work"
cp -r "$root/crates/$crate/src" "$work/"
[ ! -d "$root/crates/$crate/tests" ] || cp -r "$root/crates/$crate/tests" "$work/"
sed -e 's/^version.workspace.*/version = "0.0.0"/' -e 's/^edition.workspace.*/edition = "2024"/' \
    -e '/\.workspace = true$/d' -e '/^\[lints\]/,/^$/{/^\[lints\]/d;/^workspace/d}' \
    "$root/crates/$crate/Cargo.toml" >"$work/Cargo.toml"
{
  echo
  echo '[workspace]'
  echo
  echo '[patch.crates-io]'
  # The app's forks: every egui-family and winit entry of this repository, egui moved to <rev>.
  sed -n '/^\[patch\.crates-io\]/,/^\[profile/p' "$root/Cargo.toml" |
    grep -E '^(ecolor|emath|epaint|epaint_default_fonts|egui|egui-winit|egui-wgpu|egui_glow|egui_kittest|eframe|winit) *=' |
    sed -E "/storytold\/egui/s/rev = \"[0-9a-f]+\"/rev = \"$rev\"/"
} >>"$work/Cargo.toml"
cp "$root/Cargo.lock" "$work/Cargo.lock"
cargo test --manifest-path "$work/Cargo.toml" ${CRATE_CHECK_ARGS:-}
