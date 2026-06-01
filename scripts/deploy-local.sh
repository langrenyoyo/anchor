#!/usr/bin/env bash
set -euo pipefail

# shellcheck disable=SC1091
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/localnet-env.sh"

cd "$ROOT_DIR"

verify_deploy_program_keypair

if [[ ! -f "$PAYER_KEYPAIR" ]]; then
    solana-keygen new --no-bip39-passphrase --force -o "$PAYER_KEYPAIR" >/dev/null
fi
solana-keygen new --no-bip39-passphrase --force -o "$BUFFER_KEYPAIR" >/dev/null
solana config set --config "$LOCALNET_SOLANA_CONFIG" --url "$SOLANA_URL" --keypair "$PAYER_KEYPAIR" >/dev/null

solana --config "$LOCALNET_SOLANA_CONFIG" airdrop 10
solana --config "$LOCALNET_SOLANA_CONFIG" program deploy \
    --buffer "$BUFFER_KEYPAIR" \
    --program-id "$PROGRAM_KEYPAIR" \
    --keypair "$PAYER_KEYPAIR" \
    --fee-payer "$PAYER_KEYPAIR" \
    --upgrade-authority "$PAYER_KEYPAIR" \
    "$PROGRAM_SO"

solana --config "$LOCALNET_SOLANA_CONFIG" program show \
    "$(solana-keygen pubkey "$PROGRAM_KEYPAIR")"
