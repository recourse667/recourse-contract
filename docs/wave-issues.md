# Wave issues

Open tasks, each sized for one contributor in a one-week Wave sprint.
Points: Trivial 100, Medium 150, High 200.

Every task starts from the same setup and must keep CI green:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

`scripts/create-issues.sh` turns each `## ` section of this page into a GitHub
issue, so keep the layout: a commit-style title, the `Complexity` and `Type`
lines, then `### Summary`, `### Acceptance Criteria` and `### Tech Stack`.

---

## test(storage): archive and restore of a funded escrow

- Complexity: High
- Type: test

### Summary

Records are persistent and the README says an archived escrow can be restored and refunded. Only TTL extension is tested today. A test (SDK testutils or a local Quickstart script) that lets a funded entry expire, restores it, completes `refund`, and shows `open` with the same ID still fails.

Implementation hints: `tests/events_and_ttl.rs`, `src/storage.rs`; advance `sequence_number` with `env.ledger().with_mut`. Testutils may emulate automatic restoration: state what it does and does not prove. Cover an archived contract instance too.

### Acceptance Criteria

- [ ] The test passes in CI or a documented script runs against Quickstart, and the README recovery section matches the observed behaviour.
- [ ] CI checks pass

Test command: `cargo test`

### Tech Stack

Rust, soroban-sdk 30

---

## test(events): event receipt fixtures

- Complexity: Medium
- Type: test

### Summary

Indexers need stable examples of the `released` and `refunded` events. `tests/vectors.rs` pins storage encodings only. Add XDR fixtures for all three events and a test that fails when the schema changes without an `EVENT_VERSION` bump.

Implementation hints: `src/events.rs`, `tests/fixtures/`. Event types have `to_xdr` helpers in testutils.

### Acceptance Criteria

- [ ] Fixtures decode both terminal outcomes and retain request ID and amount.
- [ ] CI checks pass

Test command: `cargo test --test events_and_ttl`

### Tech Stack

Rust, soroban-sdk 30

---

## test(accounting): property test for custody accounting

- Complexity: Medium
- Type: test

### Summary

The contract balance must equal the sum of `Funded` amounts. Random sequences of open, release, refund and time jumps.

Implementation hints: `proptest` (dev-dependency; pin the current crates.io version), helpers in `tests/common/mod.rs`.

### Acceptance Criteria

- [ ] At least 100 random sequences check the invariant after every step.
- [ ] CI checks pass

Test command: `cargo test`

### Tech Stack

Rust, proptest

---

## feat(bindings): generate and check TypeScript bindings

- Complexity: Medium
- Type: feature

### Summary

The middleware encodes calls by hand. Generated bindings would catch ABI drift. CI step that runs `stellar contract build` and `stellar contract bindings typescript` and uploads the result as an artifact.

Implementation hints: `.github/workflows/ci.yml`.

### Acceptance Criteria

- [ ] The artifact is produced on every PR and the README says how to consume it.
- [ ] CI checks pass

Test command: `stellar contract build`

### Tech Stack

stellar-cli, TypeScript

---

## docs(cost): resource costs per function

- Complexity: Trivial
- Type: docs

### Summary

Integrators need to know what `open`, `release` and `refund` cost. A test that registers the compiled Wasm and prints `env.cost_estimate().resources()`, plus a README table.

Implementation hints: Native registration omits VM costs, so use the Wasm.

### Acceptance Criteria

- [ ] The table lists instructions and read/write entries for each function.
- [ ] CI checks pass

Test command: `stellar contract build && cargo test -- --nocapture`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(examples): keeper script for refunds and TTL bumps

- Complexity: Medium
- Type: feature

### Summary

Refunds are callable, not automatic, and long-deadline escrows need `bump` to stay live. The [keepers guide](guides/keepers.md) describes the loop but the repository ships no script. Add `examples/keeper.sh` that reads a list of request IDs, calls `get`, relays `refund` once the ledger time reaches the deadline, and calls `bump` when the deadline is more than 6 days away.

Implementation hints: Use `stellar contract invoke` as in `examples/testnet.sh`. Read the latest ledger close time from RPC, not the local clock. Treat error 6 (`NotFunded`) as already settled and error 8 (`DeadlineNotReached`) as "try later".

### Acceptance Criteria

- [ ] On testnet, one escrow past its deadline is refunded and one escrow with a far deadline is bumped in a single run.
- [ ] The keepers guide links the script and lists its inputs.
- [ ] CI checks pass

Test command: `bash -n examples/keeper.sh && cargo test`

### Tech Stack

Bash, stellar-cli 30

---

## ci(release): attach the Wasm and its sha256 to tagged releases

- Complexity: Trivial
- Type: ci

### Summary

Reviewers who want to check a deployed contract against the source need the exact Wasm. Add a workflow that runs on `v*` tags, builds with `stellar contract build`, and uploads `recourse_contract.wasm` with a `sha256sum` file to the GitHub release.

Implementation hints: Reuse the stellar-cli install step from `.github/workflows/ci.yml`. Compare the hash with `stellar contract info` output for a deployed contract in the release notes.

### Acceptance Criteria

- [ ] Pushing a tag creates a release with the Wasm and a matching sha256 file.
- [ ] `docs/developer/extending.md` describes the release step.
- [ ] CI checks pass

Test command: `stellar contract build && sha256sum target/wasm32v1-none/release/recourse_contract.wasm`

### Tech Stack

GitHub Actions, stellar-cli 30

---

## test(local): run the example flow against a local Quickstart network

- Complexity: Medium
- Type: test

### Summary

The contract has one recorded testnet run and `examples/testnet.sh` has never been run end to end. Add a CI job that starts the `stellar/quickstart` container in local mode, funds two keys with its friendbot, and runs the accepted path of the example script against it.

Implementation hints: Make the network name configurable in `examples/testnet.sh` (it is hard-coded to `testnet`). Keep the job separate from the main test job so a container failure does not hide unit test results.

### Acceptance Criteria

- [ ] The job deploys, opens and releases an escrow on a local network and fails if any step fails.
- [ ] `docs/reference/compatibility.md` marks local Quickstart as exercised.
- [ ] CI checks pass

Test command: `STELLAR_NETWORK=local STELLAR_SOURCE_ACCOUNT=buyer SELLER_KEY=seller ./examples/testnet.sh`

### Tech Stack

GitHub Actions, Docker, stellar-cli 30
