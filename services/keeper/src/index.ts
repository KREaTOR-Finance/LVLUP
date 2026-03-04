import "dotenv/config";
import { loadKeeperConfig } from "./config.js";
import { runLiquiditySentinel } from "./jobs/liquiditySentinel.js";
import { runRoundScheduler } from "./jobs/roundScheduler.js";
import { runTreasurySwapStakeJob, runYieldHarvestJob } from "./jobs/treasuryJobs.js";
import { logger } from "./logger.js";

const config = loadKeeperConfig();

async function runJob(name: string, work: () => Promise<{ ok: boolean; message?: string }>) {
  try {
    const result = await work();
    if (result.ok) {
      logger.info({ name, message: result.message }, "job-complete");
    } else {
      logger.warn({ name, message: result.message }, "job-failed");
    }
  } catch (error) {
    logger.error({ name, error }, "job-crashed");
  }
}

async function bootstrap() {
  logger.info({ config }, "keeper-start");

  setInterval(() => {
    void runJob("round-scheduler", runRoundScheduler);
  }, config.KEEPER_POLL_MS);

  setInterval(() => {
    void runJob("treasury-swap-stake", runTreasurySwapStakeJob);
  }, config.KEEPER_SETTLE_INTERVAL_MS);

  setInterval(() => {
    void runJob("yield-harvest", runYieldHarvestJob);
  }, config.KEEPER_HARVEST_INTERVAL_MS);

  setInterval(() => {
    void runJob("liquidity-sentinel", runLiquiditySentinel);
  }, config.KEEPER_SETTLE_INTERVAL_MS);
}

void bootstrap();

