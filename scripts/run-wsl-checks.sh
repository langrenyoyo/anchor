#!/usr/bin/env bash
set -euo pipefail

# shellcheck disable=SC1091
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/wsl-env.sh"

cd "$ROOT_DIR"

echo "anchor: $(anchor --version)"
echo "solana: $(solana --version)"
echo "cargo:  $(cargo --version)"

bash scripts/verify-config.sh
