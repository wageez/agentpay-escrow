# AgentPay Escrow — Soroban contract

Escrow pembayaran task untuk AI agent di Stellar (Soroban), untuk
Stellar Hacks: Full Orbit. Payer mengunci token di kontrak dengan hash task
+ deadline; agent submit hash deliverable; payer me-release dana, atau dana
refund setelah deadline tanpa delivery, atau agent claim bila payer diam
melewati review window (1 jam, konstanta `REVIEW_WINDOW`). Admin tidak bisa
memindahkan dana escrow. Scope persis: `../docs/PRODUCT.md` §5.

## Fungsi

| Fungsi | Siapa | Aturan |
|---|---|---|
| `initialize(admin, token)` | deployer, sekali | Tolak inisialisasi ulang. |
| `create_escrow(payer, agent, amount, deadline, task_hash) -> u64` | payer | `amount > 0`, `deadline > now`, `agent != payer`; transfer payer→kontrak; status `Funded`. |
| `submit_delivery(escrow_id, deliverable_hash)` | agent | Status `Funded`, `now <= deadline`; status `Delivered`. |
| `release(escrow_id)` | payer | Status `Funded`/`Delivered`; dana ke agent; status `Released`. |
| `refund(escrow_id)` | payer | Status `Funded`, `now > deadline`; dana kembali; status `Refunded`. |
| `claim(escrow_id)` | agent | Status `Delivered`, `now > delivered_at + REVIEW_WINDOW`; dana ke agent. |
| `get_escrow(escrow_id)` / `escrow_count()` / `admin()` / `token()` | siapa pun | Baca state/konfigurasi. |

`task_hash`/`deliverable_hash` adalah `BytesN<32>` (mis. SHA-256 dari JSON
task/deliverable) — isi task tetap di luar rantai. Event per transisi:
`init`, `created`, `delivered`, `released`, `refunded`.

## Build & test

```bash
rustup target add wasm32v1-none
cd contracts/agentpay-escrow
cargo test
stellar contract build   # target/wasm32v1-none/release/agentpay_escrow.wasm
```

Deploy testnet: `../scripts/deploy-testnet.sh`; bukti tx di
`../docs/TESTNET-PROOF.md`. Testnet only, belum diaudit — jangan pakai
dana asli.
