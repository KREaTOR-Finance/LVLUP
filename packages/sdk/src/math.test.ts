import { describe, expect, it } from "vitest";
import {
  applyWinnerBonus,
  computeLevel,
  computeMultiplierBps,
  splitFiftyFifty
} from "./math.js";

describe("sdk math", () => {
  it("computes levels by xp step", () => {
    expect(computeLevel(0)).toBe(0);
    expect(computeLevel(99)).toBe(0);
    expect(computeLevel(100)).toBe(1);
    expect(computeLevel(255)).toBe(2);
  });

  it("caps multiplier bps", () => {
    expect(computeMultiplierBps(0)).toBe(10000);
    expect(computeMultiplierBps(2)).toBe(12000);
    expect(computeMultiplierBps(99)).toBe(30000);
  });

  it("applies winner bonus", () => {
    expect(applyWinnerBonus(1000n, 1000)).toBe(1100n);
  });

  it("splits amount 50/50 with remainder to skr side", () => {
    expect(splitFiftyFifty(10n)).toEqual({ liquidity: 5n, skrFund: 5n });
    expect(splitFiftyFifty(11n)).toEqual({ liquidity: 5n, skrFund: 6n });
  });
});

