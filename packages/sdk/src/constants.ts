import type { ProtocolConfig } from "./types.js";

export const LAMPORTS_PER_SOL = 1_000_000_000n;
export const GRID_BLOCK_COUNT = 25;
export const DEFAULT_ROUND_SECONDS = 60;
export const BPS_DENOMINATOR = 10_000;
export const DEFAULT_LEVEL_MULTIPLIER_BPS = 1_000;
export const DEFAULT_MAX_MULTIPLIER_BPS = 30_000;

export const DEFAULT_PROTOCOL_CONFIG: ProtocolConfig = {
  cluster: "devnet",
  rpcUrl: process.env.SOLANA_RPC_URL ?? "https://api.devnet.solana.com",
  wsUrl: process.env.SOLANA_WS_URL ?? "wss://api.devnet.solana.com",
  miningProgramId:
    process.env.MINING_PROGRAM_ID ?? "So11111111111111111111111111111111111111112",
  treasuryProgramId:
    process.env.TREASURY_PROGRAM_ID ??
    "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
  stakingProgramId:
    process.env.STAKING_PROGRAM_ID ??
    "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
  lvlupMint: process.env.LVLUP_MINT ?? "11111111111111111111111111111111",
  skrMint: process.env.SKR_MINT ?? "11111111111111111111111111111111"
};

