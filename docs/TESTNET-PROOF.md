# Bukti testnet — AgentPay Escrow

Deploy & siklus penuh di **Stellar testnet** pada 19 Des 2026 (AI-2
kontrak/backend). Semua dana XLM testnet dari Friendbot; tidak ada dana
mainnet dan tidak ada wallet pribadi yang dipakai. Identity testnet
(`agentpay-payer`, `agentpay-agent`) tersimpan lokal di luar repo
(`~/.config/stellar/identity/`, mode 600) — secret tidak dicatat di sini.

## Kontrak

| Hal | Nilai |
|---|---|
| Contract ID | `CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D` |
| Explorer | https://stellar.expert/explorer/testnet/contract/CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D |
| Wasm hash | `f3abeae8f26b44c7dfc152752a9d6d22eb3c2fc27a0e1a33db69085c64425f87` (9.543 byte) |
| Token | XLM SAC testnet `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| Payer/admin | `GAKFBZGZ2UOAS2HIAQZWOSYPKWICWRNT7DGC2I57JKJUTKA4OUKU54DB` |
| Agent | `GCZGK3FNCWX3JC3MONVFZDSQJRGXHRISPM2SHSRMFZ7X63Z33SKBJ7LL` |
| Toolchain | stellar CLI 30.1.0, soroban-sdk 30.1.0, target `wasm32v1-none` |

## Transaksi

| Langkah | Tx hash |
|---|---|
| Friendbot payer | `0ff05fc9616bdc0144f6acab0ea2c648f857f003f22b33af669f3c8644e18105` |
| Friendbot agent | `97149fc93d565b8acc18a59ff044ef1b83bcec5cea1c639be2a124762b1e0fb8` |
| Upload wasm | `27dc4da0a7b8b53ca2ca8720dd177fde21e53d9283ad60469b934446d13f3248` |
| Deploy kontrak | `bc5bfbb6f5698185e735fcd09d3fac7526ab20fe6e1ad1f0d379f8a821a01a88` |
| `initialize(admin, XLM SAC)` | `bb62bbb1ddd77c12a86d0e412bb407bc1c354a601242f9cb1b755808dfdebdb1` |
| `create_escrow` #1 — 1 XLM, deadline +24 jam, task_hash `545d5bfe…e68c` | `ba19e6be4b88ae565ee753600770a73925935638cd6193d7558d3cec44bb1ac9` |
| `submit_delivery` #1 (agent) — deliverable_hash `4f198092…f590` | `713e15182d35a732a624077afdd2fc8786648f854ab7d9b344af090dea965723` |
| `release` #1 (payer) — 1 XLM ke agent | `397d7e734eb8cf1561dfdacc5e36a5c5d9c5886700ae3da7546ed1391d70456d` |
| `create_escrow` #2 — 0,5 XLM, deadline +75 detik, tanpa delivery | `a9f0885c0ec91abf7cc437daa3798d317ffbdfb013c6faf2fd9dacb45c3493a7` |
| `refund` #2 (payer, setelah deadline) — 0,5 XLM kembali | `0e04ec4fc4ad8b4a983c554e633c747d7263d0cd8488728fdf2dcd5942c892da` |

Explorer per tx: `https://stellar.expert/explorer/testnet/tx/<hash>`.

## Verifikasi state akhir

- `get_escrow(1)` → status `2` (Released), amount `10000000` (1 XLM),
  deliverable_hash tercatat, `delivered_at` terisi.
- `get_escrow(2)` → status `3` (Refunded), amount `5000000` (0,5 XLM),
  deliverable_hash `null`.
- `escrow_count()` → `2`.
- Saldo Horizon setelah siklus: payer `9994.2465580` XLM testnet
  (10.000 − 1 release − fee/rent deploy & invoke), agent
  `10000.9972547` XLM testnet (10.000 + 1 release − fee submit_delivery).
- `claim` tidak dijalankan on-chain karena review window 1 jam; jalur itu
  teruji di unit test lokal (`claim_only_after_review_window`).

## Test lokal

`cargo test` di `contracts/agentpay-escrow`: **5 passed, 0 failed** —
create+delivery+release, release tanpa auth payer gagal, refund hanya
setelah deadline tanpa delivery, claim hanya setelah review window,
penolakan input invalid/re-initialize.

## Catatan jaringan (proxy-only)

Stellar CLI tidak memakai env proxy di server ini (`client error
(Connect)`), dan respons `simulateTransaction` besar terpotong bila
diteruskan via urllib (`IncompleteRead`). Solusi yang dipakai:
`scripts/rpc-relay.py` — relay JSON-RPC lokal `127.0.0.1:8799` yang
meneruskan ke `https://soroban-testnet.stellar.org` via curl (menghormati
proxy), lalu CLI diarahkan dengan `--rpc-url http://127.0.0.1:8799
--network-passphrase 'Test SDF Network ; September 2015'`. Friendbot juga
dipanggil via curl karena `--fund` CLI gagal di lingkungan ini. Di mesin
normal tanpa proxy, `scripts/deploy-testnet.sh` jalan langsung dengan
`--network testnet`.
