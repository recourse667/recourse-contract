# Security review guide

This page is for people who review the contract: security reviewers, auditors, integrators who want to understand what they are trusting, and sellers or buyers who want to know what the contract promises. It lists what the contract guarantees, how to check each guarantee in the code and the tests, the threat model, and what is explicitly outside the guarantees.

Status: pre-1.0, unaudited. Do not use it with real funds. To report a vulnerability, use GitHub's "Report a vulnerability" feature on the repository's Security tab; do not open a public issue.

## Size of the surface

The contract is three source files:

| File | Role | Contents |
|---|---|---|
| `src/lib.rs` | Public interface | `Error`, the `Recourse` contract and seven functions |
| `src/storage.rs` | Records and TTL | `Status`, `Escrow`, `DataKey`, read/write/extend helpers |
| `src/events.rs` | Receipts | `Opened`, `Released`, `Refunded`, `EVENT_VERSION` |

The only dependency is `soroban-sdk` 30.0.0. There is no admin role, no `update_current_contract_wasm` call, no fee, no oracle and no cross-contract call other than SEP-41 `transfer` on the configured asset.

## Guarantees and where to verify them

| # | Guarantee | Code to read | Test |
|---|---|---|---|
| G1 | Only the payer can create an escrow that spends the payer's tokens, and only with the exact terms they authorized | `open`: `payer.require_auth()` first | `open_without_payer_auth_fails`, `open_with_auth_for_different_terms_fails` |
| G2 | Funds and record change together or not at all | `open`: transfer then `write_escrow` in one invocation | `open_from_a_frozen_payer_records_nothing`, `insufficient_balance_leaves_state_and_balances_unchanged` |
| G3 | Terms are immutable. Only `status` is ever rewritten | `release` and `refund` mutate only `escrow.status`; no other write path exists | `open_moves_funds_into_custody_and_records_terms` |
| G4 | Only the payer can release, and only strictly before the deadline | `release`: `escrow.payer.require_auth()`, `now >= deadline` rejected | `release_requires_payer_auth_and_seller_cannot_self_release`, `release_rejected_at_and_after_deadline` |
| G5 | Refund goes only to the stored payer, never to the caller, and only at or after the deadline | `refund`: recipient is `escrow.payer` | `refund_pays_payer_even_when_relayed_by_anyone_and_is_terminal`, `refund_needs_no_auth_and_pays_the_payer` |
| G6 | At most one payout per escrow | `funded()` requires `Funded`; status is written before the transfer | `only_one_payout_for_competing_decisions` |
| G7 | A request ID can be funded once, forever | Records are never removed; `open` checks `has_escrow` | `duplicate_request_ids_are_rejected_in_every_state`, `archived_escrow_is_restored_refunds_and_stays_unique` |
| G8 | The contract holds exactly the sum of its funded escrows (for a standard token) | Every credit has one record; every debit closes one | `live_liabilities_equal_contract_balance` |
| G9 | A failing payout leaves the escrow funded and recoverable | Transfer failure reverts the invocation, including the status write | `failed_release_stays_funded_and_can_still_be_refunded`, `failed_refund_stays_funded_until_the_payer_is_authorized_again` |
| G10 | The deadline boundary is exact: release at `deadline - 1`, refund at `deadline` | `now >= deadline` and `now < deadline` comparisons | `release_allowed_at_deadline_minus_one`, `refund_rejected_at_deadline_minus_one_allowed_at_deadline` |
| G11 | Only one asset can be escrowed per deployment | `open` compares `asset` with the stored one | `wrong_asset_is_rejected` |

Checks and ordering details are in the [contract reference](../reference/contract.md).

## Review checklist

Work through these against the source:

1. `open` calls `payer.require_auth()` before any state change, and every later argument is covered by that authorization (it is: the host binds the authorization to the full argument list).
2. `release` reads the payer from storage, not from an argument. No caller-supplied recipient exists anywhere in `release` or `refund`.
3. `release` and `refund` write `status` before the external `transfer` call, so any code that ran during the transfer would find the escrow already closed. (Soroban's host also does not allow a contract to be re-entered while it is on the call stack. The asset is chosen by the deployer, so a hostile token is out of scope in any case.)
4. `open` performs the transfer first and writes the record after it, inside one invocation. This is the one place where the effects come after the interaction; the whole invocation reverts if either step fails, so there is no state in which only one happened. Only deploy against tokens you trust.
5. All arithmetic is moves of `amount`; there are no sums or products. `overflow-checks = true` in the release profile anyway.
6. `bump` and `get` take no authorization and cannot change money state.
7. No function takes an address argument that decides where funds go, other than `seller` in `open`, which the payer authorizes.
8. Events contain no secrets and are published only after the state change succeeded.

## Threat model

| Actor | Can do | Cannot do |
|---|---|---|
| **Payer** | Open escrows with their own funds; release before the deadline; withhold release and take the refund after the deadline | Change terms after `open`; release at or after the deadline; recover funds early |
| **Seller** | Receive the payout if the payer releases; relay a refund (paying the fee) | Release on its own; stop a refund once the deadline has passed; change the amount, deadline or payer |
| **Anyone else** | Relay `refund` at or after the deadline (it pays the stored payer); call `bump`; read all records | Move funds anywhere other than the stored payer; open an escrow against someone else's funds; release |
| **Deployer** | Choose the asset once, at deployment | Change the asset, upgrade the code, withdraw funds, pause, or alter any escrow |
| **Token issuer** (for a Stellar Asset Contract) | Freeze, deauthorize or claw back balances if the asset has those flags | Be prevented by this contract. See below |

### Buyer-only release

Release depends only on the payer. The seller therefore carries the risk that a payer receives the work and never releases. The contract has no dispute path, no delivery attestation and no way for the seller to claim after the deadline. Sellers should price that in, for example by prepaying work only for low-value jobs, or by building reputation outside the contract. This is stated plainly because it is the central design limit of version 0.1.0.

### Refund relay

At or after the deadline, `refund` needs no authorization. This is deliberate: a payer who has lost their key, or an agent that is offline, can have the refund relayed by anyone, and the relayer cannot redirect it. The relayer pays the fee and gets nothing from the contract. Nobody is forced to run a relayer: a refund is callable at the deadline, not automatic.

A third party can also call `refund` at the deadline for a payer who was about to release at the last moment. Since `release` is already impossible at the deadline, the outcome is the same either way.

### Deadline races

The comparison uses the close time of the ledger that includes the transaction. A `release` that was valid when signed can fail if it lands in a ledger at or after the deadline, and the payer will then only be able to refund. Buyers should accept well before the deadline, and sellers should expect that a payer's signature on the last second may not land.

### Request ID squatting

The contract does not bind a request ID to anyone. Whoever opens an ID first owns it, with their own funds and their own seller. If the ID is guessable, a third party could open it first with different terms, locking their own funds until the deadline and making the intended `open` fail with `DuplicateRequest`. They gain nothing from the contract, and their funds come back to them, but they can block the intended request. The middleware detects such an escrow because its terms do not match the quote and does not start the job. Use unguessable request IDs.

### Direct transfers

Tokens sent to the contract's address with an ordinary transfer create no record and have no function that can send them out. There is no sweep. Do not send tokens to the contract except through `open`. Because `live_liabilities_equal_contract_balance` holds only when every token in the contract came through `open`, a stray transfer makes the balance larger than the live liabilities; it does not affect any escrow.

### Unsupported tokens

The accounting assumes `transfer` moves exactly `amount` or fails. Do not configure:

- fee-on-transfer or burn-on-transfer tokens: the contract would record more than it received and later payouts would eventually fail;
- rebasing tokens: balances change without transfers, so recorded amounts no longer equal holdings;
- tokens with hooks or non-standard `transfer` behaviour.

Stellar Asset Contracts have their own issuer powers. If the issuer sets revocable or clawback flags, the issuer can freeze the contract's balance or claw it back. A payee that is frozen or lacks a trustline makes that payout fail. The escrow stays `Funded` and the other outcome remains available only if its time window is open: a failed `release` can still be refunded after the deadline, a failed `refund` can be retried when the payer is authorized again.

### Storage expiry

Escrows are persistent entries that must be kept alive or restored. See [storage and TTL](../reference/storage-and-ttl.md). An unrestored archived entry cannot be refunded until it is restored. Restoration preserves contents and uniqueness. This has been shown in the test host only, not on a live network.

## What is not covered

- No formal verification, no fuzzing and no external audit. The tests are example-based; a property test for custody accounting is an open [Wave issue](../wave-issues.md).
- Behaviour on a live network beyond the testnet run recorded in the README (XLM Stellar Asset Contract; `open`, `release`, and a relayed refund).
- Resource and fee measurements: not documented yet (an open Wave issue).
- Protocol changes after protocol 30; re-check authorization and storage behaviour when you move to a new protocol.

## How to run the evidence yourself

```sh
cargo test --locked          # 27 tests, as in the quick start
cargo test --test deadline   # one file
cargo test --test auth -- --nocapture
```

The authorization tests (`tests/auth.rs`) clear the mocked authorizations (`set_auths(&[])`) before the decisive calls and supply only the exact authorizations in question with `mock_auths`, then assert that anything else fails.
