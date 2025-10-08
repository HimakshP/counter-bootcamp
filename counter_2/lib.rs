use anchor_lang::prelude::*;

declare_id!("9ikGpke7fNhHoNAr61WXXmi6GpeB7Qby8cBeUsc8M4jo");

pub const ANCHOR_DISCRIMINATOR_LEN: usize = 8;

#[program]
pub mod favourites {
    use super::*;

    pub fn set_favourites(
        context: Context<SetFavourites>,
        favourite_number: u8,
        favourite_colors: String,
        favourite_cousines: Vec<String>
    ) -> Result<()> {
        msg!("Greetings from {}", context.program_id);

        let user_public_key = context.accounts.user.key();

        msg!(
            "User {user_public_key}'s favourite number is {favourite_number}, favourite color is {favourite_colors}, and favourite cousines are {favourite_cousines:?"
        );

        context.accounts.favourites.set_inner(Favourites {
            favourite_number,
            favourite_colors,
            favourite_cousines,
        });

        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Favourites {
    pub favourite_number: u8,

    #[max_length(50)]
    pub favourite_colors: String,

    #[max_length(3, 50)]
    pub favourite_cousines: Vec<String>,
}

#[derive(Accounts)]
pub struct SetFavourites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = Favourites::ANCHOR_DISCRIMINATOR_LEN + Favourites::LEN,
        seeds = [b"favourites", user.key().as_ref()],
        bump
    )]
    pub favourites: Account<'info, Favourites>,

    pub system_program: Program<'info, System>,
}
