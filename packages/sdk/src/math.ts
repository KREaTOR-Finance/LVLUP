import { BPS_DENOMINATOR } from "./constants.js";

export function computeLevel(xpTotal: number, levelStepXp = 100): number {
  if (levelStepXp <= 0) return 0;
  return Math.floor(xpTotal / levelStepXp);
}

export function computeMultiplierBps(
  level: number,
  perLevelBps = 1000,
  maxMultiplierBps = 30000
): number {
  const multiplier = 10000 + level * perLevelBps;
  return Math.min(maxMultiplierBps, multiplier);
}

export function applyWinnerBonus(baseReward: bigint, winnerBonusBps = 1000): bigint {
  return (baseReward * BigInt(BPS_DENOMINATOR + winnerBonusBps)) / BigInt(BPS_DENOMINATOR);
}

export function splitFiftyFifty(amount: bigint): { liquidity: bigint; skrFund: bigint } {
  const liquidity = amount / 2n;
  const skrFund = amount - liquidity;
  return { liquidity, skrFund };
}

