import { PublicKey } from "@solana/web3.js";
import { BaseClient } from "./base.js";
import type { StakerState } from "../types.js";

export class StakingClient extends BaseClient {
  deriveGlobalStatePda(configPda: PublicKey): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("staking-global"), configPda.toBuffer()],
      this.stakingProgramId
    );
    return pda;
  }

  deriveUserStakePda(globalStatePda: PublicKey, user: PublicKey): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user-stake"), globalStatePda.toBuffer(), user.toBuffer()],
      this.stakingProgramId
    );
    return pda;
  }

  async getUserStake(_userStakePda: PublicKey): Promise<StakerState | null> {
    void _userStakePda;
    return null;
  }
}
