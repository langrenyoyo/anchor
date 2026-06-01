#!/usr/bin/env bash
set -euo pipefail

# shellcheck disable=SC1091
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/wsl-env.sh"

echo "PATH=$PATH"
echo "which solana: $(command -v solana || true)"
echo "which anchor: $(command -v anchor || true)"
echo "which avm: $(command -v avm || true)"
echo "solana version: $(solana --version 2>/dev/null || true)"
echo "avm version: $(avm --version 2>/dev/null || true)"
echo "avm list:"
avm list || true
echo "active_release:"
ls -l "$HOME/.local/share/solana/install" || true
echo "active solana bin:"
ls -l "$HOME/.local/share/solana/install/active_release/bin" || true
