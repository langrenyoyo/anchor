#!/usr/bin/env bash
set -euo pipefail

if [[ -f "$HOME/.cargo/env" ]]; then
  # shellcheck disable=SC1090
  source "$HOME/.cargo/env"
fi

export PATH="$HOME/.local/share/solana/install/active_release/bin:$HOME/.cargo/bin:$HOME/.avm/bin:$PATH"

SOLANA_VERSION="v1.18.26"
ANCHOR_VERSION="0.30.1"

echo "Installing Solana CLI ${SOLANA_VERSION}..."
sh -c "$(curl -sSfL https://release.anza.xyz/${SOLANA_VERSION}/install)"

export PATH="$HOME/.local/share/solana/install/active_release/bin:$HOME/.cargo/bin:$HOME/.avm/bin:$PATH"

if ! command -v avm >/dev/null 2>&1; then
  cargo install --git https://github.com/solana-foundation/anchor avm --tag v1.0.1 --locked
fi

echo "Installing Anchor CLI ${ANCHOR_VERSION} via avm..."
avm install "${ANCHOR_VERSION}"
avm use "${ANCHOR_VERSION}"

echo "solana: $(solana --version)"
echo "anchor: $(anchor --version)"
