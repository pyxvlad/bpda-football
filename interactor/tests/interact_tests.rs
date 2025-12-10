use multiversx_sc_snippets::{imports::*, test_wallets::bob};
use rust_interact::{config::Config, ContractInteract};

// Simple deploy test
#[tokio::test]
#[cfg_attr(not(feature = "chain-simulator-tests"), ignore)]
async fn deploy() {
    // let mut interactor = ContractInteract::new(Config::new_config()).await;
    let mut interactor = ContractInteract::new(Config::new_config()).await;

    interactor.deploy().await;
}

// Simple add subscription plan test
#[tokio::test]
#[cfg_attr(not(feature = "chain-simulator-tests"), ignore)]
async fn create_confirm_pay() {
    // let mut interactor = ContractInteract::new(Config::new_config()).await;
    let mut interactor = ContractInteract::new(Config::new_config()).await;

    interactor.set_wallet_address(bob()).await;
    interactor.deploy().await;

    interactor.create_football_slot(10, 20, (20-10) * 4).await;
    interactor.confirm_slot(bob().to_address()).await;
    interactor.pay_court(bob().to_address()).await;
}

// Simple subscribe test
#[tokio::test]
#[cfg_attr(not(feature = "chain-simulator-tests"), ignore)]
async fn overflow_participants() {
    // let mut interactor = ContractInteract::new(Config::new_config()).await;
    let mut interactor = ContractInteract::new(Config::new_config()).await;

    interactor.deploy().await;

    interactor.create_football_slot(10, 20, (20-10) * 4).await;
    for _ in 0..7 {
        interactor.participate_to_football_slot(40, bob().to_address()).await;
    }
    // interactor.participate_to_football_slot(40, bob().to_address()).await;

}
