#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../rust"
cargo ndk -t arm64-v8a -o ../app/src/main/jniLibs build --release -p dawngasm-app --lib --features hardware-audio
echo "Built Android arm64-v8a libdawngasm_app.so"
