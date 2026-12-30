//! Token transfers that fail (here: a Stellar Asset Contract whose issuer revoked
//! authorization) must leave escrow state and balances unchanged.
use recourse_contract::{Error, Recourse, RecourseClient, Status};
use soroban_sdk::{
    testutils::{Address as _, IssuerFlags, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, BytesN, Env,
};

struct World<'a> {
    env: Env,
    client: RecourseClient<'a>,
    contract: Address,
    token: TokenClient<'a>,
    admin: StellarAssetClient<'a>,
    asset: Address,
    payer: Address,
    seller: Address,
}

fn setup<'a>() -> World<'a> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    sac.issuer().set_flag(IssuerFlags::RevocableFlag);
    let asset = sac.address();
    let contract = env.register(Recourse, (asset.clone(),));
    let payer = Address::generate(&env);
    let seller = Address::generate(&env);
    let admin = StellarAssetClient::new(&env, &asset);
    admin.mint(&payer, &10_000);
    World {
        client: RecourseClient::new(&env, &contract),
        token: TokenClient::new(&env, &asset),
        admin,
        env,
        contract,
        asset,
        payer,
        seller,
    }
}

fn rid(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[1; 32])
}

fn open(w: &World) {
    w.client
        .open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
}

#[test]
fn open_from_a_frozen_payer_records_nothing() {
    let w = setup();
    w.admin.set_authorized(&w.payer, &false);
    let result = w
        .client
        .try_open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
    assert!(result.is_err());
    assert_eq!(w.client.try_get(&rid(&w.env)), Err(Ok(Error::NotFound)));
    assert_eq!(w.token.balance(&w.payer), 10_000);
}

#[test]
fn failed_release_stays_funded_and_can_still_be_refunded() {
    let w = setup();
    open(&w);
    w.admin.set_authorized(&w.seller, &false);
    assert!(w.client.try_release(&rid(&w.env)).is_err());
    assert_eq!(w.client.get(&rid(&w.env)).status, Status::Funded);
    assert_eq!(w.token.balance(&w.contract), 500);

    w.env.ledger().set_timestamp(2_000);
    w.client.refund(&rid(&w.env));
    assert_eq!(w.token.balance(&w.payer), 10_000);
}

#[test]
fn failed_refund_stays_funded_until_the_payer_is_authorized_again() {
    let w = setup();
    open(&w);
    w.env.ledger().set_timestamp(2_000);
    w.admin.set_authorized(&w.payer, &false);
    assert!(w.client.try_refund(&rid(&w.env)).is_err());
    assert_eq!(w.client.get(&rid(&w.env)).status, Status::Funded);
    assert_eq!(w.token.balance(&w.contract), 500);

    w.admin.set_authorized(&w.payer, &true);
    w.client.refund(&rid(&w.env));
    assert_eq!(w.token.balance(&w.payer), 10_000);
    assert_eq!(w.token.balance(&w.contract), 0);
}
