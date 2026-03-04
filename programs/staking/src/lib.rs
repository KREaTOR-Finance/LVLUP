#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;

declare_id!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

const BPS_DENOMINATOR: u128 = 10_000;

#[program]
pub mod staking {
    use super::*;

    pub fn initialize_staking_config(
        ctx: Context<InitializeStakingConfig>,
        params: InitializeStakingConfigParams,
    ) -> Result<()> {
        require!(params.level_step_xp > 0, StakingError::InvalidLevelStep);
        require!(
            params.max_multiplier_bps >= BPS_DENOMINATOR as u16,
            StakingError::InvalidMultiplierConfig
        );

        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.lvlup_mint = params.lvlup_mint;
        config.skr_mint = params.skr_mint;
        config.level_step_xp = params.level_step_xp;
        config.level_multiplier_bps = params.level_multiplier_bps;
        config.max_multiplier_bps = params.max_multiplier_bps;
        config.mining_sync_authority = params.mining_sync_authority;
        config.treasury_authority = params.treasury_authority;
        config.bump = ctx.bumps.config;

        let global = &mut ctx.accounts.global_state;
        global.config = config.key();
        global.total_staked_lvlup = 0;
        global.total_effective_stake = 0;
        global.reward_pool_skr = 0;
        global.reward_per_effective_stake_x64 = 0;
        global.last_update_ts = Clock::get()?.unix_timestamp;
        global.bump = ctx.bumps.global_state;

        Ok(())
    }

    pub fn stake_lvlup(ctx: Context<StakeLvlup>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::InvalidAmount);
        let global = &mut ctx.accounts.global_state;
        let user = &mut ctx.accounts.user_stake;

        initialize_user_if_empty(user, ctx.accounts.user.key(), ctx.bumps.user_stake);
        accrue_user_rewards(global, user)?;

        let old_effective = effective_stake(user.staked_lvlup, user.multiplier_bps)?;
        user.staked_lvlup = user
            .staked_lvlup
            .checked_add(amount)
            .ok_or(StakingError::MathOverflow)?;
        let new_effective = effective_stake(user.staked_lvlup, user.multiplier_bps)?;

        global.total_staked_lvlup = global
            .total_staked_lvlup
            .checked_add(amount)
            .ok_or(StakingError::MathOverflow)?;
        global.total_effective_stake = global
            .total_effective_stake
            .checked_add(new_effective.checked_sub(old_effective).ok_or(StakingError::MathOverflow)?)
            .ok_or(StakingError::MathOverflow)?;

        user.reward_index_snapshot_x64 = global.reward_per_effective_stake_x64;
        global.last_update_ts = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn unstake_lvlup(ctx: Context<StakeLvlup>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::InvalidAmount);
        let global = &mut ctx.accounts.global_state;
        let user = &mut ctx.accounts.user_stake;

        require_keys_eq!(user.user, ctx.accounts.user.key(), StakingError::Unauthorized);
        require!(user.staked_lvlup >= amount, StakingError::InsufficientStake);

        accrue_user_rewards(global, user)?;

        let old_effective = effective_stake(user.staked_lvlup, user.multiplier_bps)?;
        user.staked_lvlup = user
            .staked_lvlup
            .checked_sub(amount)
            .ok_or(StakingError::MathOverflow)?;
        let new_effective = effective_stake(user.staked_lvlup, user.multiplier_bps)?;

        global.total_staked_lvlup = global
            .total_staked_lvlup
            .checked_sub(amount)
            .ok_or(StakingError::MathOverflow)?;
        global.total_effective_stake = global
            .total_effective_stake
            .checked_sub(old_effective.checked_sub(new_effective).ok_or(StakingError::MathOverflow)?)
            .ok_or(StakingError::MathOverflow)?;
        user.reward_index_snapshot_x64 = global.reward_per_effective_stake_x64;
        global.last_update_ts = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn claim_skr_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        let global = &mut ctx.accounts.global_state;
        let user = &mut ctx.accounts.user_stake;
        require_keys_eq!(user.user, ctx.accounts.user.key(), StakingError::Unauthorized);

        accrue_user_rewards(global, user)?;
        let claimable = user.pending_skr;
        require!(claimable > 0, StakingError::NoRewards);
        require!(global.reward_pool_skr >= claimable, StakingError::InsufficientRewardPool);

        user.pending_skr = 0;
        global.reward_pool_skr = global
            .reward_pool_skr
            .checked_sub(claimable)
            .ok_or(StakingError::MathOverflow)?;
        user.reward_index_snapshot_x64 = global.reward_per_effective_stake_x64;
        global.last_update_ts = Clock::get()?.unix_timestamp;

        emit!(RewardsClaimed {
            user: user.user,
            amount_skr: claimable
        });
        Ok(())
    }

    pub fn deposit_skr_rewards(ctx: Context<DepositSkrRewards>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::InvalidAmount);
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.treasury_authority
                || ctx.accounts.authority.key() == ctx.accounts.config.admin,
            StakingError::Unauthorized
        );
        let global = &mut ctx.accounts.global_state;

        global.reward_pool_skr = global
            .reward_pool_skr
            .checked_add(amount)
            .ok_or(StakingError::MathOverflow)?;

        if global.total_effective_stake > 0 {
            let add_index = ((amount as u128) << 64)
                .checked_div(global.total_effective_stake)
                .ok_or(StakingError::MathOverflow)?;
            global.reward_per_effective_stake_x64 = global
                .reward_per_effective_stake_x64
                .checked_add(add_index)
                .ok_or(StakingError::MathOverflow)?;
        }
        global.last_update_ts = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn sync_level(
        ctx: Context<SyncLevel>,
        new_xp_total: u32,
    ) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.mining_sync_authority
                || ctx.accounts.authority.key() == ctx.accounts.config.admin,
            StakingError::Unauthorized
        );
        let config = &ctx.accounts.config;
        let global = &mut ctx.accounts.global_state;
        let user = &mut ctx.accounts.user_stake;
        require_keys_eq!(user.user, ctx.accounts.user.key(), StakingError::Unauthorized);

        accrue_user_rewards(global, user)?;

        let old_effective = effective_stake(user.staked_lvlup, user.multiplier_bps)?;
        user.xp_total = new_xp_total;
        user.level = (new_xp_total / config.level_step_xp) as u16;

        user.multiplier_bps = compute_multiplier_bps(
            user.level,
            config.level_multiplier_bps,
            config.max_multiplier_bps,
        )?;

        let new_effective = effective_stake(user.staked_lvlup, user.multiplier_bps)?;
        if new_effective >= old_effective {
            global.total_effective_stake = global
                .total_effective_stake
                .checked_add(new_effective - old_effective)
                .ok_or(StakingError::MathOverflow)?;
        } else {
            global.total_effective_stake = global
                .total_effective_stake
                .checked_sub(old_effective - new_effective)
                .ok_or(StakingError::MathOverflow)?;
        }

        user.reward_index_snapshot_x64 = global.reward_per_effective_stake_x64;
        global.last_update_ts = Clock::get()?.unix_timestamp;
        Ok(())
    }
}

fn initialize_user_if_empty(user: &mut Account<UserStake>, user_key: Pubkey, bump: u8) {
    if user.user == Pubkey::default() {
        user.user = user_key;
        user.staked_lvlup = 0;
        user.xp_total = 0;
        user.level = 0;
        user.multiplier_bps = BPS_DENOMINATOR as u16;
        user.reward_index_snapshot_x64 = 0;
        user.pending_skr = 0;
        user.bump = bump;
    }
}

fn accrue_user_rewards(global: &GlobalStakingState, user: &mut Account<UserStake>) -> Result<()> {
    let eff = effective_stake(user.staked_lvlup, user.multiplier_bps)?;
    let delta_index = global
        .reward_per_effective_stake_x64
        .checked_sub(user.reward_index_snapshot_x64)
        .ok_or(StakingError::MathOverflow)?;
    if eff > 0 && delta_index > 0 {
        let earned = eff
            .checked_mul(delta_index)
            .ok_or(StakingError::MathOverflow)?
            .checked_shr(64)
            .ok_or(StakingError::MathOverflow)? as u64;
        user.pending_skr = user
            .pending_skr
            .checked_add(earned)
            .ok_or(StakingError::MathOverflow)?;
    }
    user.reward_index_snapshot_x64 = global.reward_per_effective_stake_x64;
    Ok(())
}

fn effective_stake(staked_lvlup: u64, multiplier_bps: u16) -> Result<u128> {
    let effective = (staked_lvlup as u128)
        .checked_mul(multiplier_bps as u128)
        .ok_or(StakingError::MathOverflow)?
        .checked_div(BPS_DENOMINATOR)
        .ok_or(StakingError::MathOverflow)?;
    Ok(effective)
}

fn compute_multiplier_bps(level: u16, per_level_bps: u16, max_multiplier_bps: u16) -> Result<u16> {
    let computed = (BPS_DENOMINATOR as u16)
        .checked_add(
            level
                .checked_mul(per_level_bps)
                .ok_or(StakingError::MathOverflow)?,
        )
        .ok_or(StakingError::MathOverflow)?;
    Ok(computed.min(max_multiplier_bps))
}

#[derive(Accounts)]
pub struct InitializeStakingConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + StakingConfig::INIT_SPACE,
        seeds = [b"staking-config", admin.key().as_ref()],
        bump
    )]
    pub config: Account<'info, StakingConfig>,
    #[account(
        init,
        payer = admin,
        space = 8 + GlobalStakingState::INIT_SPACE,
        seeds = [b"staking-global", config.key().as_ref()],
        bump
    )]
    pub global_state: Account<'info, GlobalStakingState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct StakeLvlup<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    pub config: Account<'info, StakingConfig>,
    #[account(
        mut,
        has_one = config @ StakingError::InvalidConfigLink
    )]
    pub global_state: Account<'info, GlobalStakingState>,
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserStake::INIT_SPACE,
        seeds = [b"user-stake", global_state.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub user_stake: Account<'info, UserStake>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    pub user: Signer<'info>,
    pub config: Account<'info, StakingConfig>,
    #[account(
        mut,
        has_one = config @ StakingError::InvalidConfigLink
    )]
    pub global_state: Account<'info, GlobalStakingState>,
    #[account(
        mut,
        seeds = [b"user-stake", global_state.key().as_ref(), user.key().as_ref()],
        bump = user_stake.bump
    )]
    pub user_stake: Account<'info, UserStake>,
}

#[derive(Accounts)]
pub struct DepositSkrRewards<'info> {
    pub authority: Signer<'info>,
    pub config: Account<'info, StakingConfig>,
    #[account(
        mut,
        has_one = config @ StakingError::InvalidConfigLink
    )]
    pub global_state: Account<'info, GlobalStakingState>,
}

#[derive(Accounts)]
pub struct SyncLevel<'info> {
    pub authority: Signer<'info>,
    pub user: UncheckedAccount<'info>,
    pub config: Account<'info, StakingConfig>,
    #[account(
        mut,
        has_one = config @ StakingError::InvalidConfigLink
    )]
    pub global_state: Account<'info, GlobalStakingState>,
    #[account(
        mut,
        seeds = [b"user-stake", global_state.key().as_ref(), user.key().as_ref()],
        bump = user_stake.bump
    )]
    pub user_stake: Account<'info, UserStake>,
}

#[account]
#[derive(InitSpace)]
pub struct StakingConfig {
    pub admin: Pubkey,
    pub lvlup_mint: Pubkey,
    pub skr_mint: Pubkey,
    pub level_step_xp: u32,
    pub level_multiplier_bps: u16,
    pub max_multiplier_bps: u16,
    pub mining_sync_authority: Pubkey,
    pub treasury_authority: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct GlobalStakingState {
    pub config: Pubkey,
    pub total_staked_lvlup: u64,
    pub total_effective_stake: u128,
    pub reward_pool_skr: u64,
    pub reward_per_effective_stake_x64: u128,
    pub last_update_ts: i64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct UserStake {
    pub user: Pubkey,
    pub staked_lvlup: u64,
    pub xp_total: u32,
    pub level: u16,
    pub multiplier_bps: u16,
    pub reward_index_snapshot_x64: u128,
    pub pending_skr: u64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeStakingConfigParams {
    pub lvlup_mint: Pubkey,
    pub skr_mint: Pubkey,
    pub level_step_xp: u32,
    pub level_multiplier_bps: u16,
    pub max_multiplier_bps: u16,
    pub mining_sync_authority: Pubkey,
    pub treasury_authority: Pubkey,
}

#[event]
pub struct RewardsClaimed {
    pub user: Pubkey,
    pub amount_skr: u64,
}

#[error_code]
pub enum StakingError {
    #[msg("Unauthorized signer.")]
    Unauthorized,
    #[msg("Invalid amount.")]
    InvalidAmount,
    #[msg("Insufficient stake.")]
    InsufficientStake,
    #[msg("No rewards to claim.")]
    NoRewards,
    #[msg("Insufficient reward pool.")]
    InsufficientRewardPool,
    #[msg("Invalid level step.")]
    InvalidLevelStep,
    #[msg("Invalid multiplier config.")]
    InvalidMultiplierConfig,
    #[msg("Math overflow.")]
    MathOverflow,
    #[msg("Global staking state does not point to provided config.")]
    InvalidConfigLink,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplier_is_linear_and_capped() {
        let m0 = compute_multiplier_bps(0, 1000, 30000).unwrap();
        let m2 = compute_multiplier_bps(2, 1000, 30000).unwrap();
        let m40 = compute_multiplier_bps(40, 1000, 30000).unwrap();
        assert_eq!(m0, 10000);
        assert_eq!(m2, 12000);
        assert_eq!(m40, 30000);
    }

    #[test]
    fn effective_stake_scales_by_multiplier() {
        let eff = effective_stake(1_000, 15000).unwrap();
        assert_eq!(eff, 1_500);
    }
}
