import { PublicKey } from "@solana/web3.js";
import { BaseClient } from "./base.js";
import type { PlayerRoundState, RoundState } from "../types.js";

export class MiningClient extends BaseClient {
  deriveRoundPda(configPda: PublicKey, roundId: bigint): PublicKey {
    const roundIdLe = Buffer.alloc(8);
    roundIdLe.writeBigUInt64LE(roundId);
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("round"), configPda.toBuffer(), roundIdLe],
      this.miningProgramId
    );
    return pda;
  }

  // Placeholder parser until IDL generation is wired.
  async getRoundState(_roundPda: PublicKey): Promise<RoundState | null> {
    void _roundPda;
    return null;
  }

  async getPlayerRoundState(
    _roundPda: PublicKey,
    _player: PublicKey
  ): Promise<PlayerRoundState | null> {
    void _roundPda;
    void _player;
    return null;
  }
}
