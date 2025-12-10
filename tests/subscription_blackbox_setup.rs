use multiversx_sc::imports::OptionalValue;
use multiversx_sc::proxy_imports::*;
use multiversx_sc::types::{BigUint, ReturnsHandledOrError, ReturnsResult};
use multiversx_sc_scenario::api::StaticApi;
use multiversx_sc_scenario::imports::*;
use multiversx_sc_scenario::scenario_model::TxResponseStatus;
use subscription::subscription_proxy::{Reservation, SubscriptionContractProxy};
use subscription::ContractBuilder;

pub const SUBSCRIPTION_CODE_PATH: MxscPath<'static> =
    MxscPath::new("output/subscription.mxsc.json");
pub const SUBSCRIPTION_ADDRESS: TestSCAddress = TestSCAddress::new("subscription-contract");
pub const OWNER_ADDRESS: TestAddress = TestAddress::new("owner");
pub const STUDENT_ADDRESS: TestAddress = TestAddress::new("student");

const INITIAL_BALANCE: u64 = 5_000_000_000_000_000_000;

pub struct SubscriptionContractTestState {
    pub world: ScenarioWorld,
}

impl SubscriptionContractTestState {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut world = ScenarioWorld::new();

        world.register_contract(SUBSCRIPTION_CODE_PATH, ContractBuilder);

        world
            .account(OWNER_ADDRESS)
            .nonce(1)
            .balance(BigUint::from(INITIAL_BALANCE));

        world
            .account(STUDENT_ADDRESS)
            .nonce(1)
            .balance(BigUint::from(INITIAL_BALANCE));

        Self { world }
    }

    pub fn deploy(&mut self) {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .typed(SubscriptionContractProxy)
            .init()
            .code(SUBSCRIPTION_CODE_PATH)
            .new_address(SUBSCRIPTION_ADDRESS)
            .run();
    }

    pub fn create_football_slot(
        &mut self,
        starts_at: u64,
        ends_at: u64,
        egld: u64,
    ) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .create_football_slot(starts_at, ends_at)
            .egld(egld)
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn participate_to_football_slot(
        &mut self,
        egld: u64,
        user: ManagedAddress<StaticApi>,
    ) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(STUDENT_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .participate_to_football_slot(user)
            .egld(egld)
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn cancel_football_slot(&mut self) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .cancel_football_slot()
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn set_football_field_manager(
        &mut self,
        manager: ManagedAddress<StaticApi>,
    ) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .set_football_field_manager(manager)
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn pay_court(
        &mut self,
        address: ManagedAddress<StaticApi>,
    ) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .pay_court(address)
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn set_football_field_court_cost(
        &mut self,
        deposit_per_hour: u64,
    ) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .set_football_field_court_cost(deposit_per_hour)
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn confirm_slot(
        &mut self,
        address: ManagedAddress<StaticApi>,
    ) -> Result<(), TxResponseStatus> {
        self.world
            .tx()
            .from(OWNER_ADDRESS)
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .confirm_slot(address)
            .returns(ReturnsHandledOrError::new())
            .run()
    }

    pub fn get_slot_status(
        &mut self,
        user: ManagedAddress<StaticApi>,
    ) -> OptionalValue<Reservation<StaticApi>> {
        self.world
            .query()
            .to(SUBSCRIPTION_ADDRESS)
            .typed(SubscriptionContractProxy)
            .get_slot_status(user)
            .returns(ReturnsResult)
            .run()
    }
}
