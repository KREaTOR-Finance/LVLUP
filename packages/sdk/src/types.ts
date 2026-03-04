export type RoundState = {
  roundId: bigint;
  startTs: number;
  endTs: number;
  winningBlock: number | null;
  settled: boolean;
  totalStakeLamports: bigint;
  playerCount: number;
};

export type PlayerRoundState = {
  player: string;
  round: string;
  selectedBlocks: number[];
  lamportsPerBlock: bigint;
  totalStakedLamports: bigint;
  won: boolean;
  claimed: boolean;
  lvlupRewardEarned: bigint;
  solRefundLamports: bigint;
  xpDelta: number;
};

export type TreasuryState = {
  liquidityReserveLamports: bigint;
  skrStakingFundLamports: bigint;
  skrPrincipalStaked: bigint;
  skrYieldUnallocated: bigint;
  liquidityTriggered: boolean;
  lastProcessedRound: bigint;
};

export type StakerState = {
  user: string;
  stakedLvlup: bigint;
  xpTotal: number;
  level: number;
  multiplierBps: number;
  pendingSkr: bigint;
};

export type ProtocolConfig = {
  cluster: "devnet" | "mainnet-beta" | "testnet" | "localnet";
  rpcUrl: string;
  wsUrl?: string;
  miningProgramId: string;
  treasuryProgramId: string;
  stakingProgramId: string;
  lvlupMint: string;
  skrMint: string;
};

export type KeeperJobResult = {
  name: string;
  ok: boolean;
  txSig?: string;
  message?: string;
};

