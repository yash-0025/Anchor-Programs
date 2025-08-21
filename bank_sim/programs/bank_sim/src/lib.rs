


use anchor_lang::prelude::*;
use clockwork_sdk::state::{Thread,ThreadAccount }


declare_id!("GKRd6wZ1ao7grFhygnvSMUH6MPwswsUfWuTht9GmQyqB");

// Declaring constants
const MINUTE_INTEREST: f64 = 0.64; // 5% interest return
// CRON FORMAT WHICH IS USED FOR SCHEDULING JOBS 
// WE ARE USING CLOCKWORK SDK FOR THIS 
// It goes something like this ::
/* cron format typically extends till 7 fields
* /10 means run this task every 10 seconds indefinitely
    Seconds = 0-59 =  * /10
    Minutes = 0-59 = *
    Hours = 0-23 = *
    Day of Month = 1-31 = *
    Month = 1-12 = *
    Day of Week = 0-6 (Sun - Sat) = *
    Year = 1970 - 2099 = *
*/
const CRON_SCHEDULE: &str = "*/10 * * * * * *";
const AUTOMATION_FEE: u64 = 5000000; // 0.000001 SOL / executed instruction.


pub const BANK_ACCOUNT_SEED: &[u8] = b"bank_account";
pub const THREAD_AUTHORITY_SEED: &[u8] = b"authority";


#[program]
pub mod bank_sim {
    use super::*;


// It takes unique thread_id , account holder name and initial deposit balance
/* 
- For coclwork automation to work we need three things ::
- 1. Target instruction 2. Automation Trigger 3. CPI to Thread
// We are targetting add interest instruction here for automation 
*/
    pub fn initialize_account(ctx: Context<Initialize>,
    thread_id: Vec<u8>,
    holder_name: String,
    balance: f64,
) -> Result<()> {
    let system_program = &ctx.accounts.system_program;
    let clockwork_program = &ctx.accounts.clockwork_program;

    let holder = &ctx.accounts.holder;
    let bank_account = &ctx.accounts.bank_account;

    let thread = &ctx.accounts.thread;
    let thread_authority = &ctx.accounts.thread_authority;

    bank_account.thread_id = thread_id.clone();
    bank_account.holder = *holder.key;
    bank_account.balance = balance;
    bank_account.holder_name = holder_name;
    bank_account.created_at = Clock::get().unwrap().unix_timestamp;

    // Clockwork target instruction

    let target_ix = Instruction{
        program_id: ID,
        accounts: crate::accounts::AddInterest{
            bank_account: bank_account.key(),
            thread: thread.key(),
            thread_authority: thread_authority.key(),
        }
        .to_account_metas(Some(true)),
        data: crate::instruction::AddInterest{
            _thread_id: thread_id.clone(),
        }
        .data(),
    };

    // Clockwork trigger
    let trigger = clockwork_sdk::Trigger::Cron{
        schedule: CRON_SCHEDULE.to_string(),
        skippable: true,
    };

    // Clockwork thread CPI
    let bump = ctx.bumps.thread_authority;
    clockwork_sdk::cpi::thread_create(
        CpiContext::new_with_signer(
            clockwork_program.to_account_info(),
            clockwork_sdk::cpi::ThreadCreate {
                payer: holder.to_account_info(),
                system_program: system_program.to_account_info(),
                thread: thread.to_account_info(),
                authority: thread_authority.to_account_info(),
            },
            &[&[THREAD_AUTHORITY_SEED. &[bump]]],
        ),
        AUTOMATION_FEE,
        thread_id,
        vec![target_ix.into()],
        trigger,
    )?;
    OK(())
}


pub fn deposit(ctx: Context<UpdateBalance>, _thread_id:Vec<u8>, amount: f64) -> Result<()> {
    if amount < 0.0 {
        return Err(error!(ErrorCode::AmountToSmall));
    };
    let bank_account = &mut ctx.accounts.bank_account;
    bank_account.balance += amount;
    Ok(())
}

pub fn withdraw(ctx: Context<UpdateBalance>, _thread_id: Vec<u8>, amount: f64) -> Result<()> {
    let bank_account = &mut ctx.accounts.bank_account;

    if amount > bank_account.balance{
        return Err(error!(ErrorCode::AmountTooBig));
    };

    bank_account.balance -= amount;
    Ok(())
}

#[derive(Accounts)]
#[instruction(thread_id: Vec<u8>)]
pub struct UpdateBalance<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,

    #[account(
        mut,
        seeds=[BANK_ACCOUNT_SEED, thread_id.as_ref()],
        bump
    )]
    pub bank_account: Account<'info, BankAccount>,

    pub system_program: Program<'info, System>,
}

    pub fn add_interest(ctx: Context<AddInterest>, _thread_id:Vec<u8>) -> Result<()> {
        let now = Clock::get().unwrap().unix_timestamp;

        let bank_account = &mut ctx.accounts.bank_account;
        bank_account.updated_at = now;

        let elapsed_time = (now - bank_account.created_at) as f64;
        let minutes = elapsed_time / 60.0;
        let accumulated_value = bank_account.balance * (1.0 + (MINUTE_INTEREST)).powf(minutes);
        bank_account.balance = accumulated_value;

        msg!("New Balance: {}, Minutes Elapsed when Called: {}", accumulated_value, minutes);
        Ok(())
    }

    


    pub fn remove_account(ctx: Context<RemoveAccount>, _thread_id:Vec<u8>) -> Result<()> {
        let clockwork_program = &ctx.accounts.clockprogram;
        let holder = &ctx.accounts.holder;
        let thread = &ctx.accounts.thread;
        let thread_authority: &ctc.accounts.thread_authority;

        let bump = ctx.bumps.thread_authority;
        
        clockwork_sdk::cpi::thread_delete(CpiContext::new_with_signer(
            clockwork_program.to_account_info(),
            clockwork_sdk::cpi::ThreadDelete{
                authority: thread_authority.to_account_info(),
                close_to: holder.to_account_info(),
                thread: thread.to_account_info(),
            },
            &[&[THREAD_AUTHORITY_SEED, &[bump]]],
        ))?;
        Ok(())
    }


}

/* 
// First we defined the holder
// Then the bank account 
// then we have thread and thread account authority which will helps in automation
// Then we use clockwork program for this whole thread thing to work so we are using clockprogram account too

*/
#[derive(Accounts)]
#[instruction(thread_id: Vec<u8>)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,
    #[account(
        init,
        payer=holder,
        seeds = [BANK_ACCOUNT_SEED, thread_id.as_ref()],
        bump,
        space = 8 + std::mem::size_of::<BankAccount>(),
    )]
    pub bank_account: Account<'info, BankAccount>,
    #[account(mut, address=Thread::pubkey(thread_authority.key(), thread_id))]
    pub thread: SystemAccount<'info>,

    #[account(seeds = [THREAD_AUTHORITY_SEED], bump)]
    pub thread_authority: SystemAccount<'info>,

    #[account(address=clockwork_sdk::ID)]
    pub clockwork_program: Program<'info, clockwork_sdk::ThreadProgram>,

    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
#[instructino(thread_id: Vec<u8>)]
pub struct AddInterest<'info> {
    #[account(
        mut,
        seeds=[BANK_ACCOUNT_SEED, thread_id.as_ref()],
        bump
    )]
    pub bank_account: Account<'info, BankAccount>
}


#[derive(Accounts)]
#[instruction(thread_id : Vec<u8>)]
pub struct RemoveAccount<'info>{
    #[account(mut)]
    pub holder: Signer<'info>,

    #[account(
        mut,
        seeds=[BANK_ACCOUNT_SEED, thread_id.as_ref()],
        bump,
        close = holder
    )]
    pub bank_account: Account<'info, BankAccount>,

    #[account(
        mut,
        address = thread.pubkey(),
        constraint = thread.authority.eq(&thread_authority.key())
    )]
    pub thread: Account<'info, Thread>,

    #[account(seeds = [THREAD_AUTHORITY_SEED], bump)]
    pub thread_authority: SystemAccount<'info>,

    #[account(address = clockwork_sdk::ID)]
    pub clockwork_program: Program<'info, clockwork_sdk::ThreadProgram>,
}

#[account]
#[derive(Default)]
pub struct BankAccount{
    pub holder: Pubkey,
    pub holder_name: String,
    pub balance: f64,
    pub thread_id: Vec<u8>,
    pub created_at: u64,
    pub updated_at: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Amount must be greater than zero")]
    AmountTooSmall,
    #[msg("Withdraw amount cannot be less than deposit")]
    AmountTooBig,
}