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
