import { DEFAULT_PROTOCOL_CONFIG } from "@lvlup/sdk";
import { Connection, PublicKey } from "@solana/web3.js";

const connection = new Connection(DEFAULT_PROTOCOL_CONFIG.rpcUrl, "confirmed");

export type MinePreview = {
  baseLvlup: number;
  winnerLvlup: number;
  solAtRisk: number;
};

export class ProtocolService {
  static getConnection() {
    return connection;
  }

  static getProgramIds() {
    return {
      mining: new PublicKey(DEFAULT_PROTOCOL_CONFIG.miningProgramId),
      treasury: new PublicKey(DEFAULT_PROTOCOL_CONFIG.treasuryProgramId),
      staking: new PublicKey(DEFAULT_PROTOCOL_CONFIG.stakingProgramId)
    };
  }

  static getMinePreview(blockCount: number, solPerBlock: number): MinePreview {
    const solAtRisk = blockCount * solPerBlock;
    const baseLvlup = solAtRisk * 1000;
    return {
      baseLvlup,
      winnerLvlup: baseLvlup * 1.1,
      solAtRisk
    };
  }

  static async fetchVaultStats() {
    // Placeholder values until account decode is wired via IDLs.
    return {
      liquidityReserveSol: 0,
      skrStakingFundSol: 0,
      skrPrincipal: 0,
      skrYieldPending: 0,
      liquidityTargetUsd: 100_000
    };
  }

  static async fetchUserProfile() {
    return {
      level: 0,
      xp: 0,
      roundsPlayed: 0,
      wins: 0,
      lvlupMined: 0,
      skrClaimed: 0
    };
  }
}

