#!/usr/bin/env bash
# Pay the contracts' storage rent, so that no user has to. Anyone may run this.
#
#   scripts/keep-alive.sh [network] [identity] [days]
#
# It extends each contract's own entry and its code. It does nothing if they
# already have that long to live. On testnet 120 days costs about 60 test XLM for
# the contract and 25 for the board, and a missing identity is created and funded
# for free.
#
# Needs stellar-cli 30 or newer. Set STELLAR to use a copy that is not on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

network="${1:-testnet}"
identity="${2:-handpenny-deployer}"
days="${3:-120}"
stellar="${STELLAR:-stellar}"
# Ledgers close about every five seconds.
ledgers=$((days * 86400 / 5))

field() { sed -n "s/.*\"$1\": \"\([^\"]*\)\".*/\1/p" "$2"; }

if ! "$stellar" keys address "$identity" >/dev/null 2>&1; then
  [ "$network" = testnet ] || { echo "no identity called $identity"; exit 1; }
  "$stellar" keys generate "$identity" --network testnet --fund >/dev/null 2>&1
fi

extend() {
  "$stellar" contract extend "$@" --ledgers-to-extend "$ledgers" --ttl-ledger-only \
    --source-account "$identity" --network "$network" 2>/dev/null
}
for record in "deployments/$network.json" "deployments/$network-board.json"; do
  [ -f "$record" ] || continue
  contract="$(field contract "$record")"
  hash="$(field wasmHash "$record")"
  echo "$contract"
  echo "  entry lives until ledger $(extend --id "$contract")"
  echo "  code  lives until ledger $(extend --wasm-hash "$hash")"
done
