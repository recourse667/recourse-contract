# Contract reference

Everything on this page is derived from `src/lib.rs`, `src/storage.rs` and `src/events.rs`. The crate is `recourse-contract` version `0.1.0`, built against `soroban-sdk` 30.0.0. The contract type is `Recourse`; the generated client is `RecourseClient`.

## Types

### `Escrow`

A `#[contracttype]` struct. It is the return value of `get` and the value stored for each request.

| Field | Type | Notes |
|---|---|---|
| `request_id` | `BytesN<32>` | Same value as the storage key suffix |
| `payer` | `Address` | Funded the escrow; may release; receives a refund |
| `seller` | `Address` | Receives the payout on release |
| `asset` | `Address` | Always the deployment's configured asset |
| `amount` | `i128` | Base units, strictly positive |
| `deadline` | `u64` | Unix seconds |
| `status` | `Status` | See below |

`payer`, `seller`, `asset`, `amount`, `deadline` and `request_id` never change after `open`. Only `status` is rewritten.

### `Status`

A `#[contracttype]` enum with `#[repr(u32)]`. On the ledger and in the invoke output it is the integer, not a name.

| Name | Value | Meaning |
|---|---|---|
| `Funded` | 0 | Tokens are in custody, no decision yet |
| `Released` | 1 | Final. The seller was paid |
| `Refunded` | 2 | Final. The payer was refunded |

### `DataKey`

Keys of the contract's storage. See [storage and TTL](storage-and-ttl.md).

| Variant | Storage | Content |
|---|---|---|
| `Asset` | instance | the configured asset `Address` |
| `Escrow(BytesN<32>)` | persistent | the `Escrow` for that request ID |

### Constants

| Name | Value |
|---|---|
| `EVENT_VERSION` (in `events`) | `1` |
| `TTL_THRESHOLD` | `120960` ledgers (7 days at 5 s per ledger) |
| `TTL_EXTEND_TO` | `518400` ledgers (30 days at 5 s per ledger) |

`Error`, `Escrow`, `Status`, `DataKey`, `TTL_THRESHOLD`, `TTL_EXTEND_TO`, the `events` module and the `Recourse` contract are public in the crate (`pub use`), so Rust tests and other contracts can import them.

## Functions

### `__constructor(env, asset: Address)`

Runs once at deployment (Soroban constructors). Stores `asset` in instance storage. There is no authorization check, no admin argument and no way to change the asset afterwards. Deploy a new instance for a different asset.

CLI form: `stellar contract deploy --wasm ... -- --asset <ASSET_CONTRACT_ID>`.

### `asset(env) -> Address`

Returns the configured asset. Fails with `NotInitialized` (11) if no asset is stored. Because the constructor always runs at deployment, that error is a defensive guard rather than an expected condition.

Auth: none. Writes: none.

### `open(env, request_id: BytesN<32>, payer: Address, seller: Address, asset: Address, amount: i128, deadline: u64) -> Result<(), Error>`

Creates and funds an escrow.

Auth: `payer.require_auth()`. The authorization covers this exact invocation, so the payer's signature binds every argument. The token transfer from the payer to the contract is a nested invocation under the same authorization tree.

Checks, in this order. The first failing check decides the error:

| Order | Check | Error |
|---|---|---|
| 1 | payer authorized this call | host authorization failure (not a contract error code) |
| 2 | `asset` equals the configured asset | `WrongAsset` (1) |
| 3 | `amount > 0` | `InvalidAmount` (2) |
| 4 | `deadline > ledger timestamp` | `InvalidDeadline` (3) |
| 5 | `payer != seller` | `SamePayerAndSeller` (9) |
| 6 | `seller != this contract` | `SellerIsContract` (10) |
| 7 | no record exists for `request_id` | `DuplicateRequest` (4) |
| 8 | token `transfer(payer, contract, amount)` succeeds | the token's own failure; the whole call reverts |

Effects, only if every check passes: the record is written with status `Funded`, its TTL is extended, the instance TTL is extended, and an `opened` event is published. The transfer happens before the record is written, and both are part of one transaction: a failed transfer reverts everything, so there is never a record without custody or custody without a record.

### `get(env, request_id: BytesN<32>) -> Result<Escrow, Error>`

Returns the escrow in any status. `NotFound` (5) if no record exists. Auth: none. Writes: none. Does not extend TTL.

### `release(env, request_id: BytesN<32>) -> Result<(), Error>`

The payer accepts the work. Pays the entire amount to the stored seller.

Order of evaluation:

| Order | Check | Error |
|---|---|---|
| 1 | record exists | `NotFound` (5) |
| 2 | status is `Funded` | `NotFunded` (6) |
| 3 | the stored payer authorized this call | host authorization failure |
| 4 | ledger timestamp `< deadline` | `DeadlinePassed` (7) |

Because the existence and status checks come before the authorization check, a call for an unknown or already finished request fails with `NotFound` or `NotFunded` even if it carries no authorization. Effects: status becomes `Released` (written before the transfer), then `transfer(contract, seller, amount)`, TTL extensions and a `released` event. If the transfer fails, the whole call reverts and the escrow stays `Funded` (`failed_release_stays_funded_and_can_still_be_refunded`).

### `refund(env, request_id: BytesN<32>) -> Result<(), Error>`

Returns the entire amount to the stored payer. Anyone can submit it; no authorization is required and the recipient cannot be chosen by the caller.

| Order | Check | Error |
|---|---|---|
| 1 | record exists | `NotFound` (5) |
| 2 | status is `Funded` | `NotFunded` (6) |
| 3 | ledger timestamp `>= deadline` | `DeadlineNotReached` (8) |

Effects: status becomes `Refunded`, then `transfer(contract, payer, amount)`, TTL extensions and a `refunded` event. If the transfer fails (for example the payer's trustline was deauthorized), the call reverts and the escrow stays `Funded`; it can be refunded later once the payer can receive the token (`failed_refund_stays_funded_until_the_payer_is_authorized_again`).

### `bump(env, request_id: BytesN<32>) -> Result<(), Error>`

Extends the TTL of the escrow entry and of the contract instance, using the threshold and target in the constants above. `NotFound` (5) if no live record exists. Auth: none. No event is published.

## Function summary

| Function | Auth | Time rule | Status rule | Writes | Event |
|---|---|---|---|---|---|
| `__constructor` | none | deploy only | n/a | instance `Asset` | none |
| `asset` | none | any | n/a | none | none |
| `open` | payer | `deadline > now` | ID unused | escrow, TTLs | `opened` |
| `get` | none | any | any | none | none |
| `release` | stored payer | `now < deadline` | `Funded` | escrow, TTLs | `released` |
| `refund` | none | `now >= deadline` | `Funded` | escrow, TTLs | `refunded` |
| `bump` | none | any | any | TTLs | none |

## ABI as the CLI sees it

Argument names are the Rust parameter names, so the CLI flags are `--request_id`, `--payer`, `--seller`, `--asset`, `--amount` and `--deadline`. `BytesN<32>` is passed as 64 hex characters. `i128` and `u64` are passed as decimal numbers. See the [integration guide](../guides/integration.md) for complete commands.

Error values appear in CLI and RPC output as `Error(Contract, #N)` where `N` is the code in the [error table](errors.md).

## Invariants the tests enforce

| Invariant | Test |
|---|---|
| `open` moves exactly `amount` into custody and records the terms | `open_moves_funds_into_custody_and_records_terms` |
| Terminal states are final | `release_pays_seller_and_is_terminal`, `refund_pays_payer_even_when_relayed_by_anyone_and_is_terminal` |
| One payout per escrow | `only_one_payout_for_competing_decisions` |
| Request IDs are unique in every state | `duplicate_request_ids_are_rejected_in_every_state`, `duplicate_rejected_after_refund_too` |
| Contract balance equals live liabilities | `live_liabilities_equal_contract_balance` |
| Failed transfers change nothing | `open_from_a_frozen_payer_records_nothing`, `failed_release_stays_funded_and_can_still_be_refunded`, `failed_refund_stays_funded_until_the_payer_is_authorized_again`, `insufficient_balance_leaves_state_and_balances_unchanged` |
| Authorization binds all `open` terms | `open_with_auth_for_different_terms_fails`, `open_succeeds_with_exactly_the_payer_signed_terms` |
