use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
};

/// entrypoint для программы
entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Solana Counter program entrypoint");

    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    // данные в аккаунте — это наше число
    let mut data = account.try_borrow_mut_data()?;

    if instruction_data.len() == 1 {
        match instruction_data[0] {
            0 => {
                // увеличить на 1
                data[0] = data[0].wrapping_add(1);
                msg!("Counter incremented: {}", data[0]);
            }
            1 => {
                // сбросить в 0
                data[0] = 0;
                msg!("Counter reset");
            }
            _ => {
                msg!("Unknown instruction");
            }
        }
    }

    Ok(())
}
