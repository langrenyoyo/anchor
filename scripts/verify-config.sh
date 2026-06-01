#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

PROGRAM_NAME="token_release"
LIB_PATH="programs/token_release/src/lib.rs"
ANCHOR_TOML="Anchor.toml"
DEPLOY_KEYPAIR="target/deploy/token_release-keypair.json"

extract_program_id() {
    local section="$1"
    awk -v section="$section" -F'"' '
        $0 == "[" section "]" { in_section = 1; next }
        /^\[/ { in_section = 0 }
        in_section && $0 ~ /^[[:space:]]*token_release[[:space:]]*=/ { print $2; exit }
    ' "$ANCHOR_TOML"
}

declare_id="$(
    sed -n 's/^declare_id!("\([^"]*\)").*/\1/p' "$LIB_PATH" | head -n 1
)"
localnet_id="$(extract_program_id "programs.localnet")"
devnet_id="$(extract_program_id "programs.devnet")"

if [[ -z "$declare_id" ]]; then
    echo "Could not read declare_id! from $LIB_PATH" >&2
    exit 1
fi

if [[ -z "$localnet_id" ]]; then
    echo "Could not read [programs.localnet].$PROGRAM_NAME from $ANCHOR_TOML" >&2
    exit 1
fi

if [[ -z "$devnet_id" ]]; then
    echo "Could not read [programs.devnet].$PROGRAM_NAME from $ANCHOR_TOML" >&2
    exit 1
fi

echo "declare_id!:      $declare_id"
echo "localnet config:  $localnet_id"
echo "devnet config:    $devnet_id"

if [[ "$declare_id" != "$localnet_id" ]]; then
    echo "Mismatch between declare_id! and [programs.localnet].$PROGRAM_NAME" >&2
    exit 1
fi

if [[ "$declare_id" != "$devnet_id" ]]; then
    echo "Mismatch between declare_id! and [programs.devnet].$PROGRAM_NAME" >&2
    exit 1
fi

echo "Program IDs are in sync."

if [[ -f "$DEPLOY_KEYPAIR" ]]; then
    deploy_keypair_id="$(solana-keygen pubkey "$DEPLOY_KEYPAIR" 2>/dev/null || true)"
    if [[ -z "$deploy_keypair_id" ]]; then
        echo "Could not read deploy keypair pubkey from $DEPLOY_KEYPAIR" >&2
        exit 1
    fi

    echo "deploy keypair:    $deploy_keypair_id"
    if [[ "$declare_id" != "$deploy_keypair_id" ]]; then
        echo "Mismatch between declare_id! and $DEPLOY_KEYPAIR" >&2
        exit 1
    fi
fi
