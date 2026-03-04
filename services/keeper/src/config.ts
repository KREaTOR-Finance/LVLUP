import { z } from "zod";

const envSchema = z.object({
  SOLANA_RPC_URL: z.string().url().default("https://api.devnet.solana.com"),
  SOLANA_WS_URL: z.string().url().default("wss://api.devnet.solana.com"),
  SOLANA_CLUSTER: z
    .enum(["devnet", "mainnet-beta", "testnet", "localnet"])
    .default("devnet"),
  MINING_PROGRAM_ID: z
    .string()
    .default("So11111111111111111111111111111111111111112"),
  TREASURY_PROGRAM_ID: z
    .string()
    .default("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
  STAKING_PROGRAM_ID: z
    .string()
    .default("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"),
  LVLUP_MINT: z.string().default("11111111111111111111111111111111"),
  SKR_MINT: z.string().default("11111111111111111111111111111111"),
  KEEPER_POLL_MS: z.coerce.number().default(5000),
  KEEPER_SETTLE_INTERVAL_MS: z.coerce.number().default(10000),
  KEEPER_HARVEST_INTERVAL_MS: z.coerce.number().default(3600000),
  LIQUIDITY_TRIGGER_USD_CENTS: z.coerce.number().default(10_000_000)
});

export type KeeperConfig = z.infer<typeof envSchema>;

export function loadKeeperConfig(): KeeperConfig {
  return envSchema.parse(process.env);
}

