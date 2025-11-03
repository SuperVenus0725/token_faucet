use cosmwasm_std::entry_point;
use cosmwasm_std::{to_binary, Addr, Binary, Deps, Env, Order, StdResult, Uint128};

use crate::msg::{ClaimableResponse, ConfigResponse, QueryMsg};
use crate::state::{CLAIMABLE, CONFIG};

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Config {} => to_binary(&query_config(deps)?),
        QueryMsg::IsClaimalbe { address } => to_binary(&query_is_claimble(deps, env, address)?),
    }
}

fn query_config(deps: Deps) -> StdResult<ConfigResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse { config })
}

fn query_is_claimble(deps: Deps, env: Env, claimer: Addr) -> StdResult<ClaimableResponse> {
    let time = env.block.time.seconds();
    let last_claim_time = CLAIMABLE.may_load(deps.storage, &claimer.to_string())?;
    if last_claim_time.is_none() {
        Ok(ClaimableResponse {
            last_claim_time: 0,
            crr_time: time,
        })
    } else {
        Ok(ClaimableResponse {
            last_claim_time: last_claim_time.unwrap(),
            crr_time: time,
        })
    }
}
