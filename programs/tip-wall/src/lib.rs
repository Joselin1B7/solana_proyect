use anchor_lang::prelude::*;

// No te preocupes por el ID, SolPG lo gestiona al dar clic en 'Deploy'
declare_id!("xiDEJpKv8eLcSunsBWQRUC795gSwVkqTEBoVnFCV1Wk");

#[program]
pub mod tip_wall {
    use super::*;

    pub fn inicializar_muro(ctx: Context<InicializarMuro>, nombre: String) -> Result<()> {
        let muro = &mut ctx.accounts.muro_pda;
        muro.autor = *ctx.accounts.autor.key;
        muro.nombre = nombre;
        muro.total_recibido = 0;
        Ok(())
    }

    pub fn enviar_propina(ctx: Context<EnviarPropina>, cantidad: u64) -> Result<()> {
        let muro = &mut ctx.accounts.muro_pda;

        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.pagador.key(),
            &muro.autor,
            cantidad,
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.pagador.to_account_info(),
                ctx.accounts.autor_cuenta.to_account_info(),
            ],
        )?;

        muro.total_recibido += cantidad;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct InicializarMuro<'info> {
    #[account(
        init, 
        payer = autor, 
        space = 8 + 32 + (4 + 40) + 8, 
        seeds = [b"muro_propina", autor.key().as_ref()], 
        bump
    )]
    pub muro_pda: Account<'info, MuroEstado>,
    #[account(mut)]
    pub autor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EnviarPropina<'info> {
    #[account(
        mut, 
        seeds = [b"muro_propina", autor_cuenta.key().as_ref()], 
        bump
    )]
    pub muro_pda: Account<'info, MuroEstado>,
    /// CHECK: Esta es la cuenta que recibe los fondos
    #[account(mut)]
    pub autor_cuenta: AccountInfo<'info>,
    #[account(mut)]
    pub pagador: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct MuroEstado {
    pub autor: Pubkey,
    pub nombre: String,
    pub total_recibido: u64,
}
