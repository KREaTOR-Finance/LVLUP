import type { KeeperJobResult } from "@lvlup/sdk";
import { logger } from "../logger.js";

export async function runTreasurySwapStakeJob(): Promise<KeeperJobResult> {
  // TODO: Jupiter swap (SOL->SKR) and guardian stake CPI trigger.
  logger.debug("treasury swap/stake tick");
  return {
    name: "treasury-swap-stake",
    ok: true,
    message: "No-op stub executed."
  };
}

export async function runYieldHarvestJob(): Promise<KeeperJobResult> {
  // TODO: claim SKR yield and fund staking reward vault.
  logger.debug("yield-harvest tick");
  return {
    name: "yield-harvest",
    ok: true,
    message: "No-op stub executed."
  };
}

