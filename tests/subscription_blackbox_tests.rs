use multiversx_sc::{
    imports::OptionalValue,
    types::{BigUint, Egld, EgldPayment},
};

use crate::subscription_blackbox_setup::{SubscriptionContractTestState, OWNER_ADDRESS, STUDENT_ADDRESS};

pub mod subscription_blackbox_setup;

#[test]
fn create_football_slot() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();

    let response = state.create_football_slot(10, 20, 40);
    assert!(response.is_ok(), "expected to be able to create a slot");

    let response = state.create_football_slot(0, 10, 40);
    assert!(response.is_err(), "zero is not a valid starting time");

    let response = state.create_football_slot(20, 10, 40);

    assert!(response.is_err(), "Time doesn't flow backwards");

    let response = state.create_football_slot(10, 20, 40);

    assert!(response.is_err(), "payment must be fee * hours (payment = $/h * h)");
}


#[test]
fn participate() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();

    let response = state.create_football_slot(10, 20, 40);
    assert!(response.is_ok(), "expected to be able to create a slot");

    let response = state.participate_to_football_slot(20, OWNER_ADDRESS.to_managed_address());
    assert!(response.is_err(), "payment must be: fee * hours");

    for _ in 0 .. 7 {
        let response = state.participate_to_football_slot(20, OWNER_ADDRESS.to_managed_address());
        assert!(response.is_ok(), "there are 7 slots available for non initiating participants");
    }

    let response = state.participate_to_football_slot(20, OWNER_ADDRESS.to_managed_address());
    assert!(response.is_err(), "maximum 8 participants");
}

#[test]
fn cancel_football_slot() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();

    let response = state.cancel_football_slot();
    assert!(response.is_err(), "cannot cancel a reservation if it doesn't exist");

    let response = state.create_football_slot(10, 11, 4);
    assert!(response.is_ok(), "should have created a reservation");

    let response = state.cancel_football_slot();
    assert!(response.is_ok(), "reservation should have been canceled");

    let response = state.cancel_football_slot();
    assert!(response.is_err(), "cannot cancel a canceled reservation (no UAF :) )");

    let response = state.create_football_slot(10, 11, 4);
    assert!(response.is_ok(), "should have created a reservation");
    let response = state.confirm_slot(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "should have confirmed the reservation");
    let response = state.cancel_football_slot();
    assert!(response.is_err(), "reservation was confirmed, cannot be canceled now");
}

#[test]
fn set_football_field_manager() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();

    let response = state.set_football_field_manager(STUDENT_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "changing the manager should never fail");
}

#[test]
fn pay_court() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();

    let response = state.set_football_field_manager(STUDENT_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "changing the manager should never fail");

    let response = state.pay_court(STUDENT_ADDRESS.to_managed_address());
    assert!(response.is_err(), "tried to get payment from invalid reservation");

    let response = state.create_football_slot(10, 11, 4);
    assert!(response.is_ok(), "should have created a reservation");

    let response = state.pay_court(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_err(), "cannot collect fees from unconfirmed reservations");

    let response = state.confirm_slot(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "slot should be confirmed");

    let response = state.pay_court(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "fees from slot should be claimed");
}

#[test]
fn set_football_field_cost() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();


    let response = state.set_football_field_court_cost(0);
    assert!(response.is_err(), "smart contract doesn't allow free days");

    let response = state.set_football_field_court_cost(5);
    assert!(response.is_ok(), "changing the cost should not fail if the amount >0");
}

#[test]
fn confirm_slot() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();

    let response = state.confirm_slot(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_err(), "cannot confirm a reservation which deosn't exist");

    let response = state.create_football_slot(10, 11, 4);
    assert!(response.is_ok(), "should have created a reservation");

    let response = state.confirm_slot(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "slot should be confirmed");


}
#[test]
fn confirm_slot_requires_manager() {
    let mut state = SubscriptionContractTestState::new();

    state.deploy();
    let response = state.create_football_slot(10, 11, 4);
    assert!(response.is_ok(), "should have created a reservation");
    let response = state.set_football_field_manager(STUDENT_ADDRESS.to_managed_address());
    assert!(response.is_ok(), "changing the manager should never fail");
    let response = state.confirm_slot(OWNER_ADDRESS.to_managed_address());
    assert!(response.is_err(), "slot can be confirmed only by the manager");

}
