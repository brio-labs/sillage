#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo build --locked -p sillage
SILLAGE_TEST_STANDBY=1 scripts/smoke-x11.sh
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
export HOME="$sandbox" XDG_CONFIG_HOME="$sandbox/config" XDG_DATA_HOME="$sandbox/data" XDG_CACHE_HOME="$sandbox/cache"
SILLAGE_CHECK_UI=1 GDK_BACKEND=x11 timeout 35 xvfb-run -a -s '-screen 0 1600x1000x24 -dpi 96' dbus-run-session -- target/debug/sillage
