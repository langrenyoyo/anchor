#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--cfg procmacro2_semver_exempt"

anchor build --no-idl -- -- --locked
