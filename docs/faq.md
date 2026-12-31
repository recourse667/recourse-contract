# FAQ

## Why not just use the x402 `exact` scheme?

`exact` pays the recipient directly when the payment settles, which is what you want for an instant response. It gives the buyer no on-chain way back if a later job never arrives. Recourse is a separate, opt-in escrow scheme for that case. It is not part of the x402 specification and does not talk to x402 facilitators; both sides must support it.

## What happens if I send tokens to the contract address?

Nothing records them and nothing can send them out. A plain transfer creates no escrow and cannot be recovered through this contract. Only `open` creates an escrow.

## Who can call `refund`?

Anyone, at or after the deadline. The funds always go to the payer stored in the escrow, whoever sends the transaction. The sender pays the fee.

## Is the refund automatic?

No. It becomes callable at the deadline. Someone must submit it. See [keepers and relayers](guides/keepers.md).

## Can the seller force a payout?

No. Only the payer can call `release`. If the payer never releases, the payer gets the refund after the deadline. That is the central limit of this version; price it into what you sell.

## Can the payer release after the deadline?

No. `release` fails with `DeadlinePassed` (7) at or after the deadline. After that only `refund` is possible.

## What if the ledger clock and my clock disagree?

The contract uses the closing ledger's timestamp. Clocks on your machine can differ by seconds. Leave margin when accepting, and when relaying a refund wait until the network's time reaches the deadline; otherwise you get `DeadlineNotReached` (8).

## Can I extend a deadline?

No. Terms are immutable. Open a new escrow with a new request ID if the work needs more time.

## Can the same request ID be reused after a refund?

No. Records are never deleted, so the ID stays taken (`DuplicateRequest`, 4), also after an archived entry is restored.

## Can I use two different tokens?

Not in one deployment. The asset is fixed in the constructor. Deploy one instance per asset.

## Does it support fee-on-transfer or rebasing tokens?

No. See [compatibility](reference/compatibility.md).

## Can an upgrade fix a bug?

There is no upgrade function and no admin. A fix means deploying a new instance. Existing escrows in the old instance keep working until they settle.

## How do I read an escrow without sending a transaction?

Call `get` (a read-only simulation) or fetch the ledger entry for the key `["Escrow", request_id]` with RPC `getLedgerEntries`. See the [integration guide](guides/integration.md).

## What does `bump` do and who pays for it?

It extends the time to live of one escrow entry and the contract instance. Whoever submits the transaction pays its fee. See [storage and TTL](reference/storage-and-ttl.md).

## Is this audited? Is it on mainnet?

No and no. It is pre-1.0 and unaudited, for testnet and local use. Do not put real funds in it.

## Where is the HTTP side?

In [`recourse-middleware`](https://github.com/recourse667/recourse-middleware): quotes, transaction preparation, confirmation and job start.

## How do I report a security problem?

Use GitHub's "Report a vulnerability" on the repository's Security tab. Do not open a public issue.
