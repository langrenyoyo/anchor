#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/localnet-env.sh"

cd "$ROOT_DIR"

ensure_keypair() {
  local keypair_path="$1"
  if [[ ! -f "$keypair_path" ]]; then
    solana-keygen new --no-bip39-passphrase --force -o "$keypair_path" >/dev/null
  fi
}

wait_for_validator() {
  for _ in {1..60}; do
    if solana --url "$SOLANA_URL" cluster-version >/dev/null 2>&1; then
      return 0
    fi
    sleep 2
  done

  echo "Local validator did not become ready in time." >&2
  return 1
}

bash scripts/verify-config.sh
bash scripts/build.sh
verify_deploy_program_keypair

ensure_keypair "$PAYER_KEYPAIR"
solana-keygen new --no-bip39-passphrase --force -o "$BUFFER_KEYPAIR" >/dev/null
solana config set --config "$LOCALNET_SOLANA_CONFIG" --url "$SOLANA_URL" --keypair "$PAYER_KEYPAIR" >/dev/null

rm -rf "$LOCALNET_LEDGER_DIR"
rm -f "$LOCALNET_LOG_FILE"

solana-test-validator --reset --ledger "$LOCALNET_LEDGER_DIR" >"$LOCALNET_LOG_FILE" 2>&1 &
VALIDATOR_PID=$!

cleanup() {
  kill "$VALIDATOR_PID" >/dev/null 2>&1 || true
  wait "$VALIDATOR_PID" >/dev/null 2>&1 || true
}
trap cleanup EXIT

wait_for_validator

echo "validator: $(solana --config "$LOCALNET_SOLANA_CONFIG" cluster-version)"
solana --config "$LOCALNET_SOLANA_CONFIG" airdrop 10

DEPLOY_OUTPUT="$(
  solana --config "$LOCALNET_SOLANA_CONFIG" program deploy \
    --buffer "$BUFFER_KEYPAIR" \
    --program-id "$PROGRAM_KEYPAIR" \
    --keypair "$PAYER_KEYPAIR" \
    --fee-payer "$PAYER_KEYPAIR" \
    --upgrade-authority "$PAYER_KEYPAIR" \
    "$PROGRAM_SO"
)"
echo "$DEPLOY_OUTPUT"

PROGRAM_ID="$(solana-keygen pubkey "$PROGRAM_KEYPAIR")"
PROGRAM_SHOW_OUTPUT="$(solana --config "$LOCALNET_SOLANA_CONFIG" program show "$PROGRAM_ID")"
echo "$PROGRAM_SHOW_OUTPUT"

if ! grep -q "$PROGRAM_ID" <<<"$PROGRAM_SHOW_OUTPUT"; then
  echo "Deployed program id was not returned by solana program show." >&2
  exit 1
fi

if ! grep -q "Authority: $(solana-keygen pubkey "$PAYER_KEYPAIR")" <<<"$PROGRAM_SHOW_OUTPUT"; then
  echo "Upgrade authority does not match the local payer keypair." >&2
  exit 1
fi

echo "Local deployment rehearsal completed for program $PROGRAM_ID"
