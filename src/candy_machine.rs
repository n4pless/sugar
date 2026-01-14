use anchor_client::{solana_sdk::pubkey::Pubkey, ClientError};
use anchor_lang::AnchorDeserialize;
use anyhow::{anyhow, Result};
use mpl_candy_machine_core::{CandyMachine, CandyMachineData};

// Use custom Candy Machine program ID from program_ids module
pub use crate::program_ids::CANDY_MACHINE_ID;
use crate::{config::data::SugarConfig, pdas::get_metadata_pda, setup::setup_client};

#[derive(Debug)]
pub struct ConfigStatus {
    pub index: u32,
    pub on_chain: bool,
}

pub fn get_candy_machine_state(
    sugar_config: &SugarConfig,
    candy_machine_id: &Pubkey,
) -> Result<CandyMachine> {
    let client = setup_client(sugar_config)?;
    let program = client.program(CANDY_MACHINE_ID);

    program.account(*candy_machine_id).map_err(|e| match e {
        ClientError::AccountNotFound => anyhow!("Candy Machine does not exist!"),
        _ => anyhow!(
            "Failed to deserialize Candy Machine account {}: {}",
            candy_machine_id.to_string(),
            e
        ),
    })
}

pub fn get_candy_machine_data(
    sugar_config: &SugarConfig,
    candy_machine_id: &Pubkey,
) -> Result<CandyMachineData> {
    let candy_machine = get_candy_machine_state(sugar_config, candy_machine_id)?;
    Ok(candy_machine.data)
}

pub fn load_candy_machine(
    sugar_config: &SugarConfig,
    candy_machine_id: &Pubkey,
) -> Result<(CandyMachine, Option<Pubkey>)> {
    let client = setup_client(sugar_config)?;
    let program = client.program(CANDY_MACHINE_ID);
    // retrieves the account data
    let data = program.rpc().get_account_data(candy_machine_id)?;
    let candy_machine = CandyMachine::deserialize(&mut &data[8..])?;

    let (_, collection_metadata) = get_metadata_pda(&candy_machine.collection_mint, &program)?;

    let rule_set = candy_machine.get_rule_set(&data, &collection_metadata)?;

    Ok((candy_machine, rule_set))
}
