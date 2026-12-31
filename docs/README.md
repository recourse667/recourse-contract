# Recourse escrow contract

`recourse-contract` is a Soroban smart contract that holds the payment for one asynchronous job until one of two things happens:

- the **payer accepts** the work before the deadline, and the whole amount goes to the **seller**; or
- the **deadline is reached** without acceptance, and **anyone** can relay a refund that sends the whole amount back to the **payer**.

It is the on-chain half of Recourse. The HTTP half, which quotes a request, prepares transactions and starts the job after the escrow is confirmed, is [`recourse-middleware`](https://github.com/recourse667/recourse-middleware). This site documents the contract. The [middleware documentation](https://github.com/recourse667/recourse-middleware/tree/main/docs) covers the service side.

Status: pre-1.0 (`0.1.0`), unaudited, intended for testnet and local use only. Do not put real funds in it.

## The problem

On Stellar, the x402 `exact` payment scheme moves a signed token transfer straight to the recipient. That is the right shape for an instant API call. It is a poor fit for a job that finishes later, such as an export or an agent task, because once the transfer settles the buyer has no on-chain way back if the job never arrives.

Recourse is a **separate, opt-in escrow scheme**. It is not part of the x402 specification and it does not talk to x402 facilitators. Both the buyer and the seller have to choose to use it. A plain token transfer to this contract's address does **not** create an escrow record and cannot be recovered through the contract.

## What the contract does

| Capability | Detail |
|---|---|
| Custody | `open` moves `amount` of one configured SEP-41 token from the payer into the contract and records an escrow in the same transaction. If the transfer fails, nothing is recorded. |
| Accept | `release` pays the stored seller, only with the payer's authorization, only while ledger time is strictly before the deadline. |
| Refund | `refund` pays the stored payer, with no authorization, only at or after the deadline. Anyone can submit it. |
| Uniqueness | A request ID can be opened once, ever. Records are never deleted, so a finished escrow still blocks the same ID. |
| Receipts | `opened`, `released` and `refunded` events carry a version number and the money fields. |
| Keep-alive | `bump` extends the time to live of one escrow and of the contract instance. Anyone can call it. |

## What the contract does not do

- **No dispute resolution.** Release depends only on the payer. A payer can receive the work, never call `release`, and take the refund after the deadline. Sellers should price that in.
- **No delivery proof.** The contract never learns whether the job ran. The deadline and the payer's decision are its only inputs.
- **No automatic refund.** A refund becomes callable at the deadline. Somebody must still submit the transaction and pay its fee.
- **No admin, no upgrade path, no fees.** The constructor takes only the asset. Payer, seller, amount and deadline cannot change after `open`. The contract takes no cut.
- **One asset per deployment.** The asset is fixed when the contract is deployed. Deploy another instance for another asset.
- **No partial amounts.** Each escrow pays out in full to exactly one party.
- **Standard tokens only.** Fee-on-transfer, rebasing and similar tokens are not supported. See [compatibility](reference/compatibility.md).

## How the contract and the middleware fit together

```
 Buyer / agent            Provider service (recourse-middleware)         recourse-contract
 -------------            ---------------------------------------         -----------------
 POST /quote  ----------> quote: request id, amount, seller, deadline
 <---------------------- 402 + quote
 sign `open` XDR -------> check signed call == quote, submit ----------> open(...)  Funded
                          read escrow, compare to quote
                          start the job (once)
 ... job runs ...
```

The two outcomes after `Funded`:

```
 Accepted before the deadline                Deadline reached without acceptance
 ----------------------------                -----------------------------------
 job completes                               job late, failed or never delivered
 buyer signs release  ------------> contract anyone submits refund -----------> contract
 contract pays SELLER                        contract pays PAYER
 status: Released                            status: Refunded
```

The middleware never holds the payer's keys and never decides who is paid. It prepares unsigned transactions, checks that the buyer's signed `open` matches the quote, and reads the escrow from the ledger to decide when to start the job. The contract is the only component that moves funds.

## Where to go next

| You want to | Read |
|---|---|
| Run the tests and build the Wasm | [Quick start](quick-start.md) |
| Understand the rules with worked numbers | [Concepts](concepts.md) |
| Call the contract from the command line | [Integration guide](guides/integration.md) |
| Review the contract's security properties | [Security review guide](guides/reviewers.md) |
| Keep escrows alive and relay refunds | [Keepers and relayers](guides/keepers.md) |
| Look up a function, error, event or storage key | [Contract reference](reference/contract.md), [errors](reference/errors.md), [events](reference/events.md), [storage and TTL](reference/storage-and-ttl.md) |
| Contribute | [Developer guide](developer/setup.md) and [Wave issues](wave-issues.md) |
