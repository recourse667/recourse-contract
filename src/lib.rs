//! Recourse: escrow for Stellar x402 style paid jobs with deadline-based refunds.
//!
//! A payer funds an escrow for one request. Before the deadline the payer may accept the
//! work (`release`, paying the seller). At or after the deadline anyone may relay `refund`,
//! which always pays the stored payer. See the README for the lifecycle and recovery notes.
#![no_std]

pub mod events;
mod storage;

use events::{Opened, Refunded, Released, EVENT_VERSION};
use soroban_sdk::{contract, contracterror, contractimpl, token, Address, BytesN, Env};
pub use storage::{DataKey, Escrow, Status, TTL_EXTEND_TO, TTL_THRESHOLD};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The asset is not the one configured for this deployment.
    WrongAsset = 1,
    /// The amount must be strictly positive.
    InvalidAmount = 2,
    /// The deadline must be strictly after the current ledger time.
    InvalidDeadline = 3,
    /// An escrow already exists for this request ID (in any state).
    DuplicateRequest = 4,
    /// No escrow exists for this request ID.
    NotFound = 5,
    /// The escrow is already `Released` or `Refunded`.
    NotFunded = 6,
    /// `release` was called at or after the deadline.
    DeadlinePassed = 7,
    /// `refund` was called before the deadline.
    DeadlineNotReached = 8,
    /// Payer and seller must differ.
    SamePayerAndSeller = 9,
    /// The seller cannot be this contract: a release would leave the funds stuck in custody.
    SellerIsContract = 10,
    /// The deployment has no asset configured (the constructor did not run).
    NotInitialized = 11,
}

#[contract]
pub struct Recourse;

#[contractimpl]
impl Recourse {
    /// Configure the single SEP-41 asset this deployment escrows.
    pub fn __constructor(env: Env, asset: Address) {
        storage::write_asset(&env, &asset);
    }

    /// The configured asset.
    pub fn asset(env: Env) -> Address {
        storage::read_asset(&env)
    }

    /// Fund a new escrow. The payer authorizes this exact call, which binds the request ID,
    /// seller, asset, amount and deadline. The transfer and the record are atomic: a failed
    /// transfer reverts the whole invocation.
    pub fn open(
        env: Env,
        request_id: BytesN<32>,
        payer: Address,
        seller: Address,
        asset: Address,
        amount: i128,
        deadline: u64,
    ) -> Result<(), Error> {
        payer.require_auth();
        if asset != storage::read_asset(&env) {
            return Err(Error::WrongAsset);
        }
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::InvalidDeadline);
        }
        if payer == seller {
            return Err(Error::SamePayerAndSeller);
        }
        if seller == env.current_contract_address() {
            return Err(Error::SellerIsContract);
        }
        if storage::has_escrow(&env, &request_id) {
            return Err(Error::DuplicateRequest);
        }

        token::Client::new(&env, &asset).transfer(&payer, env.current_contract_address(), &amount);
        storage::write_escrow(
            &env,
            &Escrow {
                request_id: request_id.clone(),
                payer: payer.clone(),
                seller: seller.clone(),
                asset: asset.clone(),
                amount,
                deadline,
                status: Status::Funded,
            },
        );
        storage::extend_instance(&env);
        Opened {
            request_id,
            version: EVENT_VERSION,
            payer,
            seller,
            asset,
            amount,
            deadline,
        }
        .publish(&env);
        Ok(())
    }

    /// Read one escrow, in any status.
    pub fn get(env: Env, request_id: BytesN<32>) -> Result<Escrow, Error> {
        storage::read_escrow(&env, &request_id).ok_or(Error::NotFound)
    }

    /// Payer accepts the work strictly before the deadline; the seller receives everything.
    pub fn release(env: Env, request_id: BytesN<32>) -> Result<(), Error> {
        let mut escrow = Self::funded(&env, &request_id)?;
        escrow.payer.require_auth();
        if env.ledger().timestamp() >= escrow.deadline {
            return Err(Error::DeadlinePassed);
        }
        escrow.status = Status::Released;
        storage::write_escrow(&env, &escrow);
        token::Client::new(&env, &escrow.asset).transfer(
            &env.current_contract_address(),
            &escrow.seller,
            &escrow.amount,
        );
        storage::extend_instance(&env);
        Released {
            request_id,
            version: EVENT_VERSION,
            seller: escrow.seller,
            amount: escrow.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// At or after the deadline anyone may relay the refund. Funds always go to the payer.
    pub fn refund(env: Env, request_id: BytesN<32>) -> Result<(), Error> {
        let mut escrow = Self::funded(&env, &request_id)?;
        if env.ledger().timestamp() < escrow.deadline {
            return Err(Error::DeadlineNotReached);
        }
        escrow.status = Status::Refunded;
        storage::write_escrow(&env, &escrow);
        token::Client::new(&env, &escrow.asset).transfer(
            &env.current_contract_address(),
            &escrow.payer,
            &escrow.amount,
        );
        storage::extend_instance(&env);
        Refunded {
            request_id,
            version: EVENT_VERSION,
            payer: escrow.payer,
            amount: escrow.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Extend the TTL of an escrow and of the contract instance. Callable by anyone, so a
    /// keeper can keep long-deadline escrows alive.
    pub fn bump(env: Env, request_id: BytesN<32>) -> Result<(), Error> {
        if !storage::has_escrow(&env, &request_id) {
            return Err(Error::NotFound);
        }
        storage::extend_escrow(&env, &request_id);
        storage::extend_instance(&env);
        Ok(())
    }

    fn funded(env: &Env, request_id: &BytesN<32>) -> Result<Escrow, Error> {
        let escrow = storage::read_escrow(env, request_id).ok_or(Error::NotFound)?;
        if escrow.status != Status::Funded {
            return Err(Error::NotFunded);
        }
        Ok(escrow)
    }
}
