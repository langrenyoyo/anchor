use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp");

const FOUNDER_ALLOCATION: u64 = 300_000_000;
pub const TECH_TEAM_ALLOCATION: u64 = 100_000_000;
const LOCKED_ALLOCATION: u64 = FOUNDER_ALLOCATION;
const FOUNDER_RELEASE_PER_TRANCHE: u64 = 10_000_000;
const TOTAL_TRANCHES: u8 = 30;
const BASE_MARKET_CAP_USD: u64 = 6_000;
const HOLD_PERIOD_SECONDS: i64 = 7 * 24 * 60 * 60;
const FRESH_REPORT_SECONDS: i64 = 24 * 60 * 60;
const MIN_REPORT_INTERVAL_SECONDS: i64 = 20 * 60 * 60;
const REQUIRED_OBSERVATIONS: u8 = 8;
const TRANCHE_COOLDOWN_SECONDS: i64 = 90 * 24 * 60 * 60;

#[program]
pub mod token_release {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let decimals = ctx.accounts.mint.decimals;

        let config = &mut ctx.accounts.config;
        config.authority = ctx.accounts.authority.key();
        config.mint = ctx.accounts.mint.key();
        config.vault = ctx.accounts.vault.key();
        config.founder_wallet = ctx.accounts.founder_wallet.key();
        config.tech_team_wallet = ctx.accounts.tech_team_wallet.key();
        config.vault_bump = ctx.bumps.vault_authority;
        config.decimals = decimals;
        config.next_tranche = 1;
        config.last_release_started_at = 0;
        config.total_released = 0;
        config.total_deposited = 0;
        config.pending = PendingTranche::default();

        Ok(())
    }

    pub fn deposit_founder_allocation(ctx: Context<DepositFounderAllocation>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(config.authority, ctx.accounts.authority.key(), ReleaseError::Unauthorized);

        let required_amount = token_amount(LOCKED_ALLOCATION, config.decimals)?;
        let remaining = required_amount
            .checked_sub(config.total_deposited)
            .ok_or(ReleaseError::LockedAllocationAlreadyDeposited)?;
        require!(remaining > 0, ReleaseError::LockedAllocationAlreadyDeposited);

        let cpi_accounts = Transfer {
            from: ctx.accounts.source_token_account.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, remaining)?;

        config.total_deposited = config
            .total_deposited
            .checked_add(remaining)
            .ok_or(ReleaseError::MathOverflow)?;

        emit!(FounderAllocationDeposited {
            config: config.key(),
            vault: ctx.accounts.vault.key(),
            source_token_account: ctx.accounts.source_token_account.key(),
            amount: remaining,
            total_deposited: config.total_deposited,
            deposited_at: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn report_market_cap(
        ctx: Context<ReportMarketCap>,
        tranche: u8,
        twap_market_cap_usd: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(config.authority, ctx.accounts.authority.key(), ReleaseError::Unauthorized);
        require!(tranche == config.next_tranche, ReleaseError::InvalidTranche);
        require!(tranche >= 1 && tranche <= TOTAL_TRANCHES, ReleaseError::InvalidTranche);

        let target = target_market_cap_usd(tranche)?;
        require!(twap_market_cap_usd >= target, ReleaseError::MarketCapTooLow);

        let now = Clock::get()?.unix_timestamp;
        let config_key = config.key();
        let pending = &mut config.pending;

        if pending.tranche != tranche {
            pending.tranche = tranche;
            pending.first_observed_at = now;
            pending.last_observed_at = now;
            pending.observed_market_cap_usd = twap_market_cap_usd;
            pending.observation_count = 1;
            emit!(MarketCapReported {
                config: config_key,
                tranche,
                twap_market_cap_usd,
                target_market_cap_usd: target,
                observation_count: pending.observation_count,
                observed_at: now,
            });
            return Ok(());
        }

        require!(
            now.saturating_sub(pending.last_observed_at) >= MIN_REPORT_INTERVAL_SECONDS,
            ReleaseError::ObservationTooSoon
        );

        pending.last_observed_at = now;
        pending.observed_market_cap_usd = twap_market_cap_usd;
        pending.observation_count = pending
            .observation_count
            .saturating_add(1)
            .min(REQUIRED_OBSERVATIONS);
        emit!(MarketCapReported {
            config: config_key,
            tranche,
            twap_market_cap_usd,
            target_market_cap_usd: target,
            observation_count: pending.observation_count,
            observed_at: now,
        });
        Ok(())
    }

    pub fn start_release(ctx: Context<StartRelease>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(config.authority, ctx.accounts.authority.key(), ReleaseError::Unauthorized);

        let now = Clock::get()?.unix_timestamp;
        let pending = config.pending;

        require!(
            config.total_deposited >= token_amount(LOCKED_ALLOCATION, config.decimals)?,
            ReleaseError::LockedAllocationNotDeposited
        );
        require!(pending.tranche == config.next_tranche, ReleaseError::NoMatureTranche);
        require!(
            pending.observation_count >= REQUIRED_OBSERVATIONS,
            ReleaseError::NotEnoughObservations
        );
        require!(
            pending.last_observed_at.saturating_sub(pending.first_observed_at) >= HOLD_PERIOD_SECONDS,
            ReleaseError::HoldPeriodNotMet
        );
        require!(
            now.saturating_sub(pending.last_observed_at) <= FRESH_REPORT_SECONDS,
            ReleaseError::FreshReportRequired
        );
        require!(
            config.last_release_started_at == 0
                || now.saturating_sub(config.last_release_started_at) >= TRANCHE_COOLDOWN_SECONDS,
            ReleaseError::CooldownNotMet
        );

        let schedule = &mut ctx.accounts.schedule;
        schedule.config = config.key();
        schedule.tranche = pending.tranche;
        schedule.founder_amount = token_amount(FOUNDER_RELEASE_PER_TRANCHE, config.decimals)?;
        schedule.founder_claimed = 0;
        schedule.started_at = now;
        schedule.bump = ctx.bumps.schedule;

        config.last_release_started_at = now;
        config.next_tranche = config.next_tranche.checked_add(1).ok_or(ReleaseError::MathOverflow)?;
        config.pending = PendingTranche::default();

        emit!(ReleaseStarted {
            config: config.key(),
            schedule: schedule.key(),
            tranche: schedule.tranche,
            founder_amount: schedule.founder_amount,
            started_at: schedule.started_at,
        });

        Ok(())
    }

    pub fn claim_founder(ctx: Context<ClaimFounder>) -> Result<()> {
        let schedule = &mut ctx.accounts.schedule;
        let claimable = schedule
            .founder_amount
            .checked_sub(schedule.founder_claimed)
            .ok_or(ReleaseError::MathOverflow)?;
        require!(claimable > 0, ReleaseError::NothingToClaim);

        transfer_from_vault(
            &ctx.accounts.config,
            &ctx.accounts.vault,
            &ctx.accounts.vault_authority,
            &ctx.accounts.founder_token_account,
            &ctx.accounts.token_program,
            claimable,
        )?;

        schedule.founder_claimed = schedule
            .founder_claimed
            .checked_add(claimable)
            .ok_or(ReleaseError::MathOverflow)?;
        ctx.accounts.config.total_released = ctx
            .accounts
            .config
            .total_released
            .checked_add(claimable)
            .ok_or(ReleaseError::MathOverflow)?;

        emit!(TokensClaimed {
            config: ctx.accounts.config.key(),
            schedule: schedule.key(),
            recipient_wallet: ctx.accounts.founder_wallet.key(),
            recipient_token_account: ctx.accounts.founder_token_account.key(),
            tranche: schedule.tranche,
            amount: claimable,
            claimed_total: schedule.founder_claimed,
            claimed_at: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
}

#[event]
pub struct FounderAllocationDeposited {
    pub config: Pubkey,
    pub vault: Pubkey,
    pub source_token_account: Pubkey,
    pub amount: u64,
    pub total_deposited: u64,
    pub deposited_at: i64,
}

#[event]
pub struct MarketCapReported {
    pub config: Pubkey,
    pub tranche: u8,
    pub twap_market_cap_usd: u64,
    pub target_market_cap_usd: u64,
    pub observation_count: u8,
    pub observed_at: i64,
}

#[event]
pub struct ReleaseStarted {
    pub config: Pubkey,
    pub schedule: Pubkey,
    pub tranche: u8,
    pub founder_amount: u64,
    pub started_at: i64,
}

#[event]
pub struct TokensClaimed {
    pub config: Pubkey,
    pub schedule: Pubkey,
    pub recipient_wallet: Pubkey,
    pub recipient_token_account: Pubkey,
    pub tranche: u8,
    pub amount: u64,
    pub claimed_total: u64,
    pub claimed_at: i64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub mint: Account<'info, Mint>,
    /// CHECK: Founder wallet receives released tokens and should normally be a multisig.
    pub founder_wallet: UncheckedAccount<'info>,
    /// CHECK: Technical team wallet receives locked team tokens and should normally be a multisig.
    pub tech_team_wallet: UncheckedAccount<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + ReleaseConfig::INIT_SPACE,
        seeds = [b"config", mint.key().as_ref()],
        bump
    )]
    pub config: Account<'info, ReleaseConfig>,
    /// CHECK: PDA signer for the vault token account.
    #[account(
        seeds = [b"vault_authority", config.key().as_ref()],
        bump
    )]
    pub vault_authority: UncheckedAccount<'info>,
    #[account(
        init,
        payer = authority,
        token::mint = mint,
        token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct DepositFounderAllocation<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, has_one = authority)]
    pub config: Account<'info, ReleaseConfig>,
    #[account(mut, address = config.vault)]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = source_token_account.owner == authority.key(),
        constraint = source_token_account.mint == config.mint
    )]
    pub source_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct ReportMarketCap<'info> {
    pub authority: Signer<'info>,
    #[account(mut, has_one = authority)]
    pub config: Account<'info, ReleaseConfig>,
}

#[derive(Accounts)]
pub struct StartRelease<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, has_one = authority)]
    pub config: Account<'info, ReleaseConfig>,
    #[account(
        init,
        payer = authority,
        space = 8 + ReleaseSchedule::INIT_SPACE,
        seeds = [b"schedule", config.key().as_ref(), &[config.next_tranche]],
        bump
    )]
    pub schedule: Account<'info, ReleaseSchedule>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimFounder<'info> {
    #[account(mut)]
    pub founder_wallet: Signer<'info>,
    #[account(mut, has_one = founder_wallet)]
    pub config: Account<'info, ReleaseConfig>,
    /// CHECK: PDA signer for the vault token account.
    #[account(
        seeds = [b"vault_authority", config.key().as_ref()],
        bump = config.vault_bump
    )]
    pub vault_authority: UncheckedAccount<'info>,
    #[account(mut, address = config.vault)]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        seeds = [b"schedule", config.key().as_ref(), &[schedule.tranche]],
        bump = schedule.bump,
        has_one = config
    )]
    pub schedule: Account<'info, ReleaseSchedule>,
    #[account(
        mut,
        constraint = founder_token_account.owner == founder_wallet.key(),
        constraint = founder_token_account.mint == config.mint
    )]
    pub founder_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct ReleaseConfig {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub founder_wallet: Pubkey,
    pub tech_team_wallet: Pubkey,
    pub vault_bump: u8,
    pub decimals: u8,
    pub next_tranche: u8,
    pub last_release_started_at: i64,
    pub total_released: u64,
    pub total_deposited: u64,
    pub pending: PendingTranche,
}

#[account]
#[derive(InitSpace)]
pub struct ReleaseSchedule {
    pub config: Pubkey,
    pub tranche: u8,
    pub founder_amount: u64,
    pub founder_claimed: u64,
    pub started_at: i64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Default, InitSpace)]
pub struct PendingTranche {
    pub tranche: u8,
    pub first_observed_at: i64,
    pub last_observed_at: i64,
    pub observed_market_cap_usd: u64,
    pub observation_count: u8,
}

fn target_market_cap_usd(tranche: u8) -> Result<u64> {
    require!(
        tranche >= 1 && tranche <= TOTAL_TRANCHES,
        ReleaseError::InvalidTranche
    );
    BASE_MARKET_CAP_USD
        .checked_mul(1_u64.checked_shl(tranche as u32).ok_or(ReleaseError::MathOverflow)?)
        .ok_or(ReleaseError::MathOverflow.into())
}

fn token_amount(base_units: u64, decimals: u8) -> Result<u64> {
    let scale = 10_u64
        .checked_pow(decimals as u32)
        .ok_or(ReleaseError::MathOverflow)?;
    base_units
        .checked_mul(scale)
        .ok_or(ReleaseError::MathOverflow.into())
}

fn transfer_from_vault<'info>(
    config: &Account<'info, ReleaseConfig>,
    vault: &Account<'info, TokenAccount>,
    vault_authority: &UncheckedAccount<'info>,
    destination: &Account<'info, TokenAccount>,
    token_program: &Program<'info, Token>,
    amount: u64,
) -> Result<()> {
    let config_key = config.key();
    let vault_bump = [config.vault_bump];
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"vault_authority",
        config_key.as_ref(),
        &vault_bump,
    ]];

    let cpi_accounts = Transfer {
        from: vault.to_account_info(),
        to: destination.to_account_info(),
        authority: vault_authority.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    token::transfer(cpi_ctx, amount)
}

#[error_code]
pub enum ReleaseError {
    #[msg("Only the configured authority can perform this action")]
    Unauthorized,
    #[msg("Invalid release tranche")]
    InvalidTranche,
    #[msg("Reported TWAP market cap is below the tranche target")]
    MarketCapTooLow,
    #[msg("No mature tranche is waiting for release")]
    NoMatureTranche,
    #[msg("The market-cap hold period has not been met")]
    HoldPeriodNotMet,
    #[msg("A fresh market-cap report is required before release can start")]
    FreshReportRequired,
    #[msg("Market-cap observations must be spaced apart")]
    ObservationTooSoon,
    #[msg("Not enough market-cap observations to prove the hold period")]
    NotEnoughObservations,
    #[msg("Locked founder allocation has not been fully deposited")]
    LockedAllocationNotDeposited,
    #[msg("Locked founder allocation has already been fully deposited")]
    LockedAllocationAlreadyDeposited,
    #[msg("The release cooldown has not been met")]
    CooldownNotMet,
    #[msg("There are no claimable tokens")]
    NothingToClaim,
    #[msg("Math overflow")]
    MathOverflow,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_market_cap_matches_release_formula() {
        assert_eq!(target_market_cap_usd(1).unwrap(), 12_000);
        assert_eq!(target_market_cap_usd(10).unwrap(), 6_144_000);
        assert_eq!(target_market_cap_usd(20).unwrap(), 6_291_456_000);
        assert_eq!(target_market_cap_usd(30).unwrap(), 6_442_450_944_000);
    }

    #[test]
    fn target_market_cap_rejects_invalid_tranches() {
        assert!(target_market_cap_usd(0).is_err());
        assert!(target_market_cap_usd(TOTAL_TRANCHES + 1).is_err());
    }

    #[test]
    fn token_amount_scales_by_mint_decimals() {
        assert_eq!(token_amount(300_000_000, 0).unwrap(), 300_000_000);
        assert_eq!(token_amount(10_000_000, 6).unwrap(), 10_000_000_000_000);
        assert_eq!(
            token_amount(300_000_000, 9).unwrap(),
            300_000_000_000_000_000
        );
    }

    #[test]
    fn token_amount_rejects_overflow() {
        assert!(token_amount(300_000_000, 20).is_err());
    }

    #[test]
    fn locked_allocation_only_includes_founder_allocation() {
        assert_eq!(FOUNDER_ALLOCATION, 300_000_000);
        assert_eq!(TECH_TEAM_ALLOCATION, 100_000_000);
        assert_eq!(LOCKED_ALLOCATION, 300_000_000);
    }

    #[test]
    fn founder_tranches_sum_to_founder_allocation() {
        assert_eq!(
            FOUNDER_RELEASE_PER_TRANCHE * u64::from(TOTAL_TRANCHES),
            FOUNDER_ALLOCATION
        );
    }

    #[test]
    fn technical_team_allocation_is_not_part_of_program_vault_deposit() {
        assert_eq!(LOCKED_ALLOCATION, FOUNDER_ALLOCATION);
        assert_eq!(LOCKED_ALLOCATION + TECH_TEAM_ALLOCATION, 400_000_000);
    }
}
