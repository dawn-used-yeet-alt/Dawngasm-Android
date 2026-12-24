#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../rust"
rustup target add aarch64-apple-ios
cargo build --release --target aarch64-apple-ios -p dawngasm-app --lib --features hardware-audio
echo "Built iOS staticlib at rust/target/aarch64-apple-ios/release/libdawngasm_app.a"
