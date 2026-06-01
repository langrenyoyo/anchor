#!/usr/bin/env bash
set -euo pipefail

# shellcheck disable=SC1091
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/wsl-env.sh"

export SOLANA_URL="${SOLANA_URL:-http://127.0.0.1:8899}"
export LOCALNET_DIR="${LOCALNET_DIR:-$ROOT_DIR/.localnet}"
export LOCALNET_LEDGER_DIR="${LOCALNET_LEDGER_DIR:-$LOCALNET_DIR/ledger}"
export LOCALNET_LOG_FILE="${LOCALNET_LOG_FILE:-$LOCALNET_DIR/validator.log}"
export LOCALNET_SOLANA_CONFIG="${LOCALNET_SOLANA_CONFIG:-$LOCALNET_DIR/solana-config.yml}"
export PAYER_KEYPAIR="${PAYER_KEYPAIR:-$LOCALNET_DIR/payer.json}"
export BUFFER_KEYPAIR="${BUFFER_KEYPAIR:-$LOCALNET_DIR/buffer.json}"
export PROGRAM_KEYPAIR="${PROGRAM_KEYPAIR:-$ROOT_DIR/target/deploy/token_release-keypair.json}"
export PROGRAM_SO="${PROGRAM_SO:-$ROOT_DIR/target/deploy/token_release.so}"
export PROGRAM_LIB_PATH="${PROGRAM_LIB_PATH:-$ROOT_DIR/programs/token_release/src/lib.rs}"

mkdir -p "$LOCALNET_DIR"

read_declared_program_id() {
  sed -n 's/^declare_id!("\([^"]*\)").*/\1/p' "$PROGRAM_LIB_PATH" | head -n 1
}

verify_deploy_program_keypair() {
  if [[ ! -f "$PROGRAM_KEYPAIR" ]]; then
    echo "Program deploy keypair not found: $PROGRAM_KEYPAIR" >&2
    return 1
  fi

  local declared_program_id
  declared_program_id="$(read_declared_program_id)"
  if [[ -z "$declared_program_id" ]]; then
    echo "Could not read declare_id! from $PROGRAM_LIB_PATH" >&2
    return 1
  fi

  local keypair_program_id
  keypair_program_id="$(solana-keygen pubkey "$PROGRAM_KEYPAIR")"

  if [[ "$declared_program_id" != "$keypair_program_id" ]]; then
    echo "Program id mismatch blocks deployment rehearsal." >&2
    echo "declare_id!:          $declared_program_id" >&2
    echo "deploy keypair pubkey: $keypair_program_id" >&2
    echo "Align the deploy keypair or sync the configured program id before deploying." >&2
    return 1
  fi
}
