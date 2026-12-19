#!/usr/bin/env bash
# Deploy AgentPay Escrow ke Stellar TESTNET dan jalankan 1 siklus penuh:
# initialize -> create_escrow -> submit_delivery -> release,
# plus escrow kedua ber-deadline pendek untuk refund.
#
# Prasyarat: stellar CLI >= 22, rustup target wasm32v1-none.
# Identity testnet dibuat lokal oleh stellar CLI (di luar repo, ~/.config/stellar)
# dan didanai Friendbot. JANGAN pakai key mainnet / dana asli di sini.
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$PWD"
NETWORK="${NETWORK:-testnet}"
PAYER="${PAYER:-agentpay-payer}"
AGENT="${AGENT:-agentpay-agent}"
# XLM SAC testnet (native asset contract). Verifikasi ulang sebelum memakai
# token lain; USDC testnet tinggal ganti alamat ini saat initialize.
TOKEN="${TOKEN:-CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC}"
AMOUNT="${AMOUNT:-10000000}" # 1 XLM (7 desimal)

echo "== build =="
(cd contracts/agentpay-escrow && CARGO_TARGET_DIR="$ROOT/contracts/target" stellar contract build)
WASM="contracts/target/wasm32v1-none/release/agentpay_escrow.wasm"

echo "== identities (testnet, friendbot) =="
for name in "$PAYER" "$AGENT"; do
  stellar keys generate "$name" --network "$NETWORK" --fund 2>/dev/null || true
  addr="$(stellar keys address "$name")"
  # Fallback Friendbot via curl (lingkungan proxy-only: --fund CLI bisa gagal).
  curl -s --max-time 60 "https://friendbot.stellar.org/?addr=$addr" >/dev/null || true
  echo "$name: $addr"
done
PAYER_ADDR="$(stellar keys address "$PAYER")"
AGENT_ADDR="$(stellar keys address "$AGENT")"

echo "== deploy =="
CONTRACT_ID="$(stellar contract deploy --wasm "$WASM" --source "$PAYER" --network "$NETWORK")"
echo "CONTRACT_ID=$CONTRACT_ID"

invoke() { stellar contract invoke --id "$CONTRACT_ID" --network "$NETWORK" "$@"; }

echo "== initialize =="
invoke --source "$PAYER" -- initialize --admin "$PAYER_ADDR" --token "$TOKEN"

TASK_HASH="$(printf 'demo task: ringkas dokumen' | sha256sum | cut -d' ' -f1)"
DELIVERABLE_HASH="$(printf 'demo deliverable v1' | sha256sum | cut -d' ' -f1)"
DEADLINE="$(( $(date +%s) + 86400 ))"

echo "== create_escrow (1 XLM) =="
ESCROW_ID="$(invoke --source "$PAYER" -- create_escrow \
  --payer "$PAYER_ADDR" --agent "$AGENT_ADDR" --amount "$AMOUNT" \
  --deadline "$DEADLINE" --task_hash "$TASK_HASH")"
echo "ESCROW_ID=$ESCROW_ID"

echo "== submit_delivery (agent) =="
invoke --source "$AGENT" -- submit_delivery \
  --escrow_id "$ESCROW_ID" --deliverable_hash "$DELIVERABLE_HASH"

echo "== release (payer) =="
invoke --source "$PAYER" -- release --escrow_id "$ESCROW_ID"

echo "== get_escrow =="
invoke --source "$PAYER" -- get_escrow --escrow_id "$ESCROW_ID"

echo
echo "Selesai. Contract ID: $CONTRACT_ID"
echo "Explorer: https://stellar.expert/explorer/testnet/contract/$CONTRACT_ID"
echo "Catat tx hash tiap langkah (output stellar CLI / explorer) ke docs/TESTNET-PROOF.md"
