#!/usr/bin/env bash
# Membangkitkan binding Kotlin UniFFI dari pustaka Rust yang sudah dibangun.
# Pemakaian (dari akar repo):
#   cargo build -p rama-ffi
#   android/core-bridge/scripts/gen-uniffi.sh
# Hasil ditulis ke android/core-bridge/build/generated/uniffi/kotlin dan
# didaftarkan otomatis oleh core-bridge/build.gradle.kts (Variant API).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

cargo build --locked -p rama-ffi
OUT="android/core-bridge/build/generated/uniffi/kotlin"
cargo run --locked -p uniffi-bindgen -- generate \
  --library target/debug/librama_ffi.so \
  --language kotlin \
  --out-dir "$OUT"
echo "Binding UniFFI ditulis ke $OUT"
