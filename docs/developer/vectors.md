# Shared encoding vectors

The contract and the middleware live in two repositories but must agree on bytes: the middleware reads the escrow straight from the ledger and decodes it, and it builds the ledger key to read. The vectors pin both encodings so a change on either side that breaks the other fails a test.

## What is pinned

`tests/fixtures/vectors.json` has four hex strings:

| Key | Meaning |
|---|---|
| `funded` | XDR of an `Escrow` value with status `Funded` (`status = 0`) |
| `released` | same escrow, `status = 1` |
| `refunded` | same escrow, `status = 2` |
| `key` | XDR of the storage key `DataKey::Escrow(request_id)` |

The test fixture escrow has:

| Field | Value |
|---|---|
| `request_id` | `07` repeated 32 times |
| `payer` | `GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF` |
| `seller` | `GBRPYHIL2CI3FNQ4BXLFMNDLFJUNPU2HY3ZMFSHONUCEOASW7QC7OX2H` |
| `asset` | `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| `amount` | `5000000` |
| `deadline` | `1800000000` |

## How they are generated

`tests/vectors.rs` builds the three `Escrow` values and the key with the contract's own types and `ToXDR`, hex-encodes them, and compares the resulting file text with the committed file. Normal runs fail if they differ:

```
tests/fixtures/vectors.json is out of date; run UPDATE_VECTORS=1 cargo test --test vectors
```

With `UPDATE_VECTORS=1` the test rewrites the file instead of asserting (and returns early). Line endings are normalized (`\r\n` to `\n`) when comparing, so a Windows checkout does not fail.

## Keeping the two repositories in sync

When you change `Escrow`, `Status` or `DataKey` (field added, renamed, retyped; key shape changed):

1. In this repository run `UPDATE_VECTORS=1 cargo test --test vectors`, review the diff of `tests/fixtures/vectors.json`, and commit it.
2. Copy `tests/fixtures/vectors.json` to `test/vectors.json` in `recourse-middleware`.
3. In the middleware, update `decodeEscrow` and `escrowLedgerKey` in `src/escrow.ts` if the shape changed, and run `npm test`. The tests `decodes the contract's funded escrow`, `... released ...`, `... refunded ...` and `builds the same storage key as the contract` read the file.
4. Open both pull requests together and cross-reference them. Treat an ABI change as a breaking change: bump the contract's minor version (pre-1.0), say so in both changelogs, and note the compatible middleware version.

There is no automatic check that the two copies are identical; the discipline above is manual. A script or CI check that diffs them would be a good first issue.

## Reading a vector by hand

The `funded` value starts `0000001100000001 00000007 ...`: `0x11` is the `ScVal` tag for a map, `1` marks it present, and `7` is the entry count. Each entry is a symbol key (tag `0xf`), then the value. Entries are sorted by key, so the order is `amount`, `asset`, `deadline`, `payer`, `request_id`, `seller`, `status`. The final eight bytes are the status entry's value: tag `3` (`u32`) and the value `0`, `1` or `2`. That is why the three status vectors differ only in their last byte.

You can decode any of them with the JavaScript SDK:

```js
import { xdr, scValToNative } from '@stellar/stellar-sdk';
const v = xdr.ScVal.fromXDR(hexString, 'hex');
console.log(scValToNative(v));
```

## Why status is a number

`Status` is declared with `#[repr(u32)]` on a `#[contracttype]` enum, so it is stored as a `u32`. The middleware's `decodeEscrow` accepts both the number and a `["Funded"]`-style array form, to tolerate other encoders, but the contract itself always writes the number.
