//! Authorization tests run without `mock_all_auths` and inspect recorded auths.
use recourse_contract::{Recourse, RecourseClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger, MockAuth, MockAuthInvoke},
    token::{StellarAssetClient, TokenClient},
    Address, BytesN, Env, IntoVal,
};

struct W<'a> {
    env: Env,
    c: RecourseClient<'a>,
    contract: Address,
    asset: Address,
    payer: Address,
    seller: Address,
}

fn setup<'a>() -> W<'a> {
    let env = Env::default();
    env.ledger().set_timestamp(1_000);
    let issuer = Address::generate(&env);
    let asset = env.register_stellar_asset_contract_v2(issuer).address();
    let contract = env.register(Recourse, (asset.clone(),));
    let c = RecourseClient::new(&env, &contract);
    let payer = Address::generate(&env);
    let seller = Address::generate(&env);
    env.mock_all_auths();
    StellarAssetClient::new(&env, &asset).mint(&payer, &10_000);
    env.set_auths(&[]);
    W {
        env,
        c,
        contract,
        asset,
        payer,
        seller,
    }
}

fn rid(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[1; 32])
}

#[test]
fn open_without_payer_auth_fails() {
    let w = setup();
    let r =
        w.c.try_open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
    assert!(r.is_err());
    assert_eq!(TokenClient::new(&w.env, &w.asset).balance(&w.contract), 0);
}

#[test]
fn open_with_auth_for_different_terms_fails() {
    let w = setup();
    // Payer signed for amount 1, the submitter tries amount 500.
    w.env.mock_auths(&[MockAuth {
        address: &w.payer,
        invoke: &MockAuthInvoke {
            contract: &w.contract,
            fn_name: "open",
            args: (
                rid(&w.env),
                &w.payer,
                &w.seller,
                &w.asset,
                1_i128,
                2_000_u64,
            )
                .into_val(&w.env),
            sub_invokes: &[],
        },
    }]);
    let r =
        w.c.try_open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
    assert!(r.is_err());
}

#[test]
fn release_requires_payer_auth_and_seller_cannot_self_release() {
    let w = setup();
    w.env.mock_all_auths();
    w.c.open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
    w.env.set_auths(&[]);
    assert!(w.c.try_release(&rid(&w.env)).is_err());
    // Only the seller authorizes: still rejected.
    w.env.mock_auths(&[MockAuth {
        address: &w.seller,
        invoke: &MockAuthInvoke {
            contract: &w.contract,
            fn_name: "release",
            args: (rid(&w.env),).into_val(&w.env),
            sub_invokes: &[],
        },
    }]);
    assert!(w.c.try_release(&rid(&w.env)).is_err());
    assert_eq!(TokenClient::new(&w.env, &w.asset).balance(&w.seller), 0);
}

/// The payer signs one tree: `open` with the exact terms, and the token transfer under it.
#[test]
fn open_succeeds_with_exactly_the_payer_signed_terms() {
    let w = setup();
    w.env.mock_auths(&[MockAuth {
        address: &w.payer,
        invoke: &MockAuthInvoke {
            contract: &w.contract,
            fn_name: "open",
            args: (
                rid(&w.env),
                &w.payer,
                &w.seller,
                &w.asset,
                500_i128,
                2_000_u64,
            )
                .into_val(&w.env),
            sub_invokes: &[MockAuthInvoke {
                contract: &w.asset,
                fn_name: "transfer",
                args: (&w.payer, &w.contract, 500_i128).into_val(&w.env),
                sub_invokes: &[],
            }],
        },
    }]);
    w.c.open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
    assert_eq!(TokenClient::new(&w.env, &w.asset).balance(&w.contract), 500);
}

#[test]
fn refund_needs_no_auth_and_pays_the_payer() {
    let w = setup();
    w.env.mock_all_auths();
    w.c.open(&rid(&w.env), &w.payer, &w.seller, &w.asset, &500, &2_000);
    w.env.set_auths(&[]);
    w.env.ledger().set_timestamp(2_000);
    w.c.refund(&rid(&w.env));
    assert_eq!(TokenClient::new(&w.env, &w.asset).balance(&w.payer), 10_000);
}
