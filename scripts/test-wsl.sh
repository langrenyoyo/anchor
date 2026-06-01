#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/wsl-env.sh"

cd "$ROOT_DIR"

echo "anchor: $(anchor --version)"
echo "solana: $(solana --version)"
echo "cargo:  $(cargo --version)"

bash scripts/verify-config.sh
bash scripts/build.sh
cargo test --quiet
