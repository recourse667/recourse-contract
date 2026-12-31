# Quick start

This page takes you from a clean checkout to a passing test run, and then to a testnet escrow. Every command is one the repository supports. Output shown below was captured from a real run unless a note says otherwise.

## Prerequisites

| Tool | Version | Why |
|---|---|---|
| Rust | 1.91 or later (`rust-version` of `soroban-sdk` 30.0.0) | Build and test |
| `wasm32v1-none` target | any | Build the contract Wasm (`rustup target add wasm32v1-none`) |
| `stellar` CLI | 30.0.1 or later for building Wasm (CI uses 30.0.1) | `stellar contract build`, deploy, invoke |

`soroban-sdk` 30 refuses to build a contract Wasm unless the build runs through `stellar contract build` with stellar-cli 30.0.0 or later. A plain `cargo build --release --target wasm32v1-none` stops with:

```
error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract

To fix, build with `stellar contract build` using stellar-cli v30.0.0+.
```

`cargo test` does not have this restriction because it builds for the host, not for Wasm.

## 1. Clone and run the tests

```sh
git clone https://github.com/recourse667/recourse-contract
cd recourse-contract
cargo test --locked
```

The tests use Soroban's `testutils` host and register a real Stellar Asset Contract, so they exercise token transfers, authorization and ledger time without a network. The first run compiles `soroban-sdk` and takes several minutes; later runs take seconds.

Captured output (only the test lines are kept here):

```
     Running tests\auth.rs
running 5 tests
test open_succeeds_with_exactly_the_payer_signed_terms ... ok
test open_with_auth_for_different_terms_fails ... ok
test open_without_payer_auth_fails ... ok
test refund_needs_no_auth_and_pays_the_payer ... ok
test release_requires_payer_auth_and_seller_cannot_self_release ... ok
test result: ok. 5 passed; 0 failed

     Running tests\deadline.rs
running 5 tests
test refund_allowed_long_after_deadline ... ok
test refund_rejected_at_deadline_minus_one_allowed_at_deadline ... ok
test only_one_payout_for_competing_decisions ... ok
test release_allowed_at_deadline_minus_one ... ok
test release_rejected_at_and_after_deadline ... ok
test result: ok. 5 passed; 0 failed

     Running tests\events_and_ttl.rs
running 3 tests
test escrow_ttl_is_extended_and_bump_extends_it_again ... ok
test archived_escrow_is_restored_refunds_and_stays_unique ... ok
test lifecycle_events_are_versioned_receipts ... ok
test result: ok. 3 passed; 0 failed

     Running tests\lifecycle.rs
running 10 tests
test invalid_terms_are_rejected ... ok
test duplicate_rejected_after_refund_too ... ok
test duplicate_request_ids_are_rejected_in_every_state ... ok
test insufficient_balance_leaves_state_and_balances_unchanged ... ok
test refund_pays_payer_even_when_relayed_by_anyone_and_is_terminal ... ok
test release_pays_seller_and_is_terminal ... ok
test open_moves_funds_into_custody_and_records_terms ... ok
test unknown_request_errors ... ok
test wrong_asset_is_rejected ... ok
test live_liabilities_equal_contract_balance ... ok
test result: ok. 10 passed; 0 failed

     Running tests\token_failures.rs
running 3 tests
test open_from_a_frozen_payer_records_nothing ... ok
test failed_release_stays_funded_and_can_still_be_refunded ... ok
test failed_refund_stays_funded_until_the_payer_is_authorized_again ... ok
test result: ok. 3 passed; 0 failed

     Running tests\vectors.rs
running 1 test
test escrow_value_and_key_encodings_match_the_shared_vectors ... ok
test result: ok. 1 passed; 0 failed
```

That is 27 tests across six files. What each file covers is listed in [testing and CI](developer/testing-and-ci.md).

Tests also write `test_snapshots/*.json` (ignored by git): the host's recorded ledger state for each test. They are a handy way to see the exact authorization trees and storage entries a test produced.

## 2. Build the Wasm

```sh
rustup target add wasm32v1-none
stellar contract build
```

The output is `target/wasm32v1-none/release/recourse_contract.wasm`. The release profile in `Cargo.toml` uses `opt-level = "z"`, link-time optimization, `panic = "abort"` and `overflow-checks = true`, so any arithmetic overflow aborts the call instead of wrapping. The README records a size of about 25 KB for the build.

Not verified in the documentation run: the machine used to write these pages had stellar-cli 27.1.0, which is too old for `soroban-sdk` 30, so the Wasm build was not repeated there. The CI job `stellar contract build --locked --optimize=false` with stellar-cli 30.0.1 is the check of record.

## 3. Run the format and lint checks

These are the same commands CI runs before the tests:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

## 4. Try it on testnet

The script `examples/testnet.sh` deploys the contract against the native XLM Stellar Asset Contract, opens an escrow of `10000000` base units (1 XLM) with a 600 second deadline, reads it back and releases it. It needs the stellar CLI and two funded testnet keys. Keys live in the CLI's own key store; nothing is written to the repository.

```sh
stellar keys generate buyer  --network testnet --fund
stellar keys generate seller --network testnet --fund
STELLAR_SOURCE_ACCOUNT=buyer SELLER_KEY=seller ./examples/testnet.sh
```

What the script does, step by step (see the [integration guide](guides/integration.md) for the same calls with explanations):

1. `stellar contract build`
2. `stellar contract id asset --asset native --network testnet` gives the asset's contract ID.
3. `stellar contract deploy ... -- --asset "$ASSET"` deploys with the constructor argument and prints the escrow contract ID.
4. `open` with a fresh random request ID, the buyer as payer and the seller key's address as seller.
5. `get` prints the stored escrow.
6. `release` pays the seller. To see the timed-out path instead, open a second escrow, wait until its deadline has passed, and call `refund`.

Status of this path: the README records a testnet run on 2026-12-27 using the native XLM Stellar Asset Contract, in which `open` then `release` paid the seller in full and a second escrow with a short deadline was refunded by a relayer other than the payer. That run used the JavaScript SDK for deployment. The script `examples/testnet.sh` itself has not been run end to end, and it was not run while writing this documentation.

## Next steps

- [Concepts and worked examples](concepts.md) explains each rule with numbers.
- [Integration guide](guides/integration.md) shows every function as a `stellar contract invoke` call.
- [Developer guide](developer/setup.md) covers the repository layout, CI and how to extend the contract.
