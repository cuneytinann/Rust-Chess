#!/bin/sh
# Builds l1.wasm and l2.wasm from l1.rs and l2.rs.
# Needs: rustup target add wasm32-unknown-unknown
# SYSROOT=<dir> uses a locally built core instead (see README).
cd "$(dirname "$0")" || exit 1
for x in l1 l2; do
  rustc --edition 2021 --crate-type cdylib --target wasm32-unknown-unknown ${SYSROOT:+--sysroot "$SYSROOT"} \
    -C opt-level=z -C panic=abort -C lto -C codegen-units=1 -C strip=symbols "$x.rs" -o "$x.wasm" || exit 1
done
wc -c l1.wasm l2.wasm
