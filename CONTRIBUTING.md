# Contributing

1. Fork, branch from `main`.
2. Make small, focused commits using Conventional Commits (`feat:`, `fix:`, `test:`, `docs:`, `ci:`).
3. Before opening a PR run:
   ```sh
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
4. Put `Closes #<issue>` in the PR description. Credit only people who contributed to the change.
5. Never commit keys, seed phrases or `.env` files. Testnet and local networks only.

Starter issues are listed in [docs/wave-issues.md](docs/wave-issues.md).

If you change the stored `Escrow` or its key, regenerate the shared vectors with `UPDATE_VECTORS=1 cargo test --test vectors` and copy `tests/fixtures/vectors.json` to `recourse-middleware/test/vectors.json`.
