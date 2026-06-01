#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"

mkdir -p .localnet
if [[ ! -f .localnet/payer.json ]]; then
    solana-keygen new --no-bip39-passphrase --force -o .localnet/payer.json >/dev/null
fi
solana-keygen new --no-bip39-passphrase --force -o .localnet/buffer.json >/dev/null
mkdir -p "$HOME/.config/solana"
cp .localnet/payer.json "$HOME/.config/solana/id.json"
solana config set --url http://127.0.0.1:8899 --keypair "$HOME/.config/solana/id.json" >/dev/null

solana --url http://127.0.0.1:8899 airdrop 10 .localnet/payer.json
solana --url http://127.0.0.1:8899 program deploy \
    --buffer .localnet/buffer.json \
    --program-id target/deploy/token_release-keypair.json \
    --keypair .localnet/payer.json \
    --fee-payer .localnet/payer.json \
    --upgrade-authority .localnet/payer.json \
    target/deploy/token_release.so

solana --url http://127.0.0.1:8899 program show \
    "$(solana-keygen pubkey target/deploy/token_release-keypair.json)"
