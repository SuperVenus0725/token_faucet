use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Decimal, Uint128};
use cw_storage_plus::{Item, Map};

pub const CONFIG: Item<Config> = Item::new("config");
pub const CLAIMABLE: Map<&str, u64> = Map::new("claim flag");

#[cw_serde]
pub struct Config {
    pub admin: Addr,
    pub betfi_token: Addr,
    pub claim_betfi_amount: Uint128,
    pub claim_native_amount: Uint128,
    pub claim_period: u64,
}
