#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"

mkdir -p .localnet
exec solana-test-validator --reset --ledger .localnet/ledger
