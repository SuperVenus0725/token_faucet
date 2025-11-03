use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Uint128};

use crate::state::Config;

#[cw_serde]
pub struct InstantiateMsg {
    pub config: Config,
}

#[cw_serde]
pub enum ExecuteMsg {
    UpdateConfig {
        config: Config,
    },
    Withdraw {
        amount: Uint128,
        betfi_amount: Uint128,
    },
    Claim {
        address: Addr,
    },
}

#[cw_serde]
pub enum QueryMsg {
    Config {},
    IsClaimalbe { address: Addr },
}

#[cw_serde]
pub struct MigrateMsg {}

#[cw_serde]
pub struct ConfigResponse {
    pub config: Config,
}

#[cw_serde]
pub struct ClaimableResponse {
    pub last_claim_time: u64,
    pub crr_time: u64,
}
