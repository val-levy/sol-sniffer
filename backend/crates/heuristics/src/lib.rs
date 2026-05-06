use serde::Serialize;
use solana_sdk::{instruction::CompiledInstruction, pubkey::Pubkey};
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Flag {
    pub code: &'static str,
    pub severity: u8,
    pub message: String,
}

impl Flag {
    pub fn new(code: &'static str, severity: u8, message: impl Into<String>) -> Self {
        Self {
            code,
            severity,
            message: message.into(),
        }
    }
}

fn token_program_ids() -> [Pubkey; 2] {
    [
        Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
            .expect("valid spl-token program id"),
        Pubkey::from_str("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb")
            .expect("valid spl-token-2022 program id"),
    ]
}

fn instruction_program_id<'a>(
    instruction: &CompiledInstruction,
    account_keys: &'a [Pubkey],
) -> Option<&'a Pubkey> {
    account_keys.get(instruction.program_id_index as usize)
}

pub fn check_set_authority(
    instruction: &CompiledInstruction,
    account_keys: &[Pubkey],
) -> Option<Flag> {
    let program_id = instruction_program_id(instruction, account_keys)?;
    if !token_program_ids().iter().any(|known| known == program_id) {
        return None;
    }

    if instruction.data.first().copied() == Some(6) {
        return Some(Flag::new(
            "set_authority",
            40,
            "token authority change detected",
        ));
    }

    None
}

pub fn check_close_account(
    instruction: &CompiledInstruction,
    account_keys: &[Pubkey],
) -> Option<Flag> {
    let program_id = instruction_program_id(instruction, account_keys)?;
    if !token_program_ids().iter().any(|known| known == program_id) {
        return None;
    }

    if instruction.data.first().copied() == Some(9) {
        return Some(Flag::new(
            "close_account",
            20,
            "token account close detected",
        ));
    }

    None
}

pub fn check_large_lamport_transfer(lamports: u64) -> Option<Flag> {
    if lamports >= solana_sdk::native_token::LAMPORTS_PER_SOL {
        return Some(Flag::new(
            "large_lamport_transfer",
            30,
            format!("large lamport transfer detected: {lamports}"),
        ));
    }

    None
}

pub fn check_unknown_program(program_id: &Pubkey, known_programs: &[Pubkey]) -> Option<Flag> {
    if known_programs.iter().any(|known| known == program_id) {
        return None;
    }

    Some(Flag::new(
        "unknown_program",
        20,
        format!("unknown program id: {program_id}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::instruction::CompiledInstruction;
    use std::str::FromStr;

    fn account_keys() -> Vec<Pubkey> {
        vec![
            Pubkey::from_str("11111111111111111111111111111111").unwrap(),
            Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").unwrap(),
        ]
    }

    #[test]
    fn detects_token_set_authority() {
        let instruction = CompiledInstruction::new_from_raw_parts(1, vec![6], vec![]);
        assert!(check_set_authority(&instruction, &account_keys()).is_some());
    }

    #[test]
    fn detects_token_close_account() {
        let instruction = CompiledInstruction::new_from_raw_parts(1, vec![9], vec![]);
        assert!(check_close_account(&instruction, &account_keys()).is_some());
    }

    #[test]
    fn ignores_known_programs() {
        let program_id = account_keys()[0];
        assert!(check_unknown_program(&program_id, &account_keys()).is_none());
    }
}
