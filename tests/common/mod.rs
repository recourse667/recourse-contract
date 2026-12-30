#![allow(dead_code)]
use recourse_contract::{Recourse, RecourseClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, BytesN, Env,
};

pub struct Fixture<'a> {
    pub env: Env,
    pub client: RecourseClient<'a>,
    pub contract: Address,
    pub token: TokenClient<'a>,
    pub asset: Address,
    pub payer: Address,
    pub seller: Address,
}

pub const START: u64 = 1_000;
pub const DEADLINE: u64 = 2_000;
pub const AMOUNT: i128 = 500;

pub fn setup<'a>() -> Fixture<'a> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(START);
    let issuer = Address::generate(&env);
    let asset = env.register_stellar_asset_contract_v2(issuer).address();
    let contract = env.register(Recourse, (asset.clone(),));
    let client = RecourseClient::new(&env, &contract);
    let payer = Address::generate(&env);
    let seller = Address::generate(&env);
    StellarAssetClient::new(&env, &asset).mint(&payer, &10_000);
    let token = TokenClient::new(&env, &asset);
    Fixture {
        env,
        client,
        contract,
        token,
        asset,
        payer,
        seller,
    }
}

pub fn id(env: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(env, &[n; 32])
}

impl Fixture<'_> {
    pub fn open(&self, n: u8) {
        self.client.open(
            &id(&self.env, n),
            &self.payer,
            &self.seller,
            &self.asset,
            &AMOUNT,
            &DEADLINE,
        );
    }
    pub fn set_time(&self, t: u64) {
        self.env.ledger().set_timestamp(t);
    }
}
