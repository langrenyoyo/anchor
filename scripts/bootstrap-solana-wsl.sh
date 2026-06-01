#!/usr/bin/env bash
set -euo pipefail

if ! command -v curl >/dev/null 2>&1; then
  echo "curl is required before running this script." >&2
  exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
  curl https://sh.rustup.rs -sSf | sh -s -- -y
fi

# shellcheck disable=SC1090
source "$HOME/.cargo/env"

if ! command -v solana >/dev/null 2>&1 || ! command -v anchor >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash
fi

export PATH="$HOME/.local/share/solana/install/active_release/bin:$HOME/.avm/bin:$PATH"

echo "rustc:   $(rustc --version)"
echo "cargo:   $(cargo --version)"
echo "solana:  $(solana --version)"
echo "anchor:  $(anchor --version)"

