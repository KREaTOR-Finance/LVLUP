#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;

declare_id!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

const BPS_DENOMINATOR: u64 = 10_000;
const LAMPORTS_PER_SOL_U64: u64 = 1_000_000_000;

#[program]
pub mod treasury {
    use super::*;

    pub fn initialize_treasury_config(
        ctx: Context<InitializeTreasuryConfig>,
        params: InitializeTreasuryConfigParams,
    ) -> Result<()> {
        require!(
            params.split_bps_liquidity + params.split_bps_skr_fund == BPS_DENOMINATOR as u16,
            TreasuryError::InvalidSplitBps
        );
        require!(
            params.liquidity_supply_bps <= BPS_DENOMINATOR as u16,
            TreasuryError::InvalidLiquiditySupplyBps
        );

        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.mining_authority = params.mining_authority;
        config.staking_authority = params.staking_authority;
        config.skr_mint = params.skr_mint;
        config.pyth_sol_usd_feed = params.pyth_sol_usd_feed;
        config.liquidity_trigger_usd_cents = params.liquidity_trigger_usd_cents;
        config.liquidity_supply_bps = params.liquidity_supply_bps;
        config.split_bps_liquidity = params.split_bps_liquidity;
        config.split_bps_skr_fund = params.split_bps_skr_fund;
        config.bump = ctx.bumps.config;

        let treasury = &mut ctx.accounts.treasury_state;
        treasury.config = config.key();
        treasury.liquidity_reserve_lamports = 0;
        treasury.skr_staking_fund_lamports = 0;
        treasury.skr_principal_staked = 0;
        treasury.skr_yield_unallocated = 0;
        treasury.liquidity_triggered = false;
        treasury.last_processed_round = 0;
        treasury.bump = ctx.bumps.treasury_state;

        Ok(())
    }

    pub fn ingest_loser_sol(
        ctx: Context<IngestLoserSol>,
        round_id: u64,
        lamports: u64,
    ) -> Result<()> {
        require!(lamports > 0, TreasuryError::InvalidAmount);
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.admin
                || ctx.accounts.authority.key() == ctx.accounts.config.mining_authority,
            TreasuryError::Unauthorized
        );

        let (liquidity_share, skr_share) =
            split_loser_sol(lamports, ctx.accounts.config.split_bps_liquidity)?;

        let treasury_state = &mut ctx.accounts.treasury_state;
        treasury_state.liquidity_reserve_lamports = treasury_state
            .liquidity_reserve_lamports
            .checked_add(liquidity_share)
            .ok_or(TreasuryError::MathOverflow)?;
        treasury_state.skr_staking_fund_lamports = treasury_state
            .skr_staking_fund_lamports
            .checked_add(skr_share)
            .ok_or(TreasuryError::MathOverflow)?;
        treasury_state.last_processed_round = round_id;

        emit!(LoserSolIngested {
            round_id,
            lamports,
            liquidity_share,
            skr_share
        });

        Ok(())
    }

    pub fn swap_sol_to_skr_and_stake(
        ctx: Context<AdminOnly>,
        _max_slippage_bps: u16,
        min_skr_out: u64,
        _jupiter_route_data: Vec<u8>,
    ) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.admin,
            TreasuryError::Unauthorized
        );
        let treasury_state = &mut ctx.accounts.treasury_state;
        require!(
            treasury_state.skr_staking_fund_lamports > 0,
            TreasuryError::NoFundsToStake
        );

        // Placeholder accounting: in production this instruction performs Jupiter swap CPI + guardian stake CPI.
        let fund = treasury_state.skr_staking_fund_lamports;
        treasury_state.skr_staking_fund_lamports = 0;
        treasury_state.skr_principal_staked = treasury_state
            .skr_principal_staked
            .checked_add(if min_skr_out > 0 { min_skr_out } else { fund })
            .ok_or(TreasuryError::MathOverflow)?;

        Ok(())
    }

    pub fn harvest_skr_yield(ctx: Context<AdminOnly>, harvested_skr: u64) -> Result<()> {
        require!(harvested_skr > 0, TreasuryError::InvalidAmount);
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.admin,
            TreasuryError::Unauthorized
        );

        // Yield-only accounting. Principal remains in skr_principal_staked.
        let treasury_state = &mut ctx.accounts.treasury_state;
        treasury_state.skr_yield_unallocated = treasury_state
            .skr_yield_unallocated
            .checked_add(harvested_skr)
            .ok_or(TreasuryError::MathOverflow)?;

        Ok(())
    }

    pub fn fund_staking_rewards(ctx: Context<FundStakingRewards>, amount_skr: u64) -> Result<()> {
        require!(amount_skr > 0, TreasuryError::InvalidAmount);
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.admin
                || ctx.accounts.authority.key() == ctx.accounts.config.staking_authority,
            TreasuryError::Unauthorized
        );
        let treasury_state = &mut ctx.accounts.treasury_state;
        require!(
            treasury_state.skr_yield_unallocated >= amount_skr,
            TreasuryError::InsufficientYield
        );

        treasury_state.skr_yield_unallocated = treasury_state
            .skr_yield_unallocated
            .checked_sub(amount_skr)
            .ok_or(TreasuryError::MathOverflow)?;

        emit!(StakingRewardsFunded {
            amount_skr,
            remaining_yield_skr: treasury_state.skr_yield_unallocated
        });

        Ok(())
    }

    pub fn create_liquidity_pool_if_ready(
        ctx: Context<AdminOnly>,
        sol_price_usd_cents: u64,
    ) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.admin,
            TreasuryError::Unauthorized
        );
        let treasury_state = &mut ctx.accounts.treasury_state;
        require!(
            !treasury_state.liquidity_triggered,
            TreasuryError::LiquidityAlreadyTriggered
        );
        require!(sol_price_usd_cents > 0, TreasuryError::InvalidPriceData);

        let reserve_usd_cents =
            compute_reserve_usd_cents(treasury_state.liquidity_reserve_lamports, sol_price_usd_cents)?;

        require!(
            reserve_usd_cents >= ctx.accounts.config.liquidity_trigger_usd_cents,
            TreasuryError::LiquidityThresholdNotMet
        );

        treasury_state.liquidity_triggered = true;
        emit!(LiquidityTriggered {
            reserve_usd_cents,
            liquidity_supply_bps: ctx.accounts.config.liquidity_supply_bps
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeTreasuryConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + TreasuryConfig::INIT_SPACE,
        seeds = [b"treasury-config", admin.key().as_ref()],
        bump
    )]
    pub config: Account<'info, TreasuryConfig>,
    #[account(
        init,
        payer = admin,
        space = 8 + TreasuryState::INIT_SPACE,
        seeds = [b"treasury-state", config.key().as_ref()],
        bump
    )]
    pub treasury_state: Account<'info, TreasuryState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct IngestLoserSol<'info> {
    pub authority: Signer<'info>,
    pub config: Account<'info, TreasuryConfig>,
    #[account(
        mut,
        has_one = config @ TreasuryError::InvalidConfigLink
    )]
    pub treasury_state: Account<'info, TreasuryState>,
}

#[derive(Accounts)]
pub struct AdminOnly<'info> {
    pub authority: Signer<'info>,
    pub config: Account<'info, TreasuryConfig>,
    #[account(
        mut,
        has_one = config @ TreasuryError::InvalidConfigLink
    )]
    pub treasury_state: Account<'info, TreasuryState>,
}

#[derive(Accounts)]
pub struct FundStakingRewards<'info> {
    pub authority: Signer<'info>,
    pub config: Account<'info, TreasuryConfig>,
    #[account(
        mut,
        has_one = config @ TreasuryError::InvalidConfigLink
    )]
    pub treasury_state: Account<'info, TreasuryState>,
}

#[account]
#[derive(InitSpace)]
pub struct TreasuryConfig {
    pub admin: Pubkey,
    pub mining_authority: Pubkey,
    pub staking_authority: Pubkey,
    pub skr_mint: Pubkey,
    pub pyth_sol_usd_feed: Pubkey,
    pub liquidity_trigger_usd_cents: u64,
    pub liquidity_supply_bps: u16,
    pub split_bps_liquidity: u16,
    pub split_bps_skr_fund: u16,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct TreasuryState {
    pub config: Pubkey,
    pub liquidity_reserve_lamports: u64,
    pub skr_staking_fund_lamports: u64,
    pub skr_principal_staked: u64,
    pub skr_yield_unallocated: u64,
    pub liquidity_triggered: bool,
    pub last_processed_round: u64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeTreasuryConfigParams {
    pub mining_authority: Pubkey,
    pub staking_authority: Pubkey,
    pub skr_mint: Pubkey,
    pub pyth_sol_usd_feed: Pubkey,
    pub liquidity_trigger_usd_cents: u64,
    pub liquidity_supply_bps: u16,
    pub split_bps_liquidity: u16,
    pub split_bps_skr_fund: u16,
}

#[event]
pub struct LoserSolIngested {
    pub round_id: u64,
    pub lamports: u64,
    pub liquidity_share: u64,
    pub skr_share: u64,
}

#[event]
pub struct StakingRewardsFunded {
    pub amount_skr: u64,
    pub remaining_yield_skr: u64,
}

#[event]
pub struct LiquidityTriggered {
    pub reserve_usd_cents: u64,
    pub liquidity_supply_bps: u16,
}

#[error_code]
pub enum TreasuryError {
    #[msg("Unauthorized signer.")]
    Unauthorized,
    #[msg("Invalid split basis points.")]
    InvalidSplitBps,
    #[msg("Invalid liquidity supply basis points.")]
    InvalidLiquiditySupplyBps,
    #[msg("Invalid amount.")]
    InvalidAmount,
    #[msg("Math overflow.")]
    MathOverflow,
    #[msg("No funds available to stake.")]
    NoFundsToStake,
    #[msg("Insufficient harvested yield.")]
    InsufficientYield,
    #[msg("Liquidity threshold not met.")]
    LiquidityThresholdNotMet,
    #[msg("Liquidity has already been triggered.")]
    LiquidityAlreadyTriggered,
    #[msg("Invalid price data.")]
    InvalidPriceData,
    #[msg("Treasury state does not point to the provided config.")]
    InvalidConfigLink,
}

fn split_loser_sol(lamports: u64, split_bps_liquidity: u16) -> Result<(u64, u64)> {
    let liquidity_share = lamports
        .checked_mul(split_bps_liquidity as u64)
        .ok_or(TreasuryError::MathOverflow)?
        .checked_div(BPS_DENOMINATOR)
        .ok_or(TreasuryError::MathOverflow)?;
    let skr_share = lamports
        .checked_sub(liquidity_share)
        .ok_or(TreasuryError::MathOverflow)?;
    Ok((liquidity_share, skr_share))
}

fn compute_reserve_usd_cents(liquidity_lamports: u64, sol_price_usd_cents: u64) -> Result<u64> {
    let reserve_usd_cents = (liquidity_lamports as u128)
        .checked_mul(sol_price_usd_cents as u128)
        .ok_or(TreasuryError::MathOverflow)?
        .checked_div(LAMPORTS_PER_SOL_U64 as u128)
        .ok_or(TreasuryError::MathOverflow)? as u64;
    Ok(reserve_usd_cents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_is_exact_50_50() {
        let (liquidity, skr) = split_loser_sol(10_001, 5_000).unwrap();
        assert_eq!(liquidity, 5_000);
        assert_eq!(skr, 5_001);
    }

    #[test]
    fn reserve_conversion_works() {
        let usd = compute_reserve_usd_cents(LAMPORTS_PER_SOL_U64, 20_000).unwrap();
        assert_eq!(usd, 20_000);
    }
}
