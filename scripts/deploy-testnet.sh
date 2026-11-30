#!/usr/bin/env bash
# Build and deploy one CoopQuorum treasury to Stellar testnet, then record its
# id in deployments/testnet.json.
#
# Usage:
#   scripts/deploy-testnet.sh <source-identity> <asset-contract-id> <founder,founder,...> \
#     [quorum_bps] [approval_bps] [voting_secs] [delay_secs]
#
# <source-identity> is a `stellar keys` identity that pays for the deploy. It
# needs testnet XLM: `stellar keys generate deployer --network testnet --fund`.
# To use native XLM as the treasury asset, pass the id printed by
# `stellar contract id asset --asset native --network testnet`.
set -euo pipefail

if [ $# -lt 3 ]; then
  sed -n '2,13p' "$0"
  exit 1
fi

SOURCE=$1
ASSET=$2
FOUNDERS=$3
QUORUM_BPS=${4:-5000}
APPROVAL_BPS=${5:-6000}
VOTING_SECS=${6:-172800}
DELAY_SECS=${7:-86400}
NETWORK=testnet

REPO=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO"

stellar contract build --locked
WASM=target/wasm32v1-none/release/treasury.wasm

# founders "G1,G2" -> JSON array ["G1","G2"]
FOUNDERS_JSON="[$(echo "$FOUNDERS" | sed 's/[^,][^,]*/"&"/g')]"

TREASURY_ID=$(stellar contract deploy \
  --wasm "$WASM" \
  --source-account "$SOURCE" \
  --network "$NETWORK" \
  -- \
  --asset "$ASSET" \
  --founders "$FOUNDERS_JSON" \
  --quorum_bps "$QUORUM_BPS" \
  --approval_bps "$APPROVAL_BPS" \
  --voting_secs "$VOTING_SECS" \
  --delay_secs "$DELAY_SECS")

WASM_HASH=$(sha256sum "$WASM" | cut -d' ' -f1)
DEPLOYED_AT=$(date -u +%Y-%m-%dT%H:%M:%SZ)

mkdir -p deployments
cat > deployments/testnet.json <<JSON
{
  "network": "testnet",
  "deployed_at": "$DEPLOYED_AT",
  "contracts": {
    "treasury": {
      "id": "$TREASURY_ID",
      "wasm_sha256": "$WASM_HASH",
      "asset": "$ASSET",
      "config": {
        "quorum_bps": $QUORUM_BPS,
        "approval_bps": $APPROVAL_BPS,
        "voting_secs": $VOTING_SECS,
        "delay_secs": $DELAY_SECS
      }
    }
  }
}
JSON

echo "treasury deployed: $TREASURY_ID"
echo "recorded in deployments/testnet.json"
