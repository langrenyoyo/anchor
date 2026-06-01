#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/wsl-env.sh"

cd "$ROOT_DIR"
cargo run -p devnet_cli -- "$@"
