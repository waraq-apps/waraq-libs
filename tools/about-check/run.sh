#!/usr/bin/env bash
# Builds and tests waraq-about on one app's egui revision, in a throwaway workspace: run.sh <rev>
set -euo pipefail
rev=$1
root=$(cd "$(dirname "$0")/../.." && pwd)
work="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/about-check"
rm -rf "$work"
mkdir -p "$work"
cp -r "$root/crates/about-dialog/src" "$root/crates/about-dialog/tests" "$work/"
sed -e 's/^version.workspace.*/version = "0.0.0"/' -e 's/^edition.workspace.*/edition = "2024"/' \
    -e '/\.workspace = true$/d' -e '/^\[lints\]/,/^$/{/^\[lints\]/d;/^workspace/d}' \
    "$root/crates/about-dialog/Cargo.toml" >"$work/Cargo.toml"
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
cargo test --manifest-path "$work/Cargo.toml"
