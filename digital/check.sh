#!/usr/bin/env bash
# Build the standalone market and exercise the exact release bytes in cosmwasm-vm.
set -euo pipefail
cd "$(dirname "$0")/.."
docker build --platform linux/amd64 -t ipi-nft-rust-check:0.17.0 -f scripts/Dockerfile.check scripts
docker run --rm --platform linux/amd64 \
  --mount "type=bind,source=$PWD,target=/code" \
  --mount type=volume,source=ipi_digital_targets,target=/target \
  --mount type=volume,source=ipi_nft_optimizer_017_registry,target=/usr/local/cargo/registry \
  --env CARGO_TARGET_DIR=/target --entrypoint sh ipi-nft-rust-check:0.17.0 -ec '
    cd digital
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    cargo run --locked --example schema
    chown -R "$1:$2" schema
    cargo build --lib --release --locked --target wasm32-unknown-unknown
    mkdir -p artifacts
    wasm-opt -Oz --converge /target/wasm32-unknown-unknown/release/ipi_digital.wasm -o artifacts/ipi_digital.wasm
    test "$(wc -c < artifacts/ipi_digital.wasm)" -le 819200
    chown -R "$1:$2" artifacts
  ' sh "$(id -u)" "$(id -g)"
bash scripts/test-wasm.sh digital
(cd digital/artifacts && sha256sum ipi_digital.wasm | tee checksums.txt)
