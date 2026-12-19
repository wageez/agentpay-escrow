# AgentPay Escrow — Frontend

Frontend statis (HTML/CSS/JS vanilla, tanpa build step) untuk escrow pembayaran
AI agent di Stellar Soroban. Jalan dalam **mode demo** tanpa wallet; siap
disambung ke kontrak testnet lewat `config.json`.

## Jalankan

```bash
cd frontend
python3 -m http.server 8000
# buka http://localhost:8000
```

## File

| File | Isi |
|---|---|
| `index.html` | Satu halaman app: buat escrow, daftar escrow, panel bukti testnet |
| `style.css` | Styling (responsif, tema gelap) |
| `app.js` | Logika demo: state `localStorage`, hash SHA-256 task, release/refund, baca `config.json` |
| `config.json` | Konfigurasi testnet — **diisi koordinator setelah deploy** |

## Mode demo

- Banner UI jelas: “Demo mode — testnet contract di config.json”.
- Siklus penuh disimulasikan lokal: buat escrow (agent, amount XLM, deadline,
  deskripsi task + hash otomatis) → status `Funded` → **Release** ke agent atau
  **Refund** ke payer. Deadline lewat ditandai ⚠️ dan refund disorot.
- State tersimpan di `localStorage` (`agentpay-escrows-v1`); tombol
  **↺ Reset demo** memuat ulang 2 escrow contoh.
- Tidak memakai dana/wallet siapa pun; “demo tx” bukan tx on-chain.

## Sambungkan kontrak testnet

Edit `config.json` setelah kontrak ter-deploy:

```json
{
  "contractId": "C…",
  "network": "Stellar Testnet",
  "networkPassphrase": "Test SDF Network ; September 2015",
  "rpcUrl": "https://soroban-testnet.stellar.org",
  "explorerUrl": "https://stellar.expert/explorer/testnet",
  "deployTxHash": "…",
  "sampleTxHashes": ["…", "…"]
}
```

Panel **Bukti testnet** otomatis menampilkan contract ID + tautan explorer/tx.
Selama `contractId` kosong, panel menampilkan “belum terhubung”.

Langkah integrasi berikutnya (di luar demo): ganti fungsi lokal
`createEscrow`/`settle` di `app.js` dengan pemanggilan Soroban via `rpcUrl`
+ penandatanganan wallet (mis. Freighter), memakai `contractId` dari config.
Bentuk data escrow (`id, agent, amount, deadline, task, taskHash, status`)
dipertahankan sama dengan interface kontrak.
