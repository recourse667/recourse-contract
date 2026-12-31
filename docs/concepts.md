# Concepts and worked examples

This page defines the vocabulary of the contract and works every rule through with concrete numbers. The numbers come from the contract's own tests (`tests/common/mod.rs`, `tests/deadline.rs`, `tests/lifecycle.rs`, `tests/events_and_ttl.rs`) and from the shared encoding vectors (`tests/fixtures/vectors.json`), so you can reproduce them with `cargo test`.

## Vocabulary

| Term | Meaning |
|---|---|
| **Escrow** | One record that binds a payer, a seller, an asset, an amount and a deadline to a request ID, plus a status. |
| **Request ID** | An opaque 32-byte value (`BytesN<32>`) that names one escrow. The contract does not interpret it. The middleware derives it from an idempotency key (see the [middleware concepts](https://github.com/recourse667/recourse-middleware/blob/main/docs/concepts.md)). |
| **Payer** | The address that funds the escrow, may accept the work, and receives any refund. |
| **Seller** | The address paid if the payer accepts. It must differ from the payer and must not be the contract itself. |
| **Asset** | The one SEP-41 token contract this deployment escrows, fixed in the constructor. |
| **Amount** | A positive `i128` in the asset's smallest unit ("base units"). |
| **Deadline** | A `u64` Unix timestamp in seconds, compared with the ledger's close time. |
| **Status** | `Funded`, `Released` or `Refunded`. Stored as the integers 0, 1 and 2. |
| **Relayer** | Whoever submits a `refund` transaction and pays its fee. Anyone can be one. |
| **Keeper** | A relayer-like role that calls `bump` so long-lived escrows do not expire from storage. |
| **TTL** | The number of ledgers an entry stays live before it is archived. |

## Base units

The contract never sees decimals. `amount` is the integer the token's `transfer` function takes. A Stellar Asset Contract that wraps a classic asset or native XLM uses 7 decimal places, so one whole unit is 10,000,000 base units. The testnet script in this repository escrows `10000000`, which is 1 XLM. The vectors use `5000000`, which is 0.5 of a unit. The unit tests use `500` and mint `10000` to the payer, which keeps the arithmetic easy to read.

`amount` must be strictly positive. `0` and negative values fail with `InvalidAmount` (error 2).

## The state machine

```
                        open
   (no record) ------------------------> Funded
                                          |   \
                  release (payer auth,    |    \  refund (no auth,
                  ledger time < deadline) |     \ ledger time >= deadline)
                                          v      v
                                      Released  Refunded
                                      (final)   (final)
```

| From | Call | Condition | To | Money moves |
|---|---|---|---|---|
| none | `open` | payer authorizes; all terms valid; ID unused | `Funded` | payer to contract, `amount` |
| `Funded` | `release` | payer authorizes; ledger time strictly before deadline | `Released` | contract to seller, `amount` |
| `Funded` | `refund` | ledger time at or after deadline | `Refunded` | contract to payer, `amount` |
| `Released` or `Refunded` | any of `release`, `refund` | none | unchanged | none; fails with `NotFunded` (6) |
| any | `open` with the same ID | none | unchanged | none; fails with `DuplicateRequest` (4) |

There is no transition out of `Released` or `Refunded`, and the record is never deleted.

## Worked example 1: deadline arithmetic

This is the layout used by `tests/deadline.rs`. The ledger clock starts at `1000`, the payer is funded with `10000`, and the escrow is `500` with deadline `2000`.

Opening needs `deadline > now`. At `now = 1000`:

| `deadline` passed to `open` | Result |
|---|---|
| 999 | `InvalidDeadline` (3) |
| 1000 | `InvalidDeadline` (3), the deadline must be strictly later than now |
| 1001 | accepted |
| 2000 | accepted (used below) |

After a successful `open(.., amount = 500, deadline = 2000)` the balances are payer 9500 and contract 500.

Now the decision window, with the ledger clock set to each value in turn:

| Ledger time | `release` | `refund` |
|---|---|---|
| 1999 (`deadline - 1`) | succeeds: seller receives 500 | fails: `DeadlineNotReached` (8); contract still holds 500 |
| 2000 (`deadline`) | fails: `DeadlinePassed` (7) | succeeds: payer is back to 10000 |
| 2001 (`deadline + 1`) | fails: `DeadlinePassed` (7) | succeeds |
| 3000000 (long after) | fails: `DeadlinePassed` (7) | succeeds (`refund_allowed_long_after_deadline`) |

The two windows never overlap and never leave a gap: for every ledger time exactly one of `release` and `refund` is allowed. `release` uses `now >= deadline` to reject. `refund` uses `now < deadline` to reject.

"Ledger time" is `env.ledger().timestamp()`: the close time of the ledger that includes your transaction, not the moment you submitted it. A `release` submitted at 1999 can still fail if it lands in a ledger that closes at 2000 or later. Leave a safety margin when accepting work.

## Worked example 2: money flow of both outcomes

Starting from payer 10000, seller 0, contract 0, amount 500:

| Step | Payer | Seller | Contract | Status |
|---|---|---|---|---|
| after `open` | 9500 | 0 | 500 | Funded |
| after `release` (accepted path) | 9500 | 500 | 0 | Released |
| after `refund` instead (timed-out path) | 10000 | 0 | 0 | Refunded |

Releasing and then trying to refund (or the reverse) changes nothing: the second call fails with `NotFunded`, and the test `only_one_payout_for_competing_decisions` asserts that the seller keeps 500 and the payer stays at 9500.

## Worked example 3: custody accounting

`live_liabilities_equal_contract_balance` opens six escrows of 500, releases two, refunds two and checks the contract balance after every step:

| After | Contract balance |
|---|---|
| 6 opens | 3000 |
| release of #1 and #2 | 2000 |
| refund of #3 and #4 | 1000 |

The sum of the `amount` fields of the escrows still `Funded` (#5 and #6) is 1000, equal to the contract balance. Payer + seller + contract also stays at the original 10000. The contract holds exactly the sum of its live escrows, provided the token behaves like a standard SEP-41 token and nobody sends tokens to the contract outside `open`.

## Worked example 4: duplicate request IDs

The request ID is the uniqueness key, and it stays taken after the escrow finishes.

1. `open(id = 0x01..01, ...)` succeeds.
2. A second `open` with the same ID fails with `DuplicateRequest` (4), whatever the other arguments.
3. After `release` the same second `open` still fails with `DuplicateRequest`. After `refund` too (`duplicate_rejected_after_refund_too`).
4. An `open` that fails because the payer lacks funds writes nothing, so that ID is still free for someone who can pay (`insufficient_balance_leaves_state_and_balances_unchanged`).

## Worked example 5: how an escrow is stored

The record is stored under the key `Escrow(request_id)` in persistent storage. The shared vector uses request ID `0x07` repeated 32 times, a `5000000` amount (0.5 of a unit), and a deadline of `1800000000` (`0x6b49d200`). The encoded `funded` value in `tests/fixtures/vectors.json` is an XDR map with seven entries, sorted by name:

| Field | Encoded as | Vector value |
|---|---|---|
| `amount` | `i128` | `5000000` (`0x4c4b40`) |
| `asset` | address | `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| `deadline` | `u64` | `1800000000` (`0x6b49d200`) |
| `payer` | address | `GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF` |
| `request_id` | bytes (32) | `07` repeated 32 times |
| `seller` | address | `GBRPYHIL2CI3FNQ4BXLFMNDLFJUNPU2HY3ZMFSHONUCEOASW7QC7OX2H` |
| `status` | `u32` | `0` Funded, `1` Released, `2` Refunded |

The three variants (`funded`, `released`, `refunded`) differ only in the last four bytes. The `key` vector is the XDR of the vector `["Escrow", <32 bytes>]`. The middleware decodes exactly these bytes in its tests, which is how the two repositories stay in agreement. See [shared vectors](developer/vectors.md).

## Worked example 6: TTL arithmetic

The constants in `src/storage.rs` assume roughly five seconds per ledger:

| Constant | Value | Meaning |
|---|---|---|
| `DAY_IN_LEDGERS` | 17,280 | 86,400 s / 5 s |
| `TTL_THRESHOLD` | 120,960 | 7 days: extend when fewer ledgers remain |
| `TTL_EXTEND_TO` | 518,400 | 30 days: extend to this many ledgers from now |

From the test `escrow_ttl_is_extended_and_bump_extends_it_again`:

1. Right after `open`, the escrow entry's TTL is exactly `518400`.
2. 25 days later (`25 * 17280 = 432000` ledgers) it has fallen to `518400 - 432000 = 86400`, which is below the 120,960 threshold.
3. `bump(request_id)` extends it back to `518400`.

`extend_ttl(threshold, extend_to)` only acts when the remaining TTL is below the threshold, so a `bump` made while 8 days remain does nothing. Details and the recovery procedure for archived entries are in [storage and TTL](reference/storage-and-ttl.md).

## Authorization in one table

| Function | Who must authorize | What the authorization covers |
|---|---|---|
| `open` | the `payer` argument | The exact call: request ID, payer, seller, asset, amount, deadline, and the nested token `transfer` of `amount` from payer to the contract |
| `release` | the payer stored in the escrow | The call `release(request_id)` |
| `refund` | nobody | Nothing. Funds can only go to the stored payer |
| `bump` | nobody | Nothing. It only extends TTLs |
| `get`, `asset` | nobody | Read-only |

If the payer signed for amount 1 and a submitter sends amount 500, the signature does not cover the call and `open` fails (`open_with_auth_for_different_terms_fails`). A seller cannot release on its own behalf, even with its own valid authorization (`release_requires_payer_auth_and_seller_cannot_self_release`).
