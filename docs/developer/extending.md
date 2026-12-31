# Extending the contract and releasing

## How to add a feature

The contract is small on purpose. A change usually touches the same four places. Work through them in order.

1. **State the rule first.** Write the rule in a sentence in the pull request: who authorizes, when it is allowed, what moves, which errors. If the rule changes money movement or authorization, say who is affected (payer, seller, relayer).
2. **Tests first.** Add the failing tests to the file that fits (`lifecycle.rs`, `deadline.rs`, `auth.rs`, `token_failures.rs`, `events_and_ttl.rs`). Include the boundary on each side and a balance assertion.
3. **Code.**
   - New function: add it to `impl Recourse` in `src/lib.rs`. Decide its authorization (`require_auth` on a stored or supplied address), return a `Result<_, Error>`, and extend TTLs the same way the existing writers do.
   - New error: append it to `Error` with the next number (12 is next). Never renumber or reuse a number: clients match on the code. Add a doc comment.
   - New stored field: add it to `Escrow` in `src/storage.rs`. This changes the stored value and therefore the vectors and the middleware (see below).
   - New event or field: add a struct or field in `src/events.rs` and bump `EVENT_VERSION`.
4. **Docs and vectors.** Update [contract reference](../reference/contract.md), [errors](../reference/errors.md), [events](../reference/events.md) or [storage and TTL](../reference/storage-and-ttl.md), the README, and `CHANGELOG.md`. If the stored encoding changed, regenerate the [shared vectors](vectors.md) and open the matching middleware change.

### Compatibility rules

| Change | Effect | What to do |
|---|---|---|
| New function | Additive | Document it; middleware unaffected |
| New error code at the end | Additive | Document it; clients that match on known codes must handle unknown codes |
| New event field or removed field | Changes the event payload | Bump `EVENT_VERSION`; update events page; tell downstream indexers |
| New field in `Escrow` or changed type | Changes the stored value and every decoder | New vectors, middleware `decodeEscrow` update, and a migration story: already-deployed contracts keep the old shape because there is no upgrade path |
| Different `DataKey` shape | Orphans existing records | Treat as a new deployment |
| Behaviour change in `open`, `release`, `refund` | Money-moving semantics | Needs a clear justification, new tests for both sides of every boundary, and a changelog note under a minor version bump |

Because the contract has no upgrade function, any shape change means a new deployment. Say so in the changelog.

### Review expectations

A reviewer will check that: authorization is on the right address; every state change happens before an external call it depends on, or the whole invocation is atomic by construction; terminal states stay terminal; request ID uniqueness is unaffected; tests assert balances; events are published only after success; documentation and vectors are updated.

## Release checklist

The project has not published a release yet; `0.1.0` is the version in `Cargo.toml`. When you cut one:

- [ ] `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass on `main`.
- [ ] CI is green on `main`, including `stellar contract build --locked --optimize=false`.
- [ ] `tests/fixtures/vectors.json` is current and identical to the copy in the matching middleware release.
- [ ] `Cargo.toml` version updated; `Cargo.lock` committed.
- [ ] `CHANGELOG.md`: the `Unreleased` section moved under the new version and date, with ABI and event changes called out.
- [ ] README "Verified" section updated to say what was actually run, with the date.
- [ ] Docs updated for every ABI, error, event or storage change; every relative link works.
- [ ] If the contract will be deployed to testnet for the release, record the network, the deployed contract ID and the Wasm hash in the release notes (testnet only; never mainnet while the project is unaudited).
- [ ] Tag `vX.Y.Z` and publish release notes that list the compatible middleware version.
- [ ] Keep the security contact and status (`pre-1.0, unaudited`) accurate.

## Issue workflow

`docs/wave-issues.md` is the source of the project's starter issues. `scripts/create-issues.sh` reads each `## ` section, requires the `Complexity` and `Type` lines and the `### Summary`, `### Acceptance Criteria` and `### Tech Stack` headings, and creates a GitHub issue per section (skipping titles that already exist). Keep that structure intact when you edit the file. Run `scripts/create-issues.sh --dry-run` to see what would be created without touching GitHub. See [Wave issues](../wave-issues.md).
