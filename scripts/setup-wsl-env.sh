#!/usr/bin/env bash
set -euo pipefail

export DEBIAN_FRONTEND=noninteractive

apt-get update
apt-get install -y \
  ca-certificates \
  curl \
  git \
  build-essential \
  pkg-config \
  libssl-dev \
  libudev-dev \
  llvm \
  libclang-dev \
  make \
  protobuf-compiler \
  xz-utils

# Official Solana quick installer for Linux/WSL. It installs Rust, Solana CLI,
# Anchor CLI, Node.js, Yarn, and related developer tooling into the Linux user
# environment.
curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash

if [[ -f "$HOME/.cargo/env" ]]; then
  # shellcheck disable=SC1090
  source "$HOME/.cargo/env"
fi

export PATH="$HOME/.local/share/solana/install/active_release/bin:$HOME/.avm/bin:$PATH"

rustc --version
solana --version
anchor --version
node --version
yarn --version
