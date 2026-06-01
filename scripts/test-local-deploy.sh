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

rm -rf .localnet/ledger
solana-test-validator --reset --ledger .localnet/ledger > .localnet/validator.log 2>&1 &
VALIDATOR_PID=$!

cleanup() {
    kill "$VALIDATOR_PID" >/dev/null 2>&1 || true
    wait "$VALIDATOR_PID" >/dev/null 2>&1 || true
}
trap cleanup EXIT

for _ in {1..60}; do
    if solana --url http://127.0.0.1:8899 cluster-version >/dev/null 2>&1; then
        break
    fi
    sleep 2
done

solana --url http://127.0.0.1:8899 cluster-version
solana --url http://127.0.0.1:8899 airdrop 10 .localnet/payer.json
solana --url http://127.0.0.1:8899 program deploy \
    --buffer .localnet/buffer.json \
    --program-id target/deploy/token_release-keypair.json \
    --keypair .localnet/payer.json \
    --fee-payer .localnet/payer.json \
    --upgrade-authority .localnet/payer.json \
    target/deploy/token_release.so

PROGRAM_ID="$(solana-keygen pubkey target/deploy/token_release-keypair.json)"
solana --url http://127.0.0.1:8899 program show "$PROGRAM_ID"
