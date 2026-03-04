# Testing Checklist

## Program Unit Checks

- [ ] Winner reward includes 10% LVLUP bonus.
- [ ] Loser SOL split remains exact at 50/50 accounting.
- [ ] Staking multiplier increases linearly and respects cap.

## Integration Checks

- [ ] Mining ingest updates treasury buckets.
- [ ] Treasury funding updates staking reward pool.
- [ ] Liquidity trigger only executes once at threshold.

## Mobile Checks

- [ ] Wallet connect/disconnect flow.
- [ ] Mine tab block select and round simulation.
- [ ] Stake tab stake/unstake/claim actions.
- [ ] Vault tab reserve progress and labels.

## Keeper Checks

- [ ] Jobs execute on schedule.
- [ ] Failed jobs are logged as errors.
- [ ] Recovery/retry behavior works after transient failures.

