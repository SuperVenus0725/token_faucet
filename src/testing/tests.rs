use std::{env, vec};

// use cosmwasm_std::testing::mock_env;
use cosmwasm_std::{
    testing::mock_env, Addr, BlockInfo, Coin, Empty, StdResult, Timestamp, Uint128,
};

use cw20::{BalanceResponse, Cw20Coin, Cw20QueryMsg};

use cw_multi_test::{App, BankSudo, Contract, ContractWrapper, Executor, SudoMsg};

use crate::{
    msg::{ExecuteMsg, InstantiateMsg, QueryMsg},
    state::Config,
};

use cw20_base::msg::InstantiateMsg as Cw20InstantiateMsg;

fn mock_app() -> App {
    App::default()
}

pub fn contract_faucet() -> Box<dyn Contract<Empty>> {
    let contract = ContractWrapper::new(
        crate::execute::execute,
        crate::execute::instantiate,
        crate::query::query,
    );
    Box::new(contract)
}

pub fn cw20_contract() -> Box<dyn Contract<Empty>> {
    let contract = ContractWrapper::new(
        cw20_base::contract::execute,
        cw20_base::contract::instantiate,
        cw20_base::contract::query,
    );
    Box::new(contract)
}

fn init_faucet_contract(router: &mut App) -> Addr {
    let msg = InstantiateMsg {
        config: Config {
            admin: Addr::unchecked("admin"),
            betfi_token: Addr::unchecked("betfi_token"),
            claim_betfi_amount: Uint128::new(5000),
            claim_native_amount: Uint128::new(1000),
            claim_period: 3000,
        },
    };
    let roulette_id = router.store_code(contract_faucet());

    let faucet_contract = router
        .instantiate_contract(
            roulette_id,
            Addr::unchecked("admin"),
            &msg,
            &[],
            "faucet",
            Some("admin".to_string()),
        )
        .unwrap();

    faucet_contract
}

fn init_betfi_contract(router: &mut App, faucet_address: &Addr) -> Addr {
    let msg = Cw20InstantiateMsg {
        name: "BETFI".to_string(),
        symbol: "BETFI".to_string(),
        decimals: 6,
        initial_balances: vec![Cw20Coin {
            address: faucet_address.to_string(),
            amount: Uint128::new(50000),
        }],
        mint: None,
        marketing: None,
    };
    let roulette_id = router.store_code(cw20_contract());

    let roulette_contract = router
        .instantiate_contract(
            roulette_id,
            Addr::unchecked("admin"),
            &msg,
            &[],
            "roulette",
            Some("admin".to_string()),
        )
        .unwrap();

    roulette_contract
}

fn mint_sei_in_faucet(router: &mut App, faucet_address: &Addr) -> StdResult<()> {
    router
        .sudo(SudoMsg::Bank(BankSudo::Mint {
            to_address: faucet_address.to_string(),
            amount: vec![Coin {
                denom: "usei".to_string(),
                amount: Uint128::new(10000),
            }],
        }))
        .unwrap();

    Ok(())
}

fn native_token_balance(router: &mut App, address: &Addr) -> Uint128 {
    let native_token_balance = router
        .wrap()
        .query_balance(address.clone(), "usei".to_string())
        .unwrap();
    native_token_balance.amount
}

fn cw20_balance(router: &mut App, address: &Addr, token_contract: &Addr) -> Uint128 {
    let token_balance: BalanceResponse = router
        .wrap()
        .query_wasm_smart(
            token_contract,
            &Cw20QueryMsg::Balance {
                address: address.to_string(),
            },
        )
        .unwrap();

    token_balance.balance
}

#[test]
fn test_update_config() {
    let mut router = mock_app();
    let mut env = mock_env();

    let faucet_address = init_faucet_contract(&mut router);
    let betfi_token = init_betfi_contract(&mut router, &faucet_address);
    mint_sei_in_faucet(&mut router, &faucet_address).unwrap();

    let ts = Timestamp::from_seconds(1);

    router.set_block(BlockInfo {
        height: 1,
        time: ts,
        chain_id: "1".to_string(),
    });

    router
        .execute_contract(
            Addr::unchecked("admin"),
            faucet_address.clone(),
            &ExecuteMsg::UpdateConfig {
                config: Config {
                    admin: Addr::unchecked("admin"),
                    betfi_token: betfi_token.clone(),
                    claim_betfi_amount: Uint128::new(5000),
                    claim_native_amount: Uint128::new(1000),
                    claim_period: 3000,
                },
            },
            &[],
        )
        .unwrap();

    let faucet_betfi_amount = native_token_balance(&mut router, &faucet_address);
    let faucet_native_amount = cw20_balance(&mut router, &faucet_address, &betfi_token);

    let user_betfi_amount = native_token_balance(&mut router, &Addr::unchecked("user1"));
    let user_native_amount = cw20_balance(&mut router, &Addr::unchecked("user1"), &betfi_token);

    println!("before claim");
    println!("faucet, {}, {}", faucet_betfi_amount, faucet_native_amount);
    println!("user, {}, {}", user_betfi_amount, user_native_amount);

    router
        .execute_contract(
            Addr::unchecked("admin"),
            faucet_address.clone(),
            &ExecuteMsg::Claim {
                address: Addr::unchecked("user1"),
            },
            &[],
        )
        .unwrap();

    let faucet_betfi_amount = native_token_balance(&mut router, &faucet_address);
    let faucet_native_amount = cw20_balance(&mut router, &faucet_address, &betfi_token);

    let user_betfi_amount = native_token_balance(&mut router, &Addr::unchecked("user1"));
    let user_native_amount = cw20_balance(&mut router, &Addr::unchecked("user1"), &betfi_token);

    println!("after claim");
    println!("faucet, {}, {}", faucet_betfi_amount, faucet_native_amount);
    println!("user, {}, {}", user_betfi_amount, user_native_amount);

    let ts = Timestamp::from_seconds(3001);

    router.set_block(BlockInfo {
        height: 1,
        time: ts,
        chain_id: "1".to_string(),
    });

    router
        .execute_contract(
            Addr::unchecked("admin"),
            faucet_address.clone(),
            &ExecuteMsg::Claim {
                address: Addr::unchecked("user1"),
            },
            &[],
        )
        .unwrap();

    // let is_claimable: bool = router
    //     .wrap()
    //     .query_wasm_smart(
    //         faucet_address,
    //         &QueryMsg::IsClaimalbe {
    //             address: Addr::unchecked("user1"),
    //         },
    //     )
    //     .unwrap();

    // assert_eq!(is_claimable, false)
}
