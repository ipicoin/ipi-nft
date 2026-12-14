#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-check}
case "$mode" in check|format|schema|preview|preview-schema) ;; *) echo 'Usage: scripts/rust.sh [check|format|schema|preview|preview-schema]' >&2; exit 1 ;; esac
docker build --platform linux/amd64 -t ipi-nft-rust-check:0.17.0 -f scripts/Dockerfile.check scripts
docker run --rm --platform linux/amd64 \
  --mount "type=bind,source=$PWD,target=/code" \
  --mount type=volume,source=ipi_nft_native_017_target,target=/target \
  --mount type=volume,source=ipi_nft_optimizer_017_registry,target=/usr/local/cargo/registry \
  --env CARGO_TARGET_DIR=/target --entrypoint sh ipi-nft-rust-check:0.17.0 -ec '
    case "$1" in
      check)
        cargo fmt --all -- --check
        cargo fmt --manifest-path tools/wasm-tests/Cargo.toml -- --check
        cargo clippy --workspace --all-targets --locked -- -D warnings
        cargo test --workspace --locked
        ;;
      format)
        cargo fmt --all
        cargo fmt --manifest-path tools/wasm-tests/Cargo.toml
        ;;
      schema)
        cargo run --locked -p ipi-nft --example schema
        chown -R "$2:$3" schema
        ;;
      preview)
        cargo fmt --all -- --check
        cargo clippy -p ipi-nft --all-targets --features lookup-preview --locked -- -D warnings
        cargo test -p ipi-nft --features lookup-preview --locked
        cargo build -p ipi-nft --lib --release --features lookup-preview --locked --target wasm32-unknown-unknown
        mkdir -p /code/artifacts/lookup-preview
        chown "$2:$3" /code/artifacts/lookup-preview
        artifact=/code/artifacts/lookup-preview/ipi_nft_lookup_preview.wasm
        wasm-opt -Oz --converge /target/wasm32-unknown-unknown/release/ipi_nft.wasm -o "$artifact"
        if [ "$(wc -c < "$artifact")" -gt 819200 ]; then
          echo "Preview exceeds the IPI decoded Wasm limit of 819200 bytes" >&2
          exit 1
        fi
        chown "$2:$3" "$artifact"
        ;;
      preview-schema)
        cargo run --locked -p ipi-nft --features lookup-preview --example schema_lookup_preview
        chown -R "$2:$3" previews/issuance-lookup/schema
        ;;
    esac
  ' sh "$mode" "$(id -u)" "$(id -g)"
