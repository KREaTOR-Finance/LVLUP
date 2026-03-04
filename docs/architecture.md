# LEVEL UP Architecture

## Components

1. **Mining Program (`programs/mining`)**
   - 60-second rounds
   - 5x5 block selection
   - Winner: SOL refund + 10% LVLUP bonus
   - Loser: base LVLUP, SOL retained for treasury ingest

2. **Treasury Program (`programs/treasury`)**
   - Ingests loser SOL
   - Splits 50/50:
     - Liquidity reserve
     - SKR staking fund
   - Tracks SKR principal and yield separately (yield-only payout policy)
   - Triggers liquidity event when reserve >= $100k equivalent

3. **Staking Program (`programs/staking`)**
   - Stake/unstake LVLUP
   - Distributes SKR rewards
   - Level multiplier model: `1 + 0.1 * level` with cap
   - Mining authority syncs XP/levels

4. **Mobile App (`apps/mobile`)**
   - Mine / Stake / Vault / Profile screens
   - Solana Mobile Wallet Adapter integration
   - Seeker (black raven) brand system

5. **Keeper (`services/keeper`)**
   - Round scheduling/settlement jobs
   - Treasury swap/stake/harvest jobs
   - Liquidity threshold sentinel

6. **SDK (`packages/sdk`)**
   - Shared protocol types
   - Client wrappers for program PDAs/state parsing

