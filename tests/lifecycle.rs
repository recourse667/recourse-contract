mod common;
use common::*;
use recourse_contract::{Error, Status};
use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, Address};

#[test]
fn open_moves_funds_into_custody_and_records_terms() {
    let f = setup();
    f.open(1);
    assert_eq!(f.token.balance(&f.payer), 10_000 - AMOUNT);
    assert_eq!(f.token.balance(&f.contract), AMOUNT);
    let e = f.client.get(&id(&f.env, 1));
    assert_eq!(e.payer, f.payer);
    assert_eq!(e.seller, f.seller);
    assert_eq!(e.asset, f.asset);
    assert_eq!(e.amount, AMOUNT);
    assert_eq!(e.deadline, DEADLINE);
    assert_eq!(e.status, Status::Funded);
}

#[test]
fn release_pays_seller_and_is_terminal() {
    let f = setup();
    f.open(1);
    f.client.release(&id(&f.env, 1));
    assert_eq!(f.token.balance(&f.seller), AMOUNT);
    assert_eq!(f.token.balance(&f.contract), 0);
    assert_eq!(f.client.get(&id(&f.env, 1)).status, Status::Released);
    assert_eq!(
        f.client.try_release(&id(&f.env, 1)),
        Err(Ok(Error::NotFunded))
    );
    assert_eq!(
        f.client.try_refund(&id(&f.env, 1)),
        Err(Ok(Error::NotFunded))
    );
    assert_eq!(f.token.balance(&f.seller), AMOUNT);
}

#[test]
fn refund_pays_payer_even_when_relayed_by_anyone_and_is_terminal() {
    let f = setup();
    f.open(1);
    f.set_time(DEADLINE);
    f.client.refund(&id(&f.env, 1));
    assert_eq!(f.token.balance(&f.payer), 10_000);
    assert_eq!(f.token.balance(&f.seller), 0);
    assert_eq!(f.client.get(&id(&f.env, 1)).status, Status::Refunded);
    assert_eq!(
        f.client.try_refund(&id(&f.env, 1)),
        Err(Ok(Error::NotFunded))
    );
    assert_eq!(
        f.client.try_release(&id(&f.env, 1)),
        Err(Ok(Error::NotFunded))
    );
    assert_eq!(f.token.balance(&f.payer), 10_000);
}

#[test]
fn duplicate_request_ids_are_rejected_in_every_state() {
    let f = setup();
    f.open(1);
    let dup = || {
        f.client.try_open(
            &id(&f.env, 1),
            &f.payer,
            &f.seller,
            &f.asset,
            &AMOUNT,
            &DEADLINE,
        )
    };
    assert_eq!(dup(), Err(Ok(Error::DuplicateRequest)));
    f.client.release(&id(&f.env, 1));
    assert_eq!(dup(), Err(Ok(Error::DuplicateRequest)));
    assert_eq!(f.token.balance(&f.contract), 0);
}

#[test]
fn duplicate_rejected_after_refund_too() {
    let f = setup();
    f.open(2);
    f.set_time(DEADLINE + 5);
    f.client.refund(&id(&f.env, 2));
    f.set_time(START);
    let r = f.client.try_open(
        &id(&f.env, 2),
        &f.payer,
        &f.seller,
        &f.asset,
        &AMOUNT,
        &DEADLINE,
    );
    assert_eq!(r, Err(Ok(Error::DuplicateRequest)));
}

#[test]
fn wrong_asset_is_rejected() {
    let f = setup();
    // A second, real token the payer holds is still refused by this deployment.
    let other = f
        .env
        .register_stellar_asset_contract_v2(Address::generate(&f.env))
        .address();
    StellarAssetClient::new(&f.env, &other).mint(&f.payer, &10_000);
    let r = f.client.try_open(
        &id(&f.env, 1),
        &f.payer,
        &f.seller,
        &other,
        &AMOUNT,
        &DEADLINE,
    );
    assert_eq!(r, Err(Ok(Error::WrongAsset)));
    assert_eq!(f.token.balance(&f.contract), 0);
}

#[test]
fn invalid_terms_are_rejected() {
    let f = setup();
    let i = id(&f.env, 1);
    let open = |amount: i128, deadline: u64| {
        f.client
            .try_open(&i, &f.payer, &f.seller, &f.asset, &amount, &deadline)
    };
    assert_eq!(open(0, DEADLINE), Err(Ok(Error::InvalidAmount)));
    assert_eq!(open(-1, DEADLINE), Err(Ok(Error::InvalidAmount)));
    assert_eq!(open(AMOUNT, START), Err(Ok(Error::InvalidDeadline)));
    assert_eq!(open(AMOUNT, START - 1), Err(Ok(Error::InvalidDeadline)));
    let r = f
        .client
        .try_open(&i, &f.payer, &f.payer, &f.asset, &AMOUNT, &DEADLINE);
    assert_eq!(r, Err(Ok(Error::SamePayerAndSeller)));
    let r = f
        .client
        .try_open(&i, &f.payer, &f.contract, &f.asset, &AMOUNT, &DEADLINE);
    assert_eq!(r, Err(Ok(Error::SellerIsContract)));
    assert_eq!(f.token.balance(&f.contract), 0);
}

#[test]
fn insufficient_balance_leaves_state_and_balances_unchanged() {
    let f = setup();
    let poor = Address::generate(&f.env);
    let r = f.client.try_open(
        &id(&f.env, 9),
        &poor,
        &f.seller,
        &f.asset,
        &AMOUNT,
        &DEADLINE,
    );
    assert!(r.is_err());
    assert_eq!(f.token.balance(&f.contract), 0);
    assert_eq!(f.client.try_get(&id(&f.env, 9)), Err(Ok(Error::NotFound)));
    // The request ID is still usable by someone who can pay.
    f.open(9);
}

#[test]
fn unknown_request_errors() {
    let f = setup();
    let i = id(&f.env, 7);
    assert_eq!(f.client.try_get(&i), Err(Ok(Error::NotFound)));
    assert_eq!(f.client.try_release(&i), Err(Ok(Error::NotFound)));
    assert_eq!(f.client.try_refund(&i), Err(Ok(Error::NotFound)));
    assert_eq!(f.client.try_bump(&i), Err(Ok(Error::NotFound)));
}

#[test]
fn live_liabilities_equal_contract_balance() {
    let f = setup();
    let mut live: i128 = 0;
    for n in 1..=6u8 {
        f.open(n);
        live += AMOUNT;
        assert_eq!(f.token.balance(&f.contract), live);
    }
    f.client.release(&id(&f.env, 1));
    f.client.release(&id(&f.env, 2));
    live -= 2 * AMOUNT;
    assert_eq!(f.token.balance(&f.contract), live);
    f.set_time(DEADLINE);
    for n in 3..=4u8 {
        f.client.refund(&id(&f.env, n));
        live -= AMOUNT;
        assert_eq!(f.token.balance(&f.contract), live);
    }
    let funded: i128 = (1..=6u8)
        .map(|n| f.client.get(&id(&f.env, n)))
        .filter(|e| e.status == Status::Funded)
        .map(|e| e.amount)
        .sum();
    assert_eq!(funded, live);
    assert_eq!(
        f.token.balance(&f.payer) + f.token.balance(&f.seller) + live,
        10_000
    );
}
