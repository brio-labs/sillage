#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo build --locked -p sillage
scripts/smoke-x11.sh
SILLAGE_CHECK_UI=1 GDK_BACKEND=x11 timeout 35 xvfb-run -a -s '-screen 0 1600x1000x24 -dpi 96' dbus-run-session -- target/debug/sillage
