# Testing and CI

## How the tests are built

All tests are Rust integration tests in `tests/` that link the contract as a library (`crate-type = ["cdylib", "rlib"]`). They run in Soroban's `testutils` host, in process. The contract is registered natively, not as compiled Wasm, so the tests exercise the Rust logic with the real host's authorization, storage and token behaviour, but they do not measure Wasm execution cost.

`tests/common/mod.rs` provides the fixture used by most files:

| Item | Value |
|---|---|
| Ledger clock | starts at `START = 1_000` |
| Deadline | `DEADLINE = 2_000` |
| Amount | `AMOUNT = 500` |
| Token | a Stellar Asset Contract registered with `register_stellar_asset_contract_v2` |
| Payer balance | `10_000` minted at setup |
| Auth | `mock_all_auths()` (except in `auth.rs`) |
| Request IDs | `id(&env, n)` is 32 copies of byte `n` |

The fixture's `open(n)` opens escrow `n` with the constants above; `set_time(t)` moves the ledger clock.

## What each file covers

| File | Tests | Covers |
|---|---|---|
| `tests/lifecycle.rs` | 10 | Funding records terms and moves tokens; release and refund pay the right party and are terminal; duplicate IDs in every state; wrong asset; invalid terms (amount 0 and -1, deadline equal to and before now, payer equals seller, seller is the contract); insufficient balance; unknown IDs; custody accounting over six escrows |
| `tests/deadline.rs` | 5 | Release at `deadline - 1`; release rejected at and after the deadline; refund rejected at `deadline - 1` and allowed at `deadline`; refund long after; only one payout |
| `tests/auth.rs` | 5 | `open` without authorization; with authorization for different terms; `release` without payer authorization, and with only the seller's; `open` with exactly the signed tree (including the nested `transfer`); refund needs none |
| `tests/token_failures.rs` | 3 | A Stellar Asset Contract with the revocable flag where the issuer deauthorizes the payer or seller: failed `open` records nothing; failed `release` stays funded and is refundable later; failed `refund` stays funded until the payer is authorized again |
| `tests/events_and_ttl.rs` | 3 | `opened`, `released` and `refunded` events equal the expected receipts; escrow TTL is `TTL_EXTEND_TO` after `open`, drops with ledgers and `bump` restores it; an archived escrow is restored, refunded, and its ID stays taken |
| `tests/vectors.rs` | 1 | The XDR of `Escrow` in each status and of its storage key equals `tests/fixtures/vectors.json` |

Total: 27 tests.

## Writing a new test

1. Prefer the fixture: `let f = setup();` then `f.open(1)`, `f.set_time(DEADLINE)`, `f.client.release(&id(&f.env, 1))`.
2. Use the `try_` variants and compare with `Err(Ok(Error::Name))` to assert a contract error. A plain `is_err()` is right for host-level failures such as missing authorization or a failing token transfer.
3. Assert balances as well as state. The tests in this repository check the payer, seller and contract balances after every money-moving call.
4. For authorization behaviour, do not use `mock_all_auths`. Follow `tests/auth.rs`: register with auths mocked only for minting, clear them with `env.set_auths(&[])`, then supply exactly the `MockAuth` you want to test.
5. Test both sides of a boundary: one ledger before, at, and after.

## Test snapshots

The host writes a JSON snapshot per test into `test_snapshots/`. They are git-ignored in this repository because they change with the SDK. They are useful for reading what authorization tree a call carried or which ledger entries it touched.

## Continuous integration

`.github/workflows/ci.yml` runs on every push to `main` and on every pull request, in one job named `test` on `ubuntu-latest`:

| Step | Command | Fails when |
|---|---|---|
| Checkout | `actions/checkout@v4` | |
| Toolchain | `dtolnay/rust-toolchain@stable` with `rustfmt`, `clippy` and target `wasm32v1-none` | |
| Cache | `Swatinem/rust-cache@v2` | |
| Format | `cargo fmt --all -- --check` | any file is not formatted |
| Lint | `cargo clippy --locked --all-targets -- -D warnings` | any clippy warning, in lib or tests |
| Tests | `cargo test --locked` | any test fails, or `Cargo.lock` is out of date |
| Install CLI | downloads `stellar-cli` 30.0.1 for Linux from its GitHub release and installs it into `~/.cargo/bin` | download fails |
| Wasm build | `stellar contract build --locked --optimize=false` | the contract does not compile to Wasm for the network target |

`--locked` means CI never updates `Cargo.lock`; if you change a dependency, commit the new lock file. `--optimize=false` skips the Wasm optimizer, which keeps CI fast; the release profile still applies.

CI does not run the testnet script and does not deploy. There is no mainnet job.

## Running CI's checks locally

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
stellar contract build --locked --optimize=false
```

If the last command fails with "soroban-sdk requires stellar-cli v30.0.0+", update the CLI.

## Branch protection

The workflow's job name is `test`. If you configure required checks for `main`, use that name, and update it if the job is renamed.
