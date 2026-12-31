# Troubleshooting

Find the symptom, check the likely cause, apply the fix. Error numbers refer to the [error table](reference/errors.md).

## Build and test

| Symptom | Cause | Fix |
|---|---|---|
| `error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract` | You ran a plain `cargo build` for Wasm, or your stellar-cli is older than 30 | Install stellar-cli 30.0.0 or later and run `stellar contract build`. `cargo test` is unaffected |
| `cargo test` is very slow the first time | `soroban-sdk` and its dependencies are compiling | Wait; later runs are fast. Keep one target directory |
| `error: cannot update the lock file ... because --locked was passed` | `Cargo.lock` does not match `Cargo.toml`, or you are building a different crate that depends on this one | Run without `--locked` once, review and commit the new lock file |
| `rustup` says the target `wasm32v1-none` is missing | Target not installed for the active toolchain | `rustup target add wasm32v1-none` |
| `tests/fixtures/vectors.json is out of date` | You changed `Escrow`, `Status` or `DataKey` | `UPDATE_VECTORS=1 cargo test --test vectors`, review, commit, and copy to the middleware ([vectors](developer/vectors.md)) |
| The vectors test fails only on Windows | Line endings | The test normalizes `\r\n`; make sure `.gitattributes` is respected and the file has no stray changes |
| clippy fails in CI but passes locally | Local toolchain older than CI's `stable` | `rustup update stable` |

## Deploy and invoke

| Symptom | Cause | Fix |
|---|---|---|
| Deploy fails with a constructor error | The constructor argument is missing | Pass `-- --asset <ASSET_CONTRACT_ID>` after the deploy flags |
| `Error(Contract, #1)` on `open` | `asset` differs from the configured asset | Run `asset` and pass the same ID |
| `Error(Contract, #3)` on `open` | Deadline is not in the future at the time the ledger closes | Use a later deadline; allow for transaction latency |
| `Error(Contract, #4)` on `open` | The request ID already exists, in any state | Use a new ID. Check with `get` if the first attempt actually landed |
| `Error(Contract, #5)` on `get`/`release`/`refund` | Wrong ID, wrong contract or archived entry | Verify the ID and contract. If it was opened, restore the entry ([storage and TTL](reference/storage-and-ttl.md)) |
| `Error(Contract, #6)` | The escrow is already settled | `get` it: status 1 means released, 2 refunded |
| `Error(Contract, #7)` on `release` | Ledger time reached the deadline | Only `refund` is possible now |
| `Error(Contract, #8)` on `refund` | Deadline not yet reached on the ledger | Wait for ledger time; check your clock against the ledger's |
| `Error(Contract, #9)` / `#10` on `open` | Payer equals seller, or seller is the escrow contract | Use different, real addresses |
| Authorization error on `open` or `release` | The signing key is not the payer, or the transaction was built with different arguments than were signed | Use `--source <payer key>`; re-simulate and re-sign after changing any argument |
| `open` fails in the token call (balance or trustline errors) | Payer lacks tokens, has no trustline, or is deauthorized by the issuer | Fund the payer; add the trustline; contact the issuer. Nothing was recorded |
| `release` or `refund` fails but arguments and time are right | The payee cannot receive the token (deauthorized, no trustline) | Fix the payee's side. The escrow stays `Funded`; retry |
| A call fails and mentions restoration or an archived entry | The persistent entry or the instance has expired | Restore it, then retry |
| `Error(Contract, #11)` | Contract deployed without a constructor argument | Redeploy with `--asset` |

## Funds look wrong

| Symptom | Check |
|---|---|
| Contract balance is higher than the sum of `Funded` escrows | Someone sent tokens by a plain transfer. They cannot be recovered through the contract |
| Escrow amount is higher than what the contract received | The token is not a standard SEP-41 token (fee on transfer). Do not use it |
| Payer balance did not change after `open` | The call failed; look at the error. A failed `open` writes nothing |
| Refund went to a different address than the caller | By design: it goes to the stored payer |

## Still stuck

Run the same sequence in a test using the fixture in `tests/common/mod.rs`, with `-- --nocapture`, and compare. If you find a bug, report security-relevant ones through the repository's Security tab and everything else as an issue with the exact calls, ledger times and errors.
