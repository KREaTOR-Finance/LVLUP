#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;

declare_id!("So11111111111111111111111111111111111111112");

const BPS_DENOMINATOR: u64 = 10_000;
const LAMPORTS_PER_SOL_U64: u64 = 1_000_000_000;

#[program]
pub mod mining {
    use super::*;

    pub fn initialize_mining_config(
        ctx: Context<InitializeMiningConfig>,
        params: InitializeMiningConfigParams,
    ) -> Result<()> {
        require!(
            params.round_duration_sec >= 30,
            MiningError::InvalidRoundDuration
        );
        require!(
            params.winner_bonus_bps <= BPS_DENOMINATOR as u16,
            MiningError::InvalidBonusBps
        );

        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.lvlup_mint = params.lvlup_mint;
        config.lvlup_rewards_vault = params.lvlup_rewards_vault;
        config.treasury_program = params.treasury_program;
        config.staking_program = params.staking_program;
        config.round_duration_sec = params.round_duration_sec;
        config.base_lvlup_per_sol = params.base_lvlup_per_sol;
        config.winner_bonus_bps = params.winner_bonus_bps;
        config.settle_authority = params.settle_authority;
        config.bump = ctx.bumps.config;

        Ok(())
    }

    pub fn start_round(
        ctx: Context<StartRound>,
        round_id: u64,
        start_ts: i64,
        end_ts: i64,
        vrf_request_id: [u8; 32],
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        require!(end_ts > start_ts, MiningError::InvalidRoundWindow);
        require!(start_ts >= now - 15, MiningError::InvalidRoundWindow);

        let round = &mut ctx.accounts.round;
        round.config = ctx.accounts.config.key();
        round.round_id = round_id;
        round.start_ts = start_ts;
        round.end_ts = end_ts;
        round.winning_block = None;
        round.settled = false;
        round.total_stake_lamports = 0;
        round.player_count = 0;
        round.vrf_request_id = vrf_request_id;
        round.winner_claimed_lamports = 0;
        round.bump = ctx.bumps.round;

        Ok(())
    }

    pub fn enter_round(
        ctx: Context<EnterRound>,
        selected_blocks: Vec<u8>,
        lamports_per_block: u64,
    ) -> Result<()> {
        require!(!selected_blocks.is_empty(), MiningError::NoBlocksSelected);
        require!(
            selected_blocks.len() <= 25,
            MiningError::TooManyBlocksSelected
        );
        require!(lamports_per_block > 0, MiningError::InvalidStakeAmount);
        for block in &selected_blocks {
            require!(*block < 25, MiningError::InvalidBlockIndex);
        }

        let now = Clock::get()?.unix_timestamp;
        let round = &mut ctx.accounts.round;
        require!(now >= round.start_ts, MiningError::RoundNotOpen);
        require!(now < round.end_ts, MiningError::RoundClosed);
        require!(!round.settled, MiningError::RoundAlreadySettled);

        let stake = &mut ctx.accounts.player_round;
        if stake.player == Pubkey::default() {
            stake.player = ctx.accounts.player.key();
            stake.round = round.key();
            round.player_count = round
                .player_count
                .checked_add(1)
                .ok_or(MiningError::MathOverflow)?;
            stake.bump = ctx.bumps.player_round;
        } else {
            require_keys_eq!(stake.player, ctx.accounts.player.key(), MiningError::Unauthorized);
        }

        // Prevent duplicate block entries inside a single instruction call.
        let mut dedup = selected_blocks.clone();
        dedup.sort_unstable();
        dedup.dedup();
        require!(
            dedup.len() == selected_blocks.len(),
            MiningError::DuplicateBlocks
        );

        let round_stake_lamports = lamports_per_block
            .checked_mul(selected_blocks.len() as u64)
            .ok_or(MiningError::MathOverflow)?;

        stake.selected_blocks = selected_blocks;
        stake.lamports_per_block = lamports_per_block;
        stake.total_staked_lamports = round_stake_lamports;
        stake.claimed = false;
        stake.won = false;
        stake.lvlup_reward_earned = 0;
        stake.sol_refund_lamports = 0;
        stake.xp_delta = 0;

        round.total_stake_lamports = round
            .total_stake_lamports
            .checked_add(round_stake_lamports)
            .ok_or(MiningError::MathOverflow)?;

        Ok(())
    }

    pub fn settle_round(
        ctx: Context<SettleRound>,
        winning_block: u8,
        _vrf_proof: Vec<u8>,
    ) -> Result<()> {
        require!(winning_block < 25, MiningError::InvalidBlockIndex);

        let now = Clock::get()?.unix_timestamp;
        let round = &mut ctx.accounts.round;
        require!(now >= round.end_ts, MiningError::RoundStillOpen);
        require!(!round.settled, MiningError::RoundAlreadySettled);

        round.winning_block = Some(winning_block);
        round.settled = true;

        Ok(())
    }

    pub fn claim_round(ctx: Context<ClaimRound>) -> Result<()> {
        let round = &mut ctx.accounts.round;
        let stake = &mut ctx.accounts.player_round;
        let config = &ctx.accounts.config;

        require!(round.settled, MiningError::RoundNotSettled);
        require!(!stake.claimed, MiningError::AlreadyClaimed);
        require_keys_eq!(stake.player, ctx.accounts.player.key(), MiningError::Unauthorized);

        let winning_block = round.winning_block.ok_or(MiningError::RoundNotSettled)?;
        let won = stake.selected_blocks.iter().any(|b| *b == winning_block);
        stake.won = won;

        let mut lvlup_reward =
            compute_base_lvlup_reward(stake.total_staked_lamports, config.base_lvlup_per_sol)?;
        if won {
            lvlup_reward = apply_winner_bonus(lvlup_reward, config.winner_bonus_bps)?;
            stake.sol_refund_lamports = stake.total_staked_lamports;
            round.winner_claimed_lamports = round
                .winner_claimed_lamports
                .checked_add(stake.sol_refund_lamports)
                .ok_or(MiningError::MathOverflow)?;
            stake.xp_delta = 25;
        } else {
            stake.sol_refund_lamports = 0;
            stake.xp_delta = 10;
        }

        stake.lvlup_reward_earned = lvlup_reward;
        stake.claimed = true;

        emit!(RoundClaimed {
            player: stake.player,
            round: round.key(),
            won,
            lvlup_reward,
            sol_refund_lamports: stake.sol_refund_lamports,
            xp_delta: stake.xp_delta,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeMiningConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + MiningConfig::INIT_SPACE,
        seeds = [b"mining-config", admin.key().as_ref()],
        bump
    )]
    pub config: Account<'info, MiningConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(round_id: u64)]
pub struct StartRound<'info> {
    #[account(mut)]
    pub settle_authority: Signer<'info>,
    #[account(
        has_one = settle_authority @ MiningError::Unauthorized,
    )]
    pub config: Account<'info, MiningConfig>,
    #[account(
        init,
        payer = settle_authority,
        space = 8 + RoundState::INIT_SPACE,
        seeds = [b"round", config.key().as_ref(), &round_id.to_le_bytes()],
        bump
    )]
    pub round: Account<'info, RoundState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EnterRound<'info> {
    #[account(mut)]
    pub player: Signer<'info>,
    pub config: Account<'info, MiningConfig>,
    #[account(
        mut,
        has_one = config @ MiningError::InvalidRoundConfig,
    )]
    pub round: Account<'info, RoundState>,
    #[account(
        init_if_needed,
        payer = player,
        space = 8 + PlayerRoundState::INIT_SPACE,
        seeds = [b"player-round", round.key().as_ref(), player.key().as_ref()],
        bump
    )]
    pub player_round: Account<'info, PlayerRoundState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleRound<'info> {
    pub settle_authority: Signer<'info>,
    #[account(
        has_one = settle_authority @ MiningError::Unauthorized,
    )]
    pub config: Account<'info, MiningConfig>,
    #[account(
        mut,
        has_one = config @ MiningError::InvalidRoundConfig,
    )]
    pub round: Account<'info, RoundState>,
}

#[derive(Accounts)]
pub struct ClaimRound<'info> {
    pub player: Signer<'info>,
    pub config: Account<'info, MiningConfig>,
    #[account(
        mut,
        has_one = config @ MiningError::InvalidRoundConfig,
    )]
    pub round: Account<'info, RoundState>,
    #[account(
        mut,
        seeds = [b"player-round", round.key().as_ref(), player.key().as_ref()],
        bump = player_round.bump
    )]
    pub player_round: Account<'info, PlayerRoundState>,
}

#[account]
#[derive(InitSpace)]
pub struct MiningConfig {
    pub admin: Pubkey,
    pub lvlup_mint: Pubkey,
    pub lvlup_rewards_vault: Pubkey,
    pub treasury_program: Pubkey,
    pub staking_program: Pubkey,
    pub round_duration_sec: u64,
    pub base_lvlup_per_sol: u64,
    pub winner_bonus_bps: u16,
    pub settle_authority: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct RoundState {
    pub config: Pubkey,
    pub round_id: u64,
    pub start_ts: i64,
    pub end_ts: i64,
    pub winning_block: Option<u8>,
    pub settled: bool,
    pub total_stake_lamports: u64,
    pub player_count: u32,
    pub vrf_request_id: [u8; 32],
    pub winner_claimed_lamports: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct PlayerRoundState {
    pub player: Pubkey,
    pub round: Pubkey,
    #[max_len(25)]
    pub selected_blocks: Vec<u8>,
    pub lamports_per_block: u64,
    pub total_staked_lamports: u64,
    pub claimed: bool,
    pub won: bool,
    pub lvlup_reward_earned: u64,
    pub sol_refund_lamports: u64,
    pub xp_delta: u32,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeMiningConfigParams {
    pub lvlup_mint: Pubkey,
    pub lvlup_rewards_vault: Pubkey,
    pub treasury_program: Pubkey,
    pub staking_program: Pubkey,
    pub round_duration_sec: u64,
    pub base_lvlup_per_sol: u64,
    pub winner_bonus_bps: u16,
    pub settle_authority: Pubkey,
}

#[event]
pub struct RoundClaimed {
    pub player: Pubkey,
    pub round: Pubkey,
    pub won: bool,
    pub lvlup_reward: u64,
    pub sol_refund_lamports: u64,
    pub xp_delta: u32,
}

#[error_code]
pub enum MiningError {
    #[msg("Unauthorized signer.")]
    Unauthorized,
    #[msg("Invalid round duration.")]
    InvalidRoundDuration,
    #[msg("Invalid winner bonus bps.")]
    InvalidBonusBps,
    #[msg("Invalid round window.")]
    InvalidRoundWindow,
    #[msg("Round is not open.")]
    RoundNotOpen,
    #[msg("Round is closed.")]
    RoundClosed,
    #[msg("Round is still open.")]
    RoundStillOpen,
    #[msg("Round is already settled.")]
    RoundAlreadySettled,
    #[msg("Round is not settled.")]
    RoundNotSettled,
    #[msg("No blocks selected.")]
    NoBlocksSelected,
    #[msg("Too many blocks selected.")]
    TooManyBlocksSelected,
    #[msg("Invalid stake amount.")]
    InvalidStakeAmount,
    #[msg("Invalid block index.")]
    InvalidBlockIndex,
    #[msg("Duplicate blocks selected.")]
    DuplicateBlocks,
    #[msg("Math overflow.")]
    MathOverflow,
    #[msg("Claim already completed.")]
    AlreadyClaimed,
    #[msg("Round does not match config.")]
    InvalidRoundConfig,
}

fn compute_base_lvlup_reward(total_stake_lamports: u64, base_lvlup_per_sol: u64) -> Result<u64> {
        let reward = (total_stake_lamports as u128)
            .checked_mul(base_lvlup_per_sol as u128)
            .ok_or(MiningError::MathOverflow)?
        .checked_div(LAMPORTS_PER_SOL_U64 as u128)
            .ok_or(MiningError::MathOverflow)? as u64;
    Ok(reward)
}

fn apply_winner_bonus(base: u64, winner_bonus_bps: u16) -> Result<u64> {
    let boosted = base
        .checked_mul((BPS_DENOMINATOR as u16 + winner_bonus_bps) as u64)
        .ok_or(MiningError::MathOverflow)?
        .checked_div(BPS_DENOMINATOR)
        .ok_or(MiningError::MathOverflow)?;
    Ok(boosted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_base_reward() {
        let reward = compute_base_lvlup_reward(2 * LAMPORTS_PER_SOL_U64, 1000).unwrap();
        assert_eq!(reward, 2000);
    }

    #[test]
    fn applies_10_percent_bonus() {
        let boosted = apply_winner_bonus(1000, 1000).unwrap();
        assert_eq!(boosted, 1100);
    }
}
