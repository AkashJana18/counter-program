use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint::{ProgramResult, entrypoint},
    msg,
    pubkey::Pubkey,
};

use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize)]
struct Counter {
    count: u32,
    authority: Pubkey,
}

#[derive(BorshSerialize, BorshDeserialize)]
enum Instructions {
    Increase(u32),
    Decrease(u32),
}

entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instructions: &[u8],
) -> ProgramResult {
    msg!("Counter Program");
    let mut iter = accounts.iter();
    let counter_account = next_account_info(&mut iter)?;

    if !counter_account.is_signer {
        return Err(solana_program::program_error::ProgramError::MissingRequiredSignature);
    }

    let counter = Counter::try_from_slice(&counter_account.data.borrow())?;
    let instruction = Instructions::try_from_slice(&instructions)?;

    match instruction {
        Instructions::Increase(x) => counter.count + x,
        Instructions::Decrease(x) => counter.count - x,
    };

    counter.serialize(&mut *counter_account.data.borrow_mut())?;

    Ok(())
}
