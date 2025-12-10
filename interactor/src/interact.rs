#![allow(non_snake_case)]

pub mod config;

use config::Config;
use multiversx_sc_snippets::imports::*;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    path::Path,
};
use subscription::subscription_proxy::SubscriptionContractProxy;
use multiversx_sc_snippets::test_wallets;

const STATE_FILE: &str = "state.toml";
const CONTRACT_ABI_PATH: &str = "mxsc:../output/subscription.mxsc.json";

pub async fn subscription_cli() {
    env_logger::init();

    let mut args = std::env::args();
    let _ = args.next();
    let cmd = args.next().expect("at least one argument required");
    let config = Config::new_config();
    let mut interact = ContractInteract::new(config).await;
    match cmd.as_str() {
        "deploy" => { let _ = interact.deploy().await; },
        "upgrade" => interact.upgrade().await,
        "create_football_slot" => {
            let _ = interact.create_football_slot(10,12, 8).await;
        }
        "participate_to_football_slot" => interact.participate_to_football_slot(8, interact.wallet_address.clone()).await,
        "cancel_football_slot" => interact.cancel_football_slot().await,
        "set_football_field_manager" => interact.set_football_field_manager(test_wallets::bob().to_address()).await,
        "pay_court" => interact.pay_court(interact.wallet_address.clone()).await,
        "set_football_field_court_cost" => interact.set_football_field_court_cost(8).await,
        "confirm_slot" => interact.confirm_slot(interact.wallet_address.clone()).await,
        "get_slot_status" => interact.get_slot_status(interact.wallet_address.clone()).await,
        _ => panic!("unknown command: {}", &cmd),
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    contract_address: Option<Bech32Address>,
}

impl State {
    // Deserializes state from file
    pub fn load_state() -> Self {
        if Path::new(STATE_FILE).exists() {
            let mut file = std::fs::File::open(STATE_FILE).unwrap();
            let mut content = String::new();
            file.read_to_string(&mut content).unwrap();
            toml::from_str(&content).unwrap()
        } else {
            Self::default()
        }
    }

    /// Sets the contract address
    pub fn set_address(&mut self, address: Bech32Address) {
        self.contract_address = Some(address);
    }

    /// Returns the contract address
    pub fn current_address(&self) -> &Bech32Address {
        self.contract_address
            .as_ref()
            .expect("no known contract, deploy first")
    }
}

impl Drop for State {
    // Serializes state to file
    fn drop(&mut self) {
        let mut file = std::fs::File::create(STATE_FILE).unwrap();
        file.write_all(toml::to_string(self).unwrap().as_bytes())
            .unwrap();
    }
}

pub struct ContractInteract {
    interactor: Interactor,
    wallet_address: Address,
    contract_code: BytesValue,
    state: State,
}

impl ContractInteract {
    pub async fn set_wallet_address(&mut self, wallet: Wallet) {
        self.wallet_address = wallet.to_address().into();
        self.interactor.register_wallet(wallet).await;
    }
}

impl ContractInteract {
    pub async fn new(config: Config) -> Self {
        let mut interactor = Interactor::new(config.gateway_uri())
            .await
            .use_chain_simulator(config.use_chain_simulator());

        interactor.set_current_dir_from_workspace("subscription");
        let wallet_address = interactor.register_wallet(test_wallets::alice()).await;

        // Useful in the chain simulator setting
        // generate blocks until ESDTSystemSCAddress is enabled
        interactor.generate_blocks_until_all_activations().await;

        let contract_code =
            BytesValue::interpret_from(CONTRACT_ABI_PATH, &InterpreterContext::default());

        ContractInteract {
            interactor,
            wallet_address,
            contract_code,
            state: State::load_state(),
        }
    }

    pub async fn deploy(&mut self) -> Bech32Address {
        let new_address = self
            .interactor
            .tx()
            .from(&self.wallet_address)
            .gas(30_000_000u64)
            .typed(SubscriptionContractProxy)
            .init()
            .code(&self.contract_code)
            .returns(ReturnsNewAddress)
            .run()
            .await;
        let new_address_bech32 = new_address.to_bech32_default();
        println!("new address: {new_address_bech32}");
        self.state.set_address(new_address_bech32.clone());
        new_address_bech32
    }

    pub async fn upgrade(&mut self) {
        let response = self
            .interactor
            .tx()
            .to(self.state.current_address())
            .from(&self.wallet_address)
            .gas(30_000_000u64)
            .typed(SubscriptionContractProxy)
            .upgrade()
            .code(&self.contract_code)
            .code_metadata(CodeMetadata::UPGRADEABLE)
            .returns(ReturnsResultUnmanaged)
            .run()
            .await;

        println!("Result: {response:?}");
    }

    pub async fn create_football_slot(
        &mut self,
        starts_at: u64,
        ends_at: u64,
        egld_amount: u128,
    ) {
        let egld_amount = BigUint::<StaticApi>::from(egld_amount);

        let response = self
            .interactor
            .tx()
            .from(&self.wallet_address)
            .to(self.state.current_address())
            .gas(30_000_000u64)
            .typed(SubscriptionContractProxy)
            .create_football_slot(starts_at, ends_at)
            .egld(egld_amount)
            .returns(ReturnsResultUnmanaged)
            .run()
            .await;

        println!("Result: {response:?}");
    }

    pub async fn participate_to_football_slot(&mut self, egld_amount: u128, user: Address) {
        let egld_amount = BigUint::<StaticApi>::from(egld_amount);

        let response = self
            .interactor
            .tx()
            .from(&self.wallet_address)
            .to(self.state.current_address())
            .gas(30_000_000u64)
            .typed(SubscriptionContractProxy)
            .participate_to_football_slot(user)
            .egld(egld_amount)
            .returns(ReturnsResultUnmanaged)
            .run()
            .await;

        println!("Result: {response:?}");
    }

    pub async fn cancel_football_slot(&mut self) {
        let response = self
            .interactor
            .tx()
            .from(&self.wallet_address)
            .to(self.state.current_address())
            .gas(30_000_000u64)
            .typed(SubscriptionContractProxy)
            .cancel_football_slot()
            .returns(ReturnsResultUnmanaged)
            .run()
            .await;

        println!("Result: {response:?}");
    }

    pub async fn set_football_field_manager(&mut self, address: Address) {
        let response = self
        .interactor
        .tx()
        .from(&self.wallet_address)
        .to(self.state.current_address())
        .gas(30_000_000u64)
        .typed(SubscriptionContractProxy)
        .set_football_field_manager(address)
        .returns(ReturnsResultUnmanaged)
        .run()
        .await;

        println!("Result: {response:?}");
    }

    pub async fn pay_court(&mut self, address: Address) {
        let response = self
        .interactor
        .tx()
        .from(&self.wallet_address)
        .to(self.state.current_address())
        .gas(30_000_000u64)
        .typed(SubscriptionContractProxy)
        .pay_court(address)
        .returns(ReturnsResultUnmanaged)
        .run()
        .await;

        println!("Result: {response:?}");
    }

    pub async fn set_football_field_court_cost(&mut self, deposit_per_hour: u64) {
        let response = self
        .interactor
        .tx()
        .from(&self.wallet_address)
        .to(self.state.current_address())
        .gas(30_000_000u64)
        .typed(SubscriptionContractProxy)
        .set_football_field_court_cost(deposit_per_hour)
        .returns(ReturnsResultUnmanaged)
        .run()
        .await;

        println!("Result: {response:?}");
    }

    pub async fn confirm_slot(&mut self, address: Address) {
        let response = self
        .interactor
        .tx()
        .from(&self.wallet_address)
        .to(self.state.current_address())
        .gas(30_000_000u64)
        .typed(SubscriptionContractProxy)
        .confirm_slot(address)
        .returns(ReturnsResultUnmanaged)
        .run()
        .await;

        println!("Result: {response:?}");
    }

    pub async fn get_slot_status(&mut self, address: Address) {
        let result_value = self
            .interactor
            .query()
            .to(self.state.current_address())
            .typed(SubscriptionContractProxy)
            .get_slot_status(address)
            .returns(ReturnsResultUnmanaged)
            .run()
            .await;

        println!("Result: {result_value:?}");
    }
}
