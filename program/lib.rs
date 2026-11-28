use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("GQxfhYRNGyPD54YT455UpyxNvK72Ro5w6zjDRaUUpy2Q");

const SECONDS_PER_DAY: i64 = 86_400;
const MAX_QUESTS: u8 = 16;
const REPUTATION_PER_QUEST: u32 = 25;

#[program]
pub mod the_good_deed_gamble {
    use super::*;

    /// Sponsor initializes a BountyPool PDA, registers a whitelisted verifier,
    /// and escrows initial SOL funds into the pool PDA.
    pub fn create_pool(
        ctx: Context<CreatePool>,
        pool_id: u64,
        initial_deposit: u64,
        reward_per_quest: u64,
        daily_verifier_cap: u64,
        verifier: Pubkey,
    ) -> Result<()> {
        require!(
            initial_deposit > 0 && reward_per_quest > 0 && daily_verifier_cap >= reward_per_quest,
            GoodDeedError::InvalidPoolParameters
        );

        let clock = Clock::get()?;
        let pool = &mut ctx.accounts.pool;

        pool.sponsor = ctx.accounts.sponsor.key();
        pool.verifier = verifier;
        pool.pool_id = pool_id;
        pool.reward_per_quest = reward_per_quest;
        pool.daily_verifier_cap = daily_verifier_cap;
        pool.spent_today = 0;
        pool.last_reset_unix = clock.unix_timestamp;
        pool.bump = ctx.bumps.pool;

        // Transfer initial escrowed funds from sponsor into the BountyPool PDA
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.sponsor.to_account_info(),
                to: ctx.accounts.pool.to_account_info(),
            },
        );
        transfer(cpi_ctx, initial_deposit)?;

        Ok(())
    }

    /// Whitelisted community verifier mints a non-transferable LearnerPass PDA
    /// to gate pool access against Sybil attacks.
    pub fn issue_learner_pass(ctx: Context<IssueLearnerPass>) -> Result<()> {
        let pass = &mut ctx.accounts.learner_pass;

        pass.learner = ctx.accounts.learner.key();
        pass.pool = ctx.accounts.pool.key();
        pass.completed_quests_bitmap = 0;
        pass.total_earned = 0;
        pass.reputation_score = 0;
        pass.bump = ctx.bumps.learner_pass;

        Ok(())
    }

    /// Dual-signed by Learner and Whitelisted Verifier to release a micro-payout
    /// upon verified completion of a specific quest index (0..15).
    pub fn claim_milestone(ctx: Context<ClaimMilestone>, quest_id: u8) -> Result<()> {
        require!(quest_id < MAX_QUESTS, GoodDeedError::InvalidQuestId);

        let clock = Clock::get()?;
        let pool = &mut ctx.accounts.pool;
        let pass = &mut ctx.accounts.learner_pass;

        // 1. Ensure quest bit has not been claimed yet
        let quest_mask: u16 = 1u16
            .checked_shl(quest_id as u32)
            .ok_or(GoodDeedError::InvalidQuestId)?;
        require!(
            (pass.completed_quests_bitmap & quest_mask) == 0,
            GoodDeedError::QuestAlreadyClaimed
        );

        // 2. Reset 24-hour rolling window if 86,400s have elapsed
        if clock
            .unix_timestamp
            .saturating_sub(pool.last_reset_unix)
            >= SECONDS_PER_DAY
        {
            pool.spent_today = 0;
            pool.last_reset_unix = clock.unix_timestamp;
        }

        // 3. Enforce verifier daily payout cap
        let new_spent_today = pool
            .spent_today
            .checked_add(pool.reward_per_quest)
            .ok_or(GoodDeedError::MathOverflow)?;
        require!(
            new_spent_today <= pool.daily_verifier_cap,
            GoodDeedError::DailyCapExceeded
        );

        // 4. Verify BountyPool PDA holds enough spendable lamports above rent-exempt reserve
        let pool_info = pool.to_account_info();
        let learner_info = ctx.accounts.learner.to_account_info();
        let rent_minimum = Rent::get()?.minimum_balance(pool_info.data_len());
        let spendable_lamports = pool_info
            .lamports()
            .checked_sub(rent_minimum)
            .ok_or(GoodDeedError::InsufficientPoolFunds)?;

        require!(
            spendable_lamports >= pool.reward_per_quest,
            GoodDeedError::InsufficientPoolFunds
        );

        // 5. Transfer reward lamports directly from program-owned BountyPool PDA to Learner
        **pool_info.try_borrow_mut_lamports()? = pool_info
            .lamports()
            .checked_sub(pool.reward_per_quest)
            .ok_or(GoodDeedError::MathOverflow)?;
        **learner_info.try_borrow_mut_lamports()? = learner_info
            .lamports()
            .checked_add(pool.reward_per_quest)
            .ok_or(GoodDeedError::MathOverflow)?;

        // 6. Update pool tracking & learner credential state atomically
        pool.spent_today = new_spent_today;
        pass.completed_quests_bitmap |= quest_mask;
        pass.total_earned = pass
            .total_earned
            .checked_add(pool.reward_per_quest)
            .ok_or(GoodDeedError::MathOverflow)?;
        pass.reputation_score = pass
            .reputation_score
            .checked_add(REPUTATION_PER_QUEST)
            .ok_or(GoodDeedError::MathOverflow)?;

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(pool_id: u64)]
pub struct CreatePool<'info> {
    #[account(mut)]
    pub sponsor: Signer<'info>,

    #[account(
        init,
        payer = sponsor,
        space = 8 + BountyPool::INIT_SPACE,
        seeds = [b"pool", sponsor.key().as_ref(), &pool_id.to_le_bytes()],
        bump
    )]
    pub pool: Account<'info, BountyPool>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct IssueLearnerPass<'info> {
    #[account(mut)]
    pub verifier: Signer<'info>,

    #[account(
        has_one = verifier @ GoodDeedError::UnauthorizedVerifier
    )]
    pub pool: Account<'info, BountyPool>,

    /// CHECK: Target youth learner wallet receiving the non-transferable pass
    pub learner: UncheckedAccount<'info>,

    #[account(
        init,
        payer = verifier,
        space = 8 + LearnerPass::INIT_SPACE,
        seeds = [b"pass", pool.key().as_ref(), learner.key().as_ref()],
        bump
    )]
    pub learner_pass: Account<'info, LearnerPass>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimMilestone<'info> {
    #[account(mut)]
    pub learner: Signer<'info>,

    #[account(mut)]
    pub verifier: Signer<'info>,

    #[account(
        mut,
        has_one = verifier @ GoodDeedError::UnauthorizedVerifier
    )]
    pub pool: Account<'info, BountyPool>,

    #[account(
        mut,
        seeds = [b"pass", pool.key().as_ref(), learner.key().as_ref()],
        bump = learner_pass.bump,
        has_one = pool @ GoodDeedError::InvalidLearnerPass,
        has_one = learner @ GoodDeedError::InvalidLearnerPass
    )]
    pub learner_pass: Account<'info, LearnerPass>,
}

#[account]
#[derive(InitSpace)]
pub struct BountyPool {
    pub sponsor: Pubkey,
    pub verifier: Pubkey,
    pub pool_id: u64,
    pub reward_per_quest: u64,
    pub daily_verifier_cap: u64,
    pub spent_today: u64,
    pub last_reset_unix: i64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct LearnerPass {
    pub learner: Pubkey,
    pub pool: Pubkey,
    pub completed_quests_bitmap: u16,
    pub total_earned: u64,
    pub reputation_score: u32,
    pub bump: u8,
}

#[error_code]
pub enum GoodDeedError {
    #[msg("Pool deposit, reward, or daily cap parameters are invalid.")]
    InvalidPoolParameters,
    #[msg("Signer is not the whitelisted verifier for this bounty pool.")]
    UnauthorizedVerifier,
    #[msg("Learner pass does not match the target pool or learner wallet.")]
    InvalidLearnerPass,
    #[msg("Quest ID must be between 0 and 15.")]
    InvalidQuestId,
    #[msg("Reward for this quest ID has already been claimed.")]
    QuestAlreadyClaimed,
    #[msg("Verifier has reached the 24-hour daily payout cap for this pool.")]
    DailyCapExceeded,
    #[msg("Bounty pool does not have enough spendable funds.")]
    InsufficientPoolFunds,
    #[msg("Arithmetic overflow occurred during calculation.")]
    MathOverflow,
}
