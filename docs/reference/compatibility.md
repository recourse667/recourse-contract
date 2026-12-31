# Compatibility and limitations

## Version matrix

All versions come from `Cargo.toml`, `Cargo.lock` and `.github/workflows/ci.yml` of `recourse-contract` 0.1.0.

| Component | Version | Source |
|---|---|---|
| Contract crate | `recourse-contract` 0.1.0 (`publish = false`) | `Cargo.toml` |
| License | Apache-2.0 | `Cargo.toml`, `LICENSE` |
| `soroban-sdk` | 30.0.0 (exact resolution in `Cargo.lock`) | `Cargo.toml`, `Cargo.lock` |
| `soroban-env-host` / `soroban-env-common` | 30.0.1 | `Cargo.lock` |
| `stellar-xdr` | 30.0.0 | `Cargo.lock` |
| Minimum Rust | 1.91.0 (the `rust-version` of `soroban-sdk` 30.0.0) | `soroban-sdk` manifest |
| Rust edition | 2021 | `Cargo.toml` |
| CI Rust | `stable` toolchain with `rustfmt`, `clippy` and target `wasm32v1-none` | `ci.yml` |
| Wasm target | `wasm32v1-none` | `ci.yml`, `examples/testnet.sh` |
| stellar-cli for Wasm builds | 30.0.0 or later. CI installs 30.0.1 | `soroban-sdk` build check, `ci.yml` |
| Crate type | `cdylib` and `rlib` | `Cargo.toml` |
| Release profile | `opt-level = "z"`, `lto`, `codegen-units = 1`, `panic = "abort"`, `overflow-checks = true`, `strip = "symbols"` | `Cargo.toml` |
| Ledger-time assumption for TTL constants | about 5 seconds per ledger | `src/storage.rs` |
| Middleware that targets this ABI | `@recourse667/recourse-middleware` 0.1.0 | middleware `package.json` |

The `soroban-sdk` major version tracks the protocol generation it was released for. Before you deploy, check that the target network's protocol version accepts contracts built with it. The README's compatibility note says the same.

## Networks

| Network | Status |
|---|---|
| Local test host (`cargo test`) | all 27 tests run here |
| Testnet | one recorded run on 2026-12-27 with the native XLM Stellar Asset Contract: `open` and `release` paid the seller in full, and an escrow with a short deadline was refunded by a relayer other than the payer. That run used the JavaScript SDK to deploy. `examples/testnet.sh` was not run |
| Local Quickstart | not exercised |
| Mainnet | not supported. The project is unaudited. Do not deploy |

## Token compatibility

| Token | Works | Notes |
|---|---|---|
| Native XLM through its Stellar Asset Contract | yes | Used in the testnet run and the example script |
| Other Stellar Asset Contracts (classic assets) | yes, with issuer caveats | Payee needs a trustline; revocable or clawback flags let the issuer freeze or claw back custody |
| Standard SEP-41 token contracts | yes | Must move exactly `amount` on `transfer` or fail |
| Fee-on-transfer, rebasing, burn-on-transfer | no | Accounting would diverge from holdings |
| Tokens with non-standard `transfer` behaviour or hooks | no | Not analysed |

## Address types

The contract takes `Address` values. `payer` can be any address that can authorize (a classic `G...` account or a contract account that implements authorization). `seller` can be a `G...` or `C...` address but not the escrow contract itself. The TypeScript middleware is narrower: it builds transactions for classic `G...` payers only. Muxed addresses (`M...`, and `W...` from Protocol 30) are not used anywhere in the tests or the middleware, and their handling was not analysed.

## Known limitations

State plainly, none of them hidden:

1. **Buyer-only release.** There is no dispute resolution and no delivery attestation. A payer can withhold `release` and take the refund.
2. **No automatic refund.** A refund must be submitted by someone.
3. **One asset per deployment**, fixed forever at deployment.
4. **Full amounts only.** No partial release, no splitting, no top-up.
5. **No extension of a deadline.** To give a job more time, open a new escrow.
6. **Escrows can be archived.** Long-deadline escrows need `bump`. Restoration was exercised in the test host only.
7. **No pause, no upgrade, no admin.** A bug found after deployment cannot be patched in place; deploy a new instance and let existing escrows run out.
8. **Plain transfers to the contract are unrecoverable.**
9. **Instance writes serialize calls.** Every state-changing call extends the shared instance entry, so state-changing calls to one deployment conflict with each other in parallel application. This limits throughput of one deployment; it does not affect correctness.
10. **Resource costs are not documented yet.** Measure with simulation on your network (an open Wave issue).
11. **Not audited.**
