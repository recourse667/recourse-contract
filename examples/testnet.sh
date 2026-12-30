#!/usr/bin/env bash
# Testnet walkthrough: deploy against the native XLM Stellar Asset Contract, open an escrow,
# then release it. Requires a funded key named by $STELLAR_SOURCE_ACCOUNT (see .env.example).
# Not run in CI. Testnet only.
set -euo pipefail
: "${STELLAR_SOURCE_ACCOUNT:?set STELLAR_SOURCE_ACCOUNT to a key name from 'stellar keys ls'}"
NET=testnet
SRC="$STELLAR_SOURCE_ACCOUNT"

stellar contract build
ASSET=$(stellar contract id asset --asset native --network $NET)
ID=$(stellar contract deploy --wasm target/wasm32v1-none/release/recourse_contract.wasm \
  --source "$SRC" --network $NET -- --asset "$ASSET")
echo "escrow contract: $ID"

ME=$(stellar keys address "$SRC")
SELLER=$(stellar keys address "${SELLER_KEY:-$SRC}")   # set SELLER_KEY to a second key; payer and seller must differ
REQ=$(printf '%064x' "$RANDOM$RANDOM")
DEADLINE=$(( $(date +%s) + 600 ))

stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- open \
  --request_id "$REQ" --payer "$ME" --seller "$SELLER" --asset "$ASSET" --amount 10000000 --deadline "$DEADLINE"
stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- get --request_id "$REQ"

# Accepted path:
stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- release --request_id "$REQ"
# Timed-out path: open another escrow, wait for the deadline, then run:
#   stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- refund --request_id <REQ>
