# Contributing

Contributions are welcome through pull requests on [recourse667/recourse-contract](https://github.com/recourse667/recourse-contract).

## Workflow

1. Fork the repository and branch from `main`.
2. Make small, focused commits using Conventional Commits: `feat:`, `fix:`, `test:`, `docs:`, `ci:`.
3. Before opening a pull request, run the checks CI runs:
   ```sh
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   ```
4. Put `Closes #<issue>` in the pull request description so Wave points are tracked. Credit only people who contributed to the change.
5. Never commit keys, seed phrases or `.env` files. Use testnet and local networks only.

## Where to start

Open starter issues, each sized for one contributor in a one-week Wave, are listed in [Wave issues](../wave-issues.md) with context, affected files, acceptance criteria and a test command. The [developer guide](../developer/setup.md) covers setup, the test layout and CI; [extending the contract](../developer/extending.md) explains how to change the interface safely.

## If you change the stored `Escrow` or its key

Regenerate the shared vectors with `UPDATE_VECTORS=1 cargo test --test vectors`, then copy `tests/fixtures/vectors.json` to `test/vectors.json` in `recourse-middleware`. See [shared vectors](../developer/vectors.md).

## Documentation changes

The docs in this folder are published as a GitBook site (`.gitbook.yaml` sets the root to `./docs/`). Every page must be listed in `SUMMARY.md`, and relative links must resolve. When code and docs disagree, fix the docs in the same pull request.

The repository's `CONTRIBUTING.md` is the canonical short version of this page.
