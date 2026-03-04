import type { KeeperJobResult } from "@lvlup/sdk";
import { logger } from "../logger.js";

export async function runRoundScheduler(): Promise<KeeperJobResult> {
  // TODO: wire to mining program start_round + settle_round with Switchboard proof flow.
  logger.debug("round-scheduler tick");
  return {
    name: "round-scheduler",
    ok: true,
    message: "No-op stub executed."
  };
}

