mod common;
use common::*;
use recourse_contract::Error;

#[test]
fn release_allowed_at_deadline_minus_one() {
    let f = setup();
    f.open(1);
    f.set_time(DEADLINE - 1);
    f.client.release(&id(&f.env, 1));
    assert_eq!(f.token.balance(&f.seller), AMOUNT);
}

#[test]
fn release_rejected_at_and_after_deadline() {
    let f = setup();
    f.open(1);
    f.set_time(DEADLINE);
    assert_eq!(
        f.client.try_release(&id(&f.env, 1)),
        Err(Ok(Error::DeadlinePassed))
    );
    f.set_time(DEADLINE + 100);
    assert_eq!(
        f.client.try_release(&id(&f.env, 1)),
        Err(Ok(Error::DeadlinePassed))
    );
    assert_eq!(f.token.balance(&f.contract), AMOUNT);
}

#[test]
fn refund_rejected_at_deadline_minus_one_allowed_at_deadline() {
    let f = setup();
    f.open(1);
    f.set_time(DEADLINE - 1);
    assert_eq!(
        f.client.try_refund(&id(&f.env, 1)),
        Err(Ok(Error::DeadlineNotReached))
    );
    assert_eq!(f.token.balance(&f.contract), AMOUNT);
    f.set_time(DEADLINE);
    f.client.refund(&id(&f.env, 1));
    assert_eq!(f.token.balance(&f.payer), 10_000);
}

#[test]
fn refund_allowed_long_after_deadline() {
    let f = setup();
    f.open(1);
    f.set_time(DEADLINE + 1_000_000);
    f.client.refund(&id(&f.env, 1));
    assert_eq!(f.token.balance(&f.payer), 10_000);
}

#[test]
fn only_one_payout_for_competing_decisions() {
    let f = setup();
    f.open(1);
    f.client.release(&id(&f.env, 1));
    f.set_time(DEADLINE);
    assert!(f.client.try_refund(&id(&f.env, 1)).is_err());
    assert_eq!(f.token.balance(&f.seller), AMOUNT);
    assert_eq!(f.token.balance(&f.payer), 10_000 - AMOUNT);
}
