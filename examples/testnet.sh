#!/usr/bin/env bash
# Testnet walkthrough: deploy against the native XLM Stellar Asset Contract, open an escrow,
# then release it. Requires two funded keys: $STELLAR_SOURCE_ACCOUNT (payer) and $SELLER_KEY (seller).
# See .env.example.
# Not run in CI. Testnet only.
set -euo pipefail
: "${STELLAR_SOURCE_ACCOUNT:?set STELLAR_SOURCE_ACCOUNT to a key name from 'stellar keys ls'}"
: "${SELLER_KEY:?set SELLER_KEY to a second key name: payer and seller must differ}"
NET=testnet
SRC="$STELLAR_SOURCE_ACCOUNT"

stellar contract build
ASSET=$(stellar contract id asset --asset native --network $NET)
ID=$(stellar contract deploy --wasm target/wasm32v1-none/release/recourse_contract.wasm \
  --source "$SRC" --network $NET -- --asset "$ASSET")
echo "escrow contract: $ID"

ME=$(stellar keys address "$SRC")
SELLER=$(stellar keys address "$SELLER_KEY")
if [ "$ME" = "$SELLER" ]; then
  echo "SELLER_KEY must name a different account from STELLAR_SOURCE_ACCOUNT" >&2
  exit 1
fi
REQ=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')   # 32 random bytes as 64 hex characters
DEADLINE=$(( $(date +%s) + 600 ))

stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- open \
  --request_id "$REQ" --payer "$ME" --seller "$SELLER" --asset "$ASSET" --amount 10000000 --deadline "$DEADLINE"
stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- get --request_id "$REQ"

# Accepted path:
stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- release --request_id "$REQ"
# Timed-out path: open another escrow, wait for the deadline, then run:
#   stellar contract invoke --id "$ID" --source "$SRC" --network $NET -- refund --request_id <REQ>
