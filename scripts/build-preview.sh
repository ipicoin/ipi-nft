#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rm -f artifacts/lookup-preview/release.json
source_before=$(node scripts/release-manifest.mjs --preview --source-digest)
bash scripts/rust.sh preview
bash scripts/test-wasm.sh preview
node scripts/release-manifest.mjs --preview --expect-source-digest "$source_before"
