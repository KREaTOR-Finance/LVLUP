# LEVEL UP Monorepo

Monorepo for the LEVEL UP (`LVLUP`) protocol and Solana mobile app.

## Workspace Layout

- `programs/` Anchor programs:
  - `mining`
  - `treasury`
  - `staking`
- `apps/mobile` Solana Mobile React Native app (Expo)
- `services/keeper` background automation service
- `packages/sdk` shared TypeScript SDK and protocol types
- `packages/brand` Seeker branding tokens and assets
- `docs` runbooks and architecture docs

## Prerequisites

### WSL2 Ubuntu (required for on-chain + keeper)

Install:

- Rust stable
- Solana CLI
- AVM + Anchor CLI
- Node 20 + pnpm

### Windows (mobile app)

Install:

- Node 20+
- pnpm 9+
- Android Studio / emulator for app testing

## Quick Start

1. Copy environment file:

```bash
cp .env.example .env
```

2. Install JS deps:

```bash
pnpm install
```

3. Build everything:

```bash
pnpm build
```

4. Run development watchers:

```bash
pnpm dev
```

## Root Commands

- `pnpm dev` run all package dev scripts in parallel
- `pnpm build` build all packages
- `pnpm test` run tests across all packages
- `pnpm lint` lint all packages

## Protocol Rules (MVP Defaults)

- 60s 5x5 mining rounds
- Winner: SOL refund + 10% LVLUP bonus
- Losers: base LVLUP reward, SOL to treasury
- Treasury split: 50% liquidity reserve / 50% SKR staking fund
- LVLUP staking earns SKR (yield only)
- Liquidity trigger at $100,000 reserve, pair with 10% LVLUP supply

