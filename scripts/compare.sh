#!/usr/bin/env bash
# Say whether what is in dist/ is what runs on a network, in Markdown.
#
#   scripts/compare.sh [network]
set -euo pipefail
cd "$(dirname "$0")/.."

network="${1:-testnet}"

# compare <name> <wasm> <record>
compare() {
  field() { sed -n "s/.*\"$1\": \"\([^\"]*\)\".*/\1/p" "$2"; }
  local built deployed
  built="$(sha256sum "dist/$2" | cut -d' ' -f1)"
  echo "### $1"
  echo
  echo "| | SHA-256 |"
  echo "|---|---|"
  echo "| Built from this commit | \`$built\` |"
  if [ ! -f "$3" ]; then
    echo
    echo "It is not deployed on $network."
    echo
    return
  fi
  deployed="$(field wasmHash "$3")"
  echo "| On $network, at \`$(field contract "$3")\` | \`$deployed\` |"
  echo
  if [ "$built" = "$deployed" ]; then
    echo "They are the same. The size is $(wc -c <"dist/$2") bytes."
  else
    echo "They differ. The contract has changed since it was last deployed."
  fi
  echo
}

compare "The contract" handpenny.wasm "deployments/$network.json"
compare "The board" handpenny_board.wasm "deployments/$network-board.json"
