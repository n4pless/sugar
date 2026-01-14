//! Custom Program IDs for the Sugar CLI
//!
//! This module defines the program IDs for interacting with custom deployed
//! Metaplex programs. Update these IDs to match your deployed program addresses.

use anchor_client::solana_sdk::pubkey::Pubkey;
use solana_program::declare_id;

// =============================================================================
// CUSTOM PROGRAM IDS - Update these to match your deployed programs
// =============================================================================

/// Token Metadata Program ID (using original Metaplex program)
pub mod token_metadata {
    use super::*;
    declare_id!("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");
}

/// Candy Machine Core Program ID
/// Original Metaplex: CndyV3LdqHUfDLmE5naZjVN8rBZz4tqhdefbAnjHG3JR
pub mod candy_machine {
    use super::*;
    declare_id!("C4uXQZUKbtAqw6CxbQPG5vYYtpfmdQbWifam7DHX8xHz");
}

/// Candy Guard Program ID
/// Original Metaplex: Guard1JwRhJkVH6XZhzoYxeBVQe872VH6QggF4BWmS9g
pub mod candy_guard {
    use super::*;
    declare_id!("4v2v6Vt7vBZEa5JH2rYghZBziT2KY6hvxmQYUC8jhhHa");
}

// Re-export for convenience
pub use candy_guard::ID as CANDY_GUARD_ID;
pub use candy_machine::ID as CANDY_MACHINE_ID;
pub use token_metadata::ID as TOKEN_METADATA_ID;

/// Token Metadata Program ID as a string (for use in constants)
pub const TOKEN_METADATA_PROGRAM_STR: &str = "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s";

// =============================================================================
// PDA FINDING FUNCTIONS
// These replicate mpl_token_metadata's functions but use our custom program ID
// =============================================================================

/// Prefix used for PDAs to avoid certain collision attacks
/// (https://en.wikipedia.org/wiki/Alarm_fatigue#Security_fatigue)
const PREFIX: &str = "metadata";

/// Find the metadata account PDA for a given mint
pub fn find_metadata_account(mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[PREFIX.as_bytes(), TOKEN_METADATA_ID.as_ref(), mint.as_ref()],
        &TOKEN_METADATA_ID,
    )
}

/// Find the master edition account PDA for a given mint
pub fn find_master_edition_account(mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            PREFIX.as_bytes(),
            TOKEN_METADATA_ID.as_ref(),
            mint.as_ref(),
            "edition".as_bytes(),
        ],
        &TOKEN_METADATA_ID,
    )
}

/// Find the edition marker PDA
pub fn find_edition_account(mint: &Pubkey, edition_number: u64) -> (Pubkey, u8) {
    let edition_number_string = (edition_number / 248).to_string();
    Pubkey::find_program_address(
        &[
            PREFIX.as_bytes(),
            TOKEN_METADATA_ID.as_ref(),
            mint.as_ref(),
            "edition".as_bytes(),
            edition_number_string.as_bytes(),
        ],
        &TOKEN_METADATA_ID,
    )
}

/// Find the collection authority record PDA
pub fn find_collection_authority_account(
    mint: &Pubkey,
    collection_authority: &Pubkey,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            PREFIX.as_bytes(),
            TOKEN_METADATA_ID.as_ref(),
            mint.as_ref(),
            "collection_authority".as_bytes(),
            collection_authority.as_ref(),
        ],
        &TOKEN_METADATA_ID,
    )
}

/// Find the token record PDA
pub fn find_token_record_account(mint: &Pubkey, token: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            PREFIX.as_bytes(),
            TOKEN_METADATA_ID.as_ref(),
            mint.as_ref(),
            "token_record".as_bytes(),
            token.as_ref(),
        ],
        &TOKEN_METADATA_ID,
    )
}

/// Find the metadata delegate record PDA
pub fn find_metadata_delegate_record_account(
    mint: &Pubkey,
    delegate_role: &str,
    update_authority: &Pubkey,
    delegate: &Pubkey,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            PREFIX.as_bytes(),
            TOKEN_METADATA_ID.as_ref(),
            mint.as_ref(),
            delegate_role.as_bytes(),
            update_authority.as_ref(),
            delegate.as_ref(),
        ],
        &TOKEN_METADATA_ID,
    )
}
