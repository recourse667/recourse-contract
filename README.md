# recourse-contract

[![CI](https://github.com/recourse667/recourse-contract/actions/workflows/ci.yml/badge.svg)](https://github.com/recourse667/recourse-contract/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/recourse667/recourse-contract)](https://github.com/recourse667/recourse-contract/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Docs](https://img.shields.io/badge/docs-GitBook-blue)](https://joseph-6.gitbook.io/recourse-contract-documentation/)

Soroban escrow that gives Stellar x402-style API buyers a refund path when a paid job misses
its deadline.

## Why it matters for Stellar

x402 on Stellar pays with signed Soroban authorization, and the standard `exact` scheme sends
funds straight to the recipient. For asynchronous work (exports, agent tasks) the buyer then has
no on-chain way back. Recourse is a **separate, opt-in escrow scheme**: both sides must support
it. A plain token transfer to the contract address creates **no** escrow record and cannot be
recovered through this contract.

The HTTP side lives in [`recourse-middleware`](https://github.com/recourse667/recourse-middleware).

Status: pre-1.0, unaudited, testnet and local use only.

## Lifecycle

| Function | Who authorizes | When | Effect |
|---|---|---|---|
| `__constructor(asset)` | deployer | deploy | Fixes the one SEP-41 asset for this deployment |
| `asset()` | anyone | any time | Returns that asset |
| `open(request_id, payer, seller, asset, amount, deadline)` | payer | `deadline` in the future | Transfers `amount` into custody and records the escrow as `Funded` |
| `get(request_id)` | anyone | any time | Returns the `Escrow` record |
| `release(request_id)` | payer | ledger time `< deadline` | Pays the seller, status `Released` |
| `refund(request_id)` | nobody (anyone relays) | ledger time `>= deadline` | Pays the stored payer, status `Refunded` |
| `bump(request_id)` | nobody | any time | Extends TTL of the record and the instance |

`request_id` is an opaque 32-byte value. `amount` is a positive `i128` in the asset's base units.
`deadline` is a ledger timestamp in unix seconds. `Released` and `Refunded` are final.

A refund is *callable* at the deadline, not automatic: someone must submit the transaction and
pay its fee.

### Errors

| Code | Name | Code | Name |
|---|---|---|---|
| 1 | `WrongAsset` | 6 | `NotFunded` |
| 2 | `InvalidAmount` | 7 | `DeadlinePassed` |
| 3 | `InvalidDeadline` | 8 | `DeadlineNotReached` |
| 4 | `DuplicateRequest` | 9 | `SamePayerAndSeller` |
| 5 | `NotFound` | 10 | `SellerIsContract` |
| | | 11 | `NotInitialized` |

### Events

Topics are `["recourse", name, request_id]`; data is a map with `version = 1`.

| Name | Data fields |
|---|---|
| `opened` | `version, payer, seller, asset, amount, deadline` |
| `released` | `version, seller, amount` |
| `refunded` | `version, payer, amount` |

## Quick start

Requires Rust 1.91+ with the `wasm32v1-none` target. Building Wasm with soroban-sdk 30 needs `stellar` CLI 30 or later.

```sh
rustup target add wasm32v1-none
cargo test                 # local Soroban tests, no network
stellar contract build
```

Testnet walkthrough (deploy, open, release):

```sh
stellar keys generate buyer --network testnet --fund
stellar keys generate seller --network testnet --fund
STELLAR_SOURCE_ACCOUNT=buyer SELLER_KEY=seller ./examples/testnet.sh
```

## Configuration

| Setting | Where | Meaning |
|---|---|---|
| `asset` | constructor argument | The only SEP-41 token accepted |
| `TTL_THRESHOLD` / `TTL_EXTEND_TO` | `src/storage.rs` | Extend when under 7 days remain, up to 30 days |
| `STELLAR_SOURCE_ACCOUNT`, `SELLER_KEY` | example script | Key names from `stellar keys` |

## Storage, TTL and recovery

- Each escrow is its own `persistent` entry. Different requests do not share a written ledger
  key in contract storage (they do share the token balance of this contract).
- Records are never deleted, so each one is also the uniqueness marker for its request ID.
- TTL is extended on every write; anyone can call `bump`. For deadlines longer than 30 days,
  schedule `bump` calls.
- An archived persistent entry keeps its contents. Restore it (automatic restoration in
  `InvokeHostFunction` since Protocol 23, or `stellar contract restore`), then call `release` or
  `refund` as usual. A restored record still rejects a second `open` with `DuplicateRequest`.
  Archival and restoration have **not** been exercised against a live network yet.

## Unsupported token behaviour

The accounting assumes `transfer` moves exactly `amount` or fails. Do **not** configure a
fee-on-transfer, rebasing or otherwise non-standard token. For Stellar Asset Contracts, an
issuer with revocable or clawback flags can freeze or claw back the contract's balance; a frozen
payee makes the payout fail and the escrow stays `Funded`.

## Verified

- `cargo fmt`, `cargo clippy -D warnings` and 27 local Soroban tests pass; the Wasm builds (about 25 KB).
- A testnet run on 2026-12-27 with the native XLM Stellar Asset Contract: `open` then `release` paid the seller the
  full amount; a second escrow with a short deadline was refunded by a relayer other than the payer and ended `Refunded`.
  The script `examples/testnet.sh` was not run; the run above used the JS SDK for deployment.

## Compatibility

`soroban-sdk` 30.0.0 (see `Cargo.toml`). Check that the target network's protocol version
supports it before deploying.

## Security

See [SECURITY.md](SECURITY.md). Release relies only on the payer's acceptance: a payer can
receive the work, withhold `release`, and take the refund after the deadline. Sellers should
price that in; dispute resolution and delivery attestations are not part of this MVP.

## Documentation

Documentation sites:

- [Recourse project documentation](https://joseph-6.gitbook.io/recourse-documentation/): how the contract and middleware fit together, money and risk, roadmap
- [Recourse contract documentation](https://joseph-6.gitbook.io/recourse-contract-documentation/): this repository's `docs/` folder

Full documentation (GitBook source in [docs/](docs/README.md), root set by `.gitbook.yaml`):

| Topic | Page |
|---|---|
| Concepts and worked numbers (deadline boundaries, custody accounting, TTL arithmetic) | [docs/concepts.md](docs/concepts.md) |
| Run the tests, build the Wasm, testnet walkthrough | [docs/quick-start.md](docs/quick-start.md) |
| Every function with its auth rule and check order | [docs/reference/contract.md](docs/reference/contract.md) |
| Error codes 1 to 11, with cause and fix | [docs/reference/errors.md](docs/reference/errors.md) |
| Events (topics and data) | [docs/reference/events.md](docs/reference/events.md) |
| Storage keys, TTL, archival and restoration | [docs/reference/storage-and-ttl.md](docs/reference/storage-and-ttl.md) |
| Calling the contract with `stellar contract invoke` | [docs/guides/integration.md](docs/guides/integration.md) |
| Security review guide and threat model | [docs/guides/reviewers.md](docs/guides/reviewers.md) |
| Keepers and relayers | [docs/guides/keepers.md](docs/guides/keepers.md) |
| Developer guide: setup, tests and CI, shared vectors, extending, release | [docs/developer/setup.md](docs/developer/setup.md) |
| FAQ and troubleshooting | [docs/faq.md](docs/faq.md), [docs/troubleshooting.md](docs/troubleshooting.md) |

The HTTP side is documented in the [middleware docs](https://github.com/recourse667/recourse-middleware/tree/main/docs).

## Maintainer

[recourse667](https://github.com/recourse667)

[![Contributors](https://contrib.rocks/image?repo=recourse667/recourse-contract)](https://github.com/recourse667/recourse-contract/graphs/contributors)

## Contributing and license

[CONTRIBUTING.md](CONTRIBUTING.md) and [docs/wave-issues.md](docs/wave-issues.md). Apache-2.0.
