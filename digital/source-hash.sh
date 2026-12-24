#!/usr/bin/env bash
# Hash the complete set of contract sources and the locked build inputs.
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C
{
  printf '%s\n' digital/Cargo.toml digital/Cargo.lock digital/legacy-info/Cargo.toml digital/check.sh scripts/Dockerfile.check
  find digital/src digital/legacy-info/src -type f -name '*.rs'
} | sort | xargs sha256sum | sha256sum | cut -d' ' -f1
