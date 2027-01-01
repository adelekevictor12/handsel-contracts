#!/usr/bin/env bash
# Build the contract, deploy it, record where it went and pay its rent.
#
#   scripts/deploy.sh [network] [identity]
#
# The contract has no constructor, no admin and no upgrade, so there is nothing
# to configure afterwards. Deploying twice gives two separate contracts.
#
# Needs stellar-cli 30 or newer. Set STELLAR to use a copy that is not on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

network="${1:-testnet}"
identity="${2:-handsel-deployer}"
stellar="${STELLAR:-stellar}"
wasm="target/wasm32v1-none/release/handsel.wasm"
record="deployments/$network.json"

if ! "$stellar" keys address "$identity" >/dev/null 2>&1; then
  [ "$network" = testnet ] || { echo "no identity called $identity"; exit 1; }
  "$stellar" keys generate "$identity" --network testnet --fund >/dev/null 2>&1
fi
deployer="$("$stellar" keys address "$identity" 2>/dev/null)"

"$stellar" contract build >/dev/null 2>&1
hash="$(sha256sum "$wasm" | cut -d' ' -f1)"
echo "deploying $hash as $deployer"

log="$(mktemp)"
id="$("$stellar" contract deploy --wasm "$wasm" --source "$identity" --network "$network" 2>"$log")"
tx="$(grep -oE '[0-9a-f]{64}' "$log" | grep -v "$hash" | tail -1)"
rm -f "$log"

mkdir -p deployments
cat >"$record" <<JSON
{
  "network": "$network",
  "contract": "$id",
  "wasmHash": "$hash",
  "deployTx": "$tx",
  "deployer": "$deployer",
  "commit": "$(git rev-parse HEAD)",
  "deployedAt": "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
}
JSON
cat "$record"
scripts/keep-alive.sh "$network" "$identity"
