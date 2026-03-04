import { PublicKey } from "@solana/web3.js";
import { BaseClient } from "./base.js";
import type { TreasuryState } from "../types.js";

export class TreasuryClient extends BaseClient {
  deriveTreasuryStatePda(configPda: PublicKey): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("treasury-state"), configPda.toBuffer()],
      this.treasuryProgramId
    );
    return pda;
  }

  async getTreasuryState(_treasuryStatePda: PublicKey): Promise<TreasuryState | null> {
    void _treasuryStatePda;
    return null;
  }
}
