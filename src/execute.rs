use std::env;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, MigrateMsg};
use crate::state::{Config, CLAIMABLE, CONFIG};
#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{
    to_binary, Addr, Coin, CosmosMsg, Deps, DepsMut, Env, MessageInfo, Response, StdError,
    StdResult, Uint128, WasmMsg,
};
use cw20::{BalanceResponse, Cw20ExecuteMsg, Cw20QueryMsg};

const CONTRACT_NAME: &str = "Cosmos-first-roulette-gaming";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");
// const MAXIMUM_SELECT: usize = 19;
const NATIVE_DENOM: &str = "uconst";

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    cw2::set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    /* Validate addresses */
    CONFIG.save(deps.storage, &msg.config)?;

    Ok(Response::new().add_attribute("action", "init_contract"))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn migrate(deps: DepsMut, _env: Env, _msg: MigrateMsg) -> StdResult<Response> {
    let version = cw2::get_contract_version(deps.storage)?;
    if version.contract != CONTRACT_NAME {
        return Err(StdError::generic_err("Can only upgrade from same type"));
    }
    if version.version != CONTRACT_VERSION {
        return Err(StdError::generic_err("Can only upgrade from same type"));
    }

    Ok(Response::default().add_attribute("action", "migrate_contract"))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::UpdateConfig { config } => execute_update_config(deps, info, config),
        ExecuteMsg::Withdraw {
            amount,
            betfi_amount,
        } => execute_withdraw(deps, info, amount, betfi_amount),
        ExecuteMsg::Claim { address } => execute_claim(deps, env, info, address),
    }
}

fn execute_update_config(
    deps: DepsMut,
    info: MessageInfo,
    config: Config,
) -> Result<Response, ContractError> {
    assert_is_admin(deps.as_ref(), info)?;

    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new().add_attribute("action", "update_config"))
}

fn execute_withdraw(
    deps: DepsMut,
    info: MessageInfo,
    amount: Uint128,
    betfi_amount: Uint128,
) -> Result<Response, ContractError> {
    assert_is_admin(deps.as_ref(), info)?;
    let config = CONFIG.load(deps.storage)?;

    let mut withdraw_messages: Vec<CosmosMsg> = Vec::new();

    if amount > Uint128::zero() {
        let native_token_transfer_msg =
            get_bank_transfer_to_msg(&config.admin, NATIVE_DENOM, amount)?;
        withdraw_messages.push(native_token_transfer_msg)
    }

    if betfi_amount > Uint128::zero() {
        let betfi_transfer_msg =
            get_cw20_transfer_msg(&config.betfi_token, &config.admin, betfi_amount)?;
        withdraw_messages.push(betfi_transfer_msg)
    }

    Ok(Response::new()
        .add_attribute("action", "withdaw_action")
        .add_messages(withdraw_messages))
}

fn execute_claim(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    claimer: Addr,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    assert_is_admin(deps.as_ref(), info)?;

    let mut claim_messages: Vec<CosmosMsg> = Vec::new();
    let time = env.block.time.seconds();
    println!("time, {}", time);

    let last_claim_time = CLAIMABLE.may_load(deps.storage, &claimer.to_string())?;
    if !last_claim_time.is_none() {
        let last_claim_time = last_claim_time.unwrap();
        if time - last_claim_time < config.claim_period {
            let a = time - last_claim_time;
            let b = config.claim_period;
            println!("in the execute {} {}", a, b);
            return Err(ContractError::AlreadyClaimed {});
        }
    }

    let native_token_transfer_msg =
        get_bank_transfer_to_msg(&claimer, NATIVE_DENOM, config.claim_native_amount)?;
    claim_messages.push(native_token_transfer_msg);

    let betfi_transfer_msg =
        get_cw20_transfer_msg(&config.betfi_token, &claimer, config.claim_betfi_amount)?;
    claim_messages.push(betfi_transfer_msg);

    CLAIMABLE.save(deps.storage, &claimer.to_string(), &time)?;

    Ok(Response::new()
        .add_attribute("action", "claim")
        .add_messages(claim_messages))
}

pub fn get_cw20_transfer_msg(
    token_addr: &Addr,
    recipient: &Addr,
    amount: Uint128,
) -> StdResult<CosmosMsg> {
    let transfer_cw20_msg = Cw20ExecuteMsg::Transfer {
        recipient: recipient.into(),
        amount,
    };

    let exec_cw20_transfer_msg = WasmMsg::Execute {
        contract_addr: token_addr.into(),
        msg: to_binary(&transfer_cw20_msg)?,
        funds: vec![],
    };

    let cw20_transfer_msg: CosmosMsg = exec_cw20_transfer_msg.into();
    Ok(cw20_transfer_msg)
}

pub fn get_cw20_transfer_from_msg(
    token_addr: &Addr,
    owner: &Addr,
    recipient: &Addr,
    amount: Uint128,
) -> StdResult<CosmosMsg> {
    let transfer_cw20_msg = Cw20ExecuteMsg::TransferFrom {
        owner: owner.into(),
        recipient: recipient.into(),
        amount,
    };

    let exec_cw20_transfer_msg = WasmMsg::Execute {
        contract_addr: token_addr.into(),
        msg: to_binary(&transfer_cw20_msg)?,
        funds: vec![],
    };

    let cw20_transfer_msg: CosmosMsg = exec_cw20_transfer_msg.into();
    Ok(cw20_transfer_msg)
}

pub fn get_cw20_burn_from_msg(
    token_addr: &Addr,
    owner: &Addr,
    amount: Uint128,
) -> StdResult<CosmosMsg> {
    let burn_cw20_msg = Cw20ExecuteMsg::BurnFrom {
        owner: owner.into(),
        amount,
    };
    let exec_cw20_burn_msg = WasmMsg::Execute {
        contract_addr: token_addr.into(),
        msg: to_binary(&burn_cw20_msg)?,
        funds: vec![],
    };

    let cw20_burn_msg: CosmosMsg = exec_cw20_burn_msg.into();
    Ok(cw20_burn_msg)
}

pub fn get_bank_transfer_to_msg(
    recipient: &Addr,
    denom: &str,
    amount: Uint128,
) -> StdResult<CosmosMsg> {
    let transfer_bank_msg = cosmwasm_std::BankMsg::Send {
        to_address: recipient.into(),
        amount: vec![Coin {
            denom: denom.to_string(),
            amount,
        }],
    };

    let transfer_bank_cosmos_msg: CosmosMsg = transfer_bank_msg.into();
    Ok(transfer_bank_cosmos_msg)
}

fn assert_is_admin(deps: Deps, info: MessageInfo) -> StdResult<bool> {
    let config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(StdError::generic_err(format!(
            "Only the admin can execute this function. Admin: {}, Sender: {}",
            config.admin, info.sender
        )));
    }

    Ok(true)
}
