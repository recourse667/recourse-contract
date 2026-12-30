mod common;
use common::*;
use recourse_contract::{
    events::{Opened, Refunded, Released, EVENT_VERSION},
    DataKey, Error, Status, TTL_EXTEND_TO,
};
use soroban_sdk::{
    testutils::{storage::Persistent as _, Events as _, Ledger},
    Event as _,
};

#[test]
fn lifecycle_events_are_versioned_receipts() {
    let f = setup();
    let events = || f.env.events().all().filter_by_contract(&f.contract);

    f.open(1);
    let opened = Opened {
        request_id: id(&f.env, 1),
        version: EVENT_VERSION,
        payer: f.payer.clone(),
        seller: f.seller.clone(),
        asset: f.asset.clone(),
        amount: AMOUNT,
        deadline: DEADLINE,
    };
    assert_eq!(events(), [opened.to_xdr(&f.env, &f.contract)]);

    f.client.release(&id(&f.env, 1));
    let released = Released {
        request_id: id(&f.env, 1),
        version: EVENT_VERSION,
        seller: f.seller.clone(),
        amount: AMOUNT,
    };
    assert_eq!(events(), [released.to_xdr(&f.env, &f.contract)]);

    f.open(2);
    f.set_time(DEADLINE);
    f.client.refund(&id(&f.env, 2));
    let refunded = Refunded {
        request_id: id(&f.env, 2),
        version: EVENT_VERSION,
        payer: f.payer.clone(),
        amount: AMOUNT,
    };
    assert_eq!(events(), [refunded.to_xdr(&f.env, &f.contract)]);
}

fn ttl(f: &Fixture, n: u8) -> u32 {
    let key = DataKey::Escrow(id(&f.env, n));
    f.env
        .as_contract(&f.contract, || f.env.storage().persistent().get_ttl(&key))
}

fn advance(f: &Fixture, ledgers: u32) {
    f.env.ledger().with_mut(|l| l.sequence_number += ledgers);
}

#[test]
fn escrow_ttl_is_extended_and_bump_extends_it_again() {
    let f = setup();
    f.open(1);
    assert_eq!(ttl(&f, 1), TTL_EXTEND_TO);
    advance(&f, 25 * 17_280);
    assert_eq!(ttl(&f, 1), TTL_EXTEND_TO - 25 * 17_280);
    f.client.bump(&id(&f.env, 1));
    assert_eq!(ttl(&f, 1), TTL_EXTEND_TO);
    assert_eq!(f.client.get(&id(&f.env, 1)).status, Status::Funded);
}

/// Once the TTL lapses a persistent entry is archived, not deleted. The test host restores
/// it on access, as Protocol 23 automatic restoration does on the network: the funds can
/// still be refunded and the request ID stays taken.
#[test]
fn archived_escrow_is_restored_refunds_and_stays_unique() {
    let f = setup();
    f.open(1);
    advance(&f, TTL_EXTEND_TO + 1);
    f.set_time(DEADLINE);

    f.client.refund(&id(&f.env, 1));
    assert_eq!(f.token.balance(&f.payer), 10_000);
    assert_eq!(f.token.balance(&f.contract), 0);
    assert_eq!(f.client.get(&id(&f.env, 1)).status, Status::Refunded);

    f.set_time(START);
    let again = f.client.try_open(
        &id(&f.env, 1),
        &f.payer,
        &f.seller,
        &f.asset,
        &AMOUNT,
        &DEADLINE,
    );
    assert_eq!(again, Err(Ok(Error::DuplicateRequest)));
}
