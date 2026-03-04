import { describe, expect, it } from "vitest";
import { loadKeeperConfig } from "./config.js";

describe("keeper config", () => {
  it("loads defaults", () => {
    const cfg = loadKeeperConfig();
    expect(cfg.SOLANA_CLUSTER).toBe("devnet");
    expect(cfg.KEEPER_POLL_MS).toBeGreaterThan(0);
  });
});

