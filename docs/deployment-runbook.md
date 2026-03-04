# Deployment Runbook

## 1. Environment Setup

1. Install Solana CLI and Anchor in WSL2 Ubuntu.
2. Set `solana config set --url devnet`.
3. Copy `.env.example` to `.env` and fill program IDs/mints.

## 2. Build

```bash
pnpm install
pnpm build
```

## 3. Program Deploy Order

1. Deploy `staking`
2. Deploy `treasury`
3. Deploy `mining`

Reason: mining config references treasury/staking authorities.

## 4. Initialize State

1. Initialize staking config + global state.
2. Initialize treasury config + treasury state.
3. Initialize mining config.

## 5. Keeper Startup

```bash
pnpm --filter @lvlup/keeper dev
```

Validate logs:
- round scheduler ticks
- treasury jobs ticks
- liquidity sentinel ticks

## 6. Mobile Smoke

```bash
pnpm --filter @lvlup/mobile dev
```

Verify:
- wallet connect prompt
- Mine tab interaction
- Stake tab calculations
- Vault progress displays

