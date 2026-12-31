# Security policy

This contract is pre-1.0 and unaudited. Do not use it with real funds.

## Reporting a vulnerability

Report vulnerabilities privately through GitHub's "Report a vulnerability" feature on the repository (Security tab). Do not open a public issue for a suspected vulnerability. The project aims to acknowledge reports within 7 days.

## Scope

In scope: the Soroban contract in `src/`.

Out of scope: the token contract you configure, and the middleware (report those in [`recourse-middleware`](https://github.com/recourse667/recourse-middleware)).

## What to include

The calls you made (function, arguments, source account), the ledger times involved, the network or test setup, the observed result and the result you expected. A failing test in the style of `tests/` is the most useful report.

## Background

The [security review guide](../guides/reviewers.md) lists the guarantees the contract aims to give, the threat model and the known limits, so you can tell whether a finding is a bug or a documented limitation.
