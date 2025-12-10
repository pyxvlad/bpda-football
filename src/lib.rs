#![no_std]

multiversx_sc::imports!();
multiversx_sc::derive_imports!();
pub mod subscription_proxy;

pub const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

#[type_abi]
#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, Clone, Debug)]
pub struct FootballField<M: ManagedTypeApi> {
    pub manager: ManagedAddress<M>,
    pub deposit_fee_hour: u64,
}

#[type_abi]
#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, Clone, Debug)]
pub struct Reservation<M: ManagedTypeApi> {
    pub starts_at: u64,
    pub ends_at: u64,
    pub paid_amount: BigUint<M>,
    pub participants: ArrayVec<ManagedAddress<M>, 8>,
    pub confirmed: bool,
}

#[multiversx_sc::contract]
pub trait SubscriptionContract {
    #[init]
    fn init(&self) {
        let caller = self.blockchain().get_caller();
        self.owner().set(&caller);
        self.football_field().set(FootballField { manager: caller, deposit_fee_hour: 4});
    }

    #[upgrade]
    fn upgrade(&self) {}

    #[payable("EGLD")]
    #[endpoint(createFootballSlot)]
    fn create_football_slot(
        &self,
        starts_at: u64,
        ends_at: u64,
    ) {
        let caller = self.blockchain().get_caller();

        require!(starts_at > 0, "game cannot start at 0 time");
        require!(ends_at > starts_at, "duration must be greater than zero (start < end))");

        let paid_amount = self.call_value().egld().clone_value();

        let hours = ends_at - starts_at;
        let price = self.football_field().get().deposit_fee_hour * hours;
        require!(
            paid_amount == price,
                 "payment should be = (fee/hour) * hours"
        );

        let address = caller.clone();
        let reservation = Reservation {
            starts_at,
            ends_at,
            paid_amount,
            participants: ArrayVec::from_iter([address.clone()].into_iter()),
            confirmed: false
        };

        self.reservations(caller.clone()).set(&reservation);

        self.reservation_created(caller);
    }

    #[payable("EGLD")]
    #[endpoint(participateToFootballSlot)]
    fn participate_to_football_slot(&self, user: ManagedAddress) {
        let caller = self.blockchain().get_caller();

        let reservation = self.reservations(user.clone()).get();

        let paid_amount = self.call_value().egld().clone_value();
        let hours = reservation.ends_at - reservation.starts_at;
        let price = self.football_field().get().deposit_fee_hour * hours;
        require!(
            paid_amount == price,
            "payment should be = (fee/hour) * hours"
        );
        require!(reservation.participants.len() < 8, "maximum number of participants reached");

        let mut reservation = reservation;

        reservation.participants.push(caller.clone());

        self.reservations(user.clone()).set(reservation);
        self.reservation_joined(user, caller);
    }

    #[endpoint(cancelFootballSlot)]
    fn cancel_football_slot(&self) {
        let caller = self.blockchain().get_caller();
        let reservation = self.reservations(caller.clone()).get();
        require!(!reservation.confirmed, "confirmed reservations cannot be canceled");
        let hours = reservation.ends_at - reservation.starts_at;
        let deposit_per_participant = BigUint::from(self.football_field().get().deposit_fee_hour * hours);
        let total_deposit = deposit_per_participant.clone() * BigUint::from(reservation.participants.len());
        require!(reservation.paid_amount == total_deposit, "price has changed. Path not covered.");

        for participant in reservation.participants {
            self.tx().to(participant).egld(deposit_per_participant.clone()).gas(9999999).transfer_execute();
        }
        self.reservation_canceled(caller)
    }

    #[only_owner]
    #[endpoint(setFootballFieldManager)]
    fn set_football_field_manager(
        &self,
        address: ManagedAddress
    ) {
        let mut ff = self.football_field().get();
        ff.manager = address.clone();
        self.football_field().set(ff);
        self.manager_changed(address);
    }

    #[endpoint(payCourt)]
    fn pay_court(
        &self,
        address: ManagedAddress
    ) {
        require!(!self.reservations(address.clone()).is_empty(), "must use a valid reservation");
        let reservation = self.reservations(address.clone()).get();
        require!(reservation.confirmed, "reservation must be confirmed in order to collect the funds");
        let manager = self.football_field().get().manager;
        self.tx().to(manager.clone()).payment(Egld(reservation.paid_amount.clone())).gas(9999).transfer_execute();
        self.court_paid(manager, reservation.paid_amount);

        self.reservations(address).clear();
    }

    #[only_owner]
    #[endpoint(setFootballFieldCourtCost)]
    fn set_football_field_court_cost(&self, deposit_per_hour: u64) {
        require!(deposit_per_hour > 0, "deposit must be greater than 0");
        let mut ff = self.football_field().get();
        ff.deposit_fee_hour = deposit_per_hour;
        self.football_field().set(ff);
    }

    #[endpoint(confirmSlot)]
    fn confirm_slot(
        &self,
        address: ManagedAddress
    ) {
        let caller = self.blockchain().get_caller();
        require!(caller == self.football_field().get().manager, "only the manager can confirm");
        require!(!self.reservations(address.clone()).is_empty(), "must use a valid reservation");
        let reservation = self.reservations(address.clone()).get();
        require!(!reservation.confirmed, "reservation must not be confirmed in order to confirm it");
        let mut reservation = reservation;
        reservation.confirmed = true;
        self.reservations(address.clone()).set(reservation);
        self.slot_confirmed(address);
    }

    #[view(getSlotStatus)]
    fn get_slot_status(
        &self,
        address: ManagedAddress
    ) ->OptionalValue<Reservation<Self::Api>> {
        if self.reservations(address.clone()).is_empty() {
            return None.into()
        } else {
            return Some( self.reservations(address).get()).into();
        }
    }

    #[event("reservationCreated")]
    fn reservation_created(
        &self,
        #[indexed] reserver: ManagedAddress,
    );

    #[event("reservationJoined")]
    fn reservation_joined(
        &self,
        #[indexed] reserver: ManagedAddress,
        joiner: ManagedAddress,
    );

    #[event("reservationCanceled")]
    fn reservation_canceled(
        &self,
        #[indexed] reserver: ManagedAddress,
    );

    #[event("managerChanged")]
    fn manager_changed(
        &self,
        manager: ManagedAddress,
    );

    #[event("courtPaid")]
    fn court_paid(
        &self,
        #[indexed] manager: ManagedAddress,
        paid_amount: BigUint,
    );

    #[event("slotConfirmed")]
    fn slot_confirmed(
        &self, address: ManagedAddress
    );

    #[storage_mapper("owner")]
    fn owner(&self) -> SingleValueMapper<ManagedAddress<Self::Api>>;

    #[storage_mapper("footballField")]
    fn football_field(&self) -> SingleValueMapper<FootballField<Self::Api>>;

    #[storage_mapper("reservations")]
    fn reservations(&self, user: ManagedAddress) -> SingleValueMapper<Reservation<Self::Api>>;
}
