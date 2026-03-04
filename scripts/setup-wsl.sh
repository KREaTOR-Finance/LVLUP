#!/usr/bin/env bash
set -euo pipefail

# Rust
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi
rustup default stable

# Solana CLI
if ! command -v solana >/dev/null 2>&1; then
  sh -c "$(curl -sSfL https://release.solana.com/v1.18.26/install)"
fi

# Node 20
if ! command -v node >/dev/null 2>&1; then
  curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
  sudo apt-get install -y nodejs
fi

# pnpm
if ! command -v pnpm >/dev/null 2>&1; then
  npm install -g pnpm@9
fi

# AVM + Anchor
if ! command -v avm >/dev/null 2>&1; then
  cargo install --git https://github.com/coral-xyz/anchor avm --locked
fi
avm install latest
avm use latest

echo "WSL setup complete."