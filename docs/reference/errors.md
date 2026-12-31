# Errors

The contract defines one error enum, `Error`, with `#[contracterror]` and `#[repr(u32)]`. Codes are stable: a client can match on the number. They surface as `Error(Contract, #N)` in `stellar contract invoke` output and as the contract error code in the simulation result of an RPC call. In Rust tests, `try_*` client methods return `Err(Ok(Error::Name))`.

Failures that are not in this table come from the host or from the token contract, not from Recourse: a missing or mismatching payer authorization, and a failing `transfer` (insufficient balance, deauthorized trustline, frozen account).

| Code | Name | Raised by | Cause | Fix |
|---|---|---|---|---|
| 1 | `WrongAsset` | `open` | The `asset` argument differs from the asset set in the constructor | Read the configured asset with `asset` and pass exactly that contract ID |
| 2 | `InvalidAmount` | `open` | `amount` is 0 or negative | Use a positive number of base units |
| 3 | `InvalidDeadline` | `open` | `deadline` is not strictly after the current ledger time. A deadline equal to now is rejected | Pick a deadline in the future, leaving room for the time the transaction takes to land |
| 4 | `DuplicateRequest` | `open` | A record already exists for this request ID, in any status, including after release, refund or restoration | Use a new request ID. The old escrow can still be settled or inspected with `get` |
| 5 | `NotFound` | `get`, `release`, `refund`, `bump` | No live record for this request ID. It was never opened, or the entry is archived and has not been restored | Check the ID. If the escrow was opened, restore the archived entry (see [storage and TTL](storage-and-ttl.md)) |
| 6 | `NotFunded` | `release`, `refund` | The escrow is already `Released` or `Refunded` | Nothing to do: the money has already moved. Use `get` to see which outcome occurred |
| 7 | `DeadlinePassed` | `release` | Ledger time is at or after the deadline | The window to accept has closed. Anyone can call `refund` now |
| 8 | `DeadlineNotReached` | `refund` | Ledger time is before the deadline | Wait until the ledger time reaches the deadline, or `release` if you are the payer |
| 9 | `SamePayerAndSeller` | `open` | `payer` equals `seller` | Use two different addresses |
| 10 | `SellerIsContract` | `open` | `seller` is the escrow contract itself, which would leave a released payout stuck in custody | Use the real seller address |
| 11 | `NotInitialized` | `asset`, and any call that reads the asset (`open`) | No asset is stored in instance storage | Deploy with the constructor argument. Normally unreachable because the constructor runs at deployment |

## Precedence

When more than one problem applies, `open` reports the first failing check in this order: authorization, `WrongAsset`, `InvalidAmount`, `InvalidDeadline`, `SamePayerAndSeller`, `SellerIsContract`, `DuplicateRequest`, then the token transfer. `release` checks `NotFound`, `NotFunded`, authorization, then `DeadlinePassed`. `refund` checks `NotFound`, `NotFunded`, then `DeadlineNotReached`. This matters when you interpret a simulation failure: a bad amount on an already-used ID reports `InvalidAmount`, not `DuplicateRequest`.

## Reading errors from the CLI

```
stellar contract invoke ... -- refund --request_id <ID>
error: ... HostError: Error(Contract, #8)
```

`#8` is `DeadlineNotReached`. The exact surrounding text depends on the CLI version; match on the `#N`.

## Mapping to middleware errors

The middleware has its own error codes (strings such as `deadline_passed`) that it raises before a transaction is built. They are listed in the [middleware error reference](https://github.com/recourse667/recourse-middleware/blob/main/docs/reference/errors.md). The two sets are independent: the middleware refuses to prepare a `release` at or after the deadline (`deadline_passed`) so that you do not pay for a transaction the contract would reject with error 7.
