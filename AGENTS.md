# recourse-contract agent instructions

## Project context

Recourse is an opt-in escrow scheme for Stellar x402-style paid jobs. A buyer funds an escrow for one
request; before the deadline the buyer can `release` it to the seller, and at or after the deadline
anyone can relay `refund`, which always pays the stored payer. Two repositories make up the project:

| Repository | Holds |
|---|---|
| `recourse667/recourse-contract` (this one) | The Soroban escrow: authorization, lifecycle, storage and TTL, SEP-41 custody, events |
| `recourse667/recourse-middleware` | The TypeScript HTTP layer: quotes, open transaction preparation, confirmation, job reconciliation |

Keep HTTP quoting and job orchestration in the middleware repository.

## Rules for changes

- Read `README.md`, `docs/concepts.md` and `docs/reference/contract.md` before changing `src/`.
- Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and
  `cargo test --locked` before every commit. CI runs the same commands and builds the Wasm with
  `stellar contract build`.
- If the stored `Escrow` or its key changes, regenerate `tests/fixtures/vectors.json` with
  `UPDATE_VECTORS=1 cargo test --test vectors` and copy it to the middleware's `test/vectors.json`.
- If an event payload changes, bump `EVENT_VERSION` in `src/events.rs`.
- No `unwrap()` outside tests, no floats, integer base units only.
- One commit per logical change, Conventional Commits (`type(scope): description`).
- Use local networks or testnet. Keep credentials and private keys outside the repository.
