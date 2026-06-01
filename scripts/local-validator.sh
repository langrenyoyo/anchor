#!/usr/bin/env bash
set -euo pipefail

# shellcheck disable=SC1091
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/localnet-env.sh"

cd "$ROOT_DIR"

exec solana-test-validator --reset --ledger "$LOCALNET_LEDGER_DIR"
