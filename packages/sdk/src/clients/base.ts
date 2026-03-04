import { Connection, PublicKey } from "@solana/web3.js";
import type { ProtocolConfig } from "../types.js";

export class BaseClient {
  readonly connection: Connection;
  readonly config: ProtocolConfig;
  readonly miningProgramId: PublicKey;
  readonly treasuryProgramId: PublicKey;
  readonly stakingProgramId: PublicKey;
  readonly lvlupMint: PublicKey;
  readonly skrMint: PublicKey;

  constructor(config: ProtocolConfig) {
    this.config = config;
    this.connection = new Connection(config.rpcUrl, {
      wsEndpoint: config.wsUrl,
      commitment: "confirmed"
    });
    this.miningProgramId = new PublicKey(config.miningProgramId);
    this.treasuryProgramId = new PublicKey(config.treasuryProgramId);
    this.stakingProgramId = new PublicKey(config.stakingProgramId);
    this.lvlupMint = new PublicKey(config.lvlupMint);
    this.skrMint = new PublicKey(config.skrMint);
  }
}

