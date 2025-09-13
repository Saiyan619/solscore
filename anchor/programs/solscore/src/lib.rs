use anchor_lang::prelude::*;
use anchor_lang::InitSpace;
use anchor_spl::token::{TokenAccount, Mint, Token, Transfer, CloseAccount};

declare_id!("JAVuBXeBZqXNtS73azhBDAoYaaAFfo4gWXoZe2e7Jf8H");

#[program]
pub mod solscore {
    use super::*;
    // Create Market 
   pub fn initialize(ctx: Context<InitializeMarket>, 
    league_name: String,
    season:String,
    team:Vec<String>,
    odds:Vec<u64>
    ) -> Result<()> {
        let market=&mut ctx.accounts.market;
        market.admin=ctx.accounts.admin.key();
        market.league_name=league_name;
        market.season=season;
        market.teams=team;
        market.odds=odds;
        market.is_closed=false;
        market.is_resolved=false;
        market.total_pool=0;
        market.winning_team_index=None;
        market.vault_bump=ctx.bumps.vault;
        market.created_at=Clock::get()?.unix_timestamp;
        msg!("Market initialized: {} {}", market.league_name, market.season);
        Ok(())
    }
}

//Accounts needed For Creating Market 
#[derive(Accounts)]
#[instruction(league_name:String, season:String)]
pub struct InitializeMarket<'info> {
    #[account(init, 
    payer = admin, 
    space = 8 + Market::INIT_SPACE,
    seeds=[b"market", league_name.as_bytes(), season.as_bytes()],
    bump
    )]
    pub market: Account<'info, Market>,

    #[account(init,
    payer=admin,
    seeds=[b"vault", market.key().as_ref()],
    bump,
    token::mint=mint,
    token::authority=market)]
    pub vault:Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub admin: Signer<'info>,
    
    pub token_program:Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent:Sysvar<'info, Rent>
}

//Accounts needed For Closing Market 
#[derive(Accounts)]
pub struct CloseMarket<'info>{
    #[account(mut,
    has_one=admin)]
    pub market:Account<'info, Market>,

    pub admin:Signer<'info>
}

//Accounts needed For Resolving Market 
#[derive(Accounts)]
pub struct ResolveMarket<'info>{
    #[account(mut,
    has_one=admin)]
    pub market:Account<'info, Market>,

    pub admin:Signer<'info>
}

//Accounts needed For Placing Bet 
#[derive(Accounts)]
pub struct PlaceBet<'info>{
    #[account(init,
    payer=user,
    space=8 + Bet::INIT_SPACE,
    seeds=[b"bet", user.key().as_ref(), market.key().as_ref()],
    bump
    )]
    pub bet:Account<'info, Bet>,

    #[account(mut)]
    pub market:Account<'info, Market>,

    #[account(mut,
    seeds=[b"vault", market.key().as_ref()],
    bump=market.vault_bump)]
    pub vault:Account<'info, TokenAccount>,

    #[account(mut,token::mint=mint, token::authority=user)]
    pub user_token_account:Account<'info, TokenAccount>,

    #[account(mut)]
    user:Signer<'info>,

    mint:Account<'info, Mint>,
    token_program:Program<'info, Token>,
    system_program:Program<'info, System>
}

// //Accounts needed For Claiming Payout
#[derive(Accounts)]
pub struct ClaimPayout <'info>{
    #[account(mut)]
    pub market:Account<'info, Market>,

    #[account(mut,token::mint=mint,seeds=[b"vault",market.key().as_ref()],bump=market.vault_bump)]
    pub vault:Account<'info, TokenAccount>,

    #[account(mut, has_one=user, seeds=[b"bet",user.key().as_ref(), market.key().as_ref()],bump)]
    pub bet:Account<'info, Bet>,

    #[account(mut,token::mint=mint, token::authority=user)]
    pub user_token_account:Account<'info, TokenAccount>,
    
    pub user:Signer<'info>,
    mint:Account<'info, Mint>,
    token_program:Program<'info, Token>,
    system_program:Program<'info, System>
}

