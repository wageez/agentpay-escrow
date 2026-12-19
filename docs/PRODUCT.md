# PRODUCT.md — AgentPay Escrow

Hackathon: **Stellar Hacks: Full Orbit** (DoraHacks) · Dokumen internal AI-1
(ide+produk), 19 Des 2026. Kontrak & frontend dibangun AI lain paralel —
frontend statis sudah ada di `../frontend/` dengan nama yang sama, dokumen
ini mengunci scope agar ketiganya konsisten.

---

## 1. Rules terverifikasi (fetch teks, 19 Des 2026)

Sumber: halaman resmi DoraHacks
`https://dorahacks.io/hackathon/stellar-hacks-full-orbit` (crawl 14 Des 2026),
tab Ideas resmi `.../ideas` (crawl 16 Des 2026), dan
`https://www.hackathonradar.com/database/hackathon/stellar-hacks-full-orbit-2026`
(crawl 19 Des 2026, isinya menyalin halaman resmi). Halaman resmi `/rules`
gagal di-fetch (HTTP 405 dari fetcher teks) — detail eligibility di bawah
yang bertanda † berasal dari ringkasan sekunder
(devgrantsdaily.com, crawl 19 Des 2026) dan **wajib dicek ulang ke `/rules`
resmi sebelum submit**, terutama soal verifikasi pemenang.

| Hal | Ketentuan |
|---|---|
| Tema | Bebas, tanpa tema/tech wajib. Apa pun di Stellar: payments, DeFi, agent, game, dev tooling. Ide resmi hanya prompt, bukan syarat. |
| Submission dibuka | 14 Des 2026 08:00 (timeline DoraHacks UTC-8) |
| **Deadline** | **29 Des 2026 12:00 PST (UTC-8) = 29 Des 2026 20:00 UTC = 30 Des 2026 03:00 WIB.** Target internal: submit ≤ 28 Des, jangan mepet. |
| Syarat 1 | Repo open-source publik (GitHub/GitLab/Bitbucket), source lengkap + README jelas: apa, untuk siapa, cara run. Yang belum selesai/mock harus dinyatakan jujur. |
| Syarat 2 | Jalan di Stellar **testnet atau mainnet** (pilihan kita: testnet, tanpa dana mainnet). Sertakan **contract ID atau beberapa tx hash** untuk verifikasi juri. |
| Syarat 3 | Instruksi run jelas: setup, env var (tanpa secret), satu perintah start demo di README/AGENTS.md. Live link juga diterima. |
| Demo video | Opsional (tetap kita buat ±2 menit — membantu skor Working). |
| Judging /100 | **Working product 30** (build, run, sesuai README) · **Innovation 25** (baru untuk Stellar / twist nyata) · **Market fit 25** (untuk siapa, mau dipakai?) · **Code quality 20** (developer lain percaya & bisa lanjutkan). Hanya kerja selama hackathon yang dinilai; yang tak bisa dikonfirmasi juri = dianggap tidak ada; seri dimenangkan skor Working lebih tinggi; gaming = diskualifikasi. |
| Hadiah | Pool $10.000, top 10, dibayar dalam **XLM**: 1st $3.000 · 2nd $2.000 · 3rd $1.250 · 4th $1.000 · 5th $750 · 6th–10th $400 masing-masing. |
| Eligibility † | Satu hadiah per proyek; XLM di kurs pasar hari pembayaran; bila <10 proyek eligible, sisa hadiah tidak diberikan; peserta memegang kepemilikan proyek & memilih lisensinya sendiri. |
| Verifikasi pemenang † | Payee tiap proyek menang melewati cek ID + selfie via Didit dan mengirim formulir pajak W-9/W-8BEN dalam 14 hari. **Siapkan dari sekarang siapa payee-nya** — jangan sampai hadiah hangus karena ini. |
| Support | Telegram Stellar Hacks & Discord Stellar Dev (tautan di halaman resmi). Tim tidak pernah DM duluan minta key/seed/pembayaran. |

Catatan kompetitif dari tab Ideas resmi: yang "sudah banyak dibangun" tahun
ini antara lain shielded pool/mixer, **x402 paywall, agent registry &
marketplace**, ZK KYC gate, proof-of-reserves, clone Battleship/poker.
Originalitas dinilai terhadap yang sudah ada. Riset 19 Des juga menemukan
proyek escrow/refund x402 yang sudah matang di ekosistem (mis. Accensa,
Pactwright) — karena itu positioning kita **bukan** "escrow untuk agent
membeli API", melainkan kebalikannya (lihat §3).

## 2. Tiga kandidat & keputusan

Skor = estimasi realistis kita (bukan janji), skala judging resmi.

### A. AgentPay Escrow — bayar AI agent untuk task selesai ✅ DIPILIH
Payer mengunci dana di kontrak Soroban dengan hash task + deadline; agent
submit hash deliverable; payer release, atau dana refund setelah deadline,
atau agent claim bila payer diam melewati review window.
- Working: kontrak 1 file, state machine 4 status, token SEP-41/SAC —
  sangat bisa selesai + terverifikasi testnet <10 hari. **Estimasi 24–27/30.**
- Innovation: escrow itu dikenal, twist-nya arah pembayaran (agent sebagai
  *pekerja* yang dibayar per task, bukan pembeli API x402) + komitmen hash
  task/deliverable + perlindungan dua arah (refund payer & claim agent).
  **Estimasi 15–19/25.**
- Market: siapa pun yang menyewa agent/freelancer remote; cerita 1 kalimat.
  **Estimasi 16–20/25.**
- Code: kecil, teruji, mudah diaudit juri. **Estimasi 15–18/20.**
- Total estimasi: **70–84/100** — realistis membidik 6th–10th ($400),
  stretch 4th–5th. Bukan favorit juara; jujur soal itu.

### B. Agent wallet x402 dengan limit (daily cap + merchant allowlist)
Sesuai prompt "medium" resmi, tapi kategori paling jenuh: x402 paywall &
agent registry/marketplace disebut resmi "already built (a lot)", dan riset
menemukan implementasi policy-vault serupa yang sudah live testnet.
Smart-account auth (`__check_auth`) juga risiko teknis terbesar <10 hari.
Estimasi total 58–72, dengan risiko Working jeblok bila auth macet.

### C. Blend yield router / liquidation guard
Menghubungkan stablecoin idle ke Blend v2.1 menarik secara tema, tapi
integrasi pool + oracle + posisi di testnet adalah dependensi eksternal
terbesar; kegagalan satu integrasi = demo mock, dan juri menghukum yang
tak terkonfirmasi. Estimasi total 50–70, varians tertinggi.

**Keputusan: A.** Working adalah bobot terbesar (30) dan penentu seri;
A satu-satunya kandidat yang hampir pasti jalan end-to-end di testnet
dengan bukti tx, sambil tetap menyentuh konteks 2026 (agent payments,
stablecoin-ready, delegasi terbatas) tanpa dana mainnet. Blend & x402
masuk roadmap, bukan MVP — mengklaimnya sekarang justru menurunkan skor.

## 3. Produk

- **Nama:** AgentPay Escrow
- **Tagline:** *Pay AI agents for finished work — funds unlock on delivery,
  refund on deadline. No trust, no intermediary.*
- **Masalah:** Membayar agent (atau freelancer remote) itu serba salah:
  bayar di muka, payer takut agent kabur/tidak deliver; bayar belakangan,
  agent takut tidak dibayar. x402 menyelesaikan agent *membeli* API;
  belum ada pola sederhana untuk agent *dibayar* per task dengan bukti.
- **Audiens utama:** individu/tim kecil yang menyewa AI agent atau
  freelancer untuk task diskrit (riset, coding, konten, data) dan ingin
  pembayaran stablecoin/XLM tanpa perantara. Audiens sekunder: builder
  agent yang ingin dibayar tanpa reputasi platform.
- **Cara kerja (happy path):**
  1. Payer buat escrow: alamat agent, jumlah, deadline, deskripsi task.
     UI menghitung SHA-256 task; hanya hash yang on-chain (isi task privat).
  2. Dana terkunci di kontrak (status `Funded`).
  3. Agent menyelesaikan task di luar chain, submit hash deliverable
     (status `Delivered`) sebelum deadline.
  4. Payer puas → `Release`: dana cair ke agent (status `Released`).
  5. Jalan keluar lain: deadline lewat tanpa delivery → payer `Refund`
     (`Refunded`); payer diam melewati review window setelah delivery →
     agent `Claim` (`Released`). Tidak ada dana menggantung selamanya,
     dan tidak ada pihak yang bisa mengambil dana sepihak di luar aturan.

## 4. Arsitektur

```
[Frontend statis vanilla] --(config.json: contractId, RPC, explorer)-->
        |  mode demo lokal (localStorage) ATAU Soroban RPC testnet
        v
[Kontrak Soroban: escrow] --transfer--> [Token SEP-41 / SAC]
        |                                 default: XLM SAC testnet
        +-- events: created/delivered/released/refunded
```

- **Kontrak:** satu kontrak Soroban (Rust), satu token per deployment,
  dikonfigurasi saat `initialize`. Default demo **XLM SAC testnet**
  (tanpa trustline, Friendbot cukup — friksi juri paling kecil).
  Token-agnostic SEP-41: deployment USDC testnet tinggal ganti token
  address (Circle testnet USDC SAC yang ditemukan riset:
  `CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA` — **verifikasi
  ulang sebelum dipakai**, jangan hardcode dari dokumen ini).
- **Frontend:** statis tanpa build step (`frontend/index.html|style.css|app.js`),
  jalan dengan `python3 -m http.server 8000`. Sudah ada; perlu tambahan
  kecil untuk `submit_delivery`/`claim` (lihat §5).
- **Tanpa backend, tanpa dana mainnet, tanpa secret di repo.**

## 5. Scope MVP persis (kontrak kerja AI kontrak & frontend)

### Kontrak — fungsi wajib
| Fungsi | Siapa | Aturan |
|---|---|---|
| `initialize(admin, token)` | deployer, sekali | Simpan admin & token; tolak inisialisasi ulang. Admin **tidak** bisa memindahkan dana escrow. |
| `create_escrow(payer, agent, amount, deadline, task_hash) -> id` | payer (`require_auth`) | `amount > 0`, `deadline > now`, `agent != payer`; transfer `amount` payer→kontrak; status `Funded`; emit event. |
| `submit_delivery(id, deliverable_hash)` | agent saja | Hanya status `Funded` dan `now <= deadline`; simpan hash + waktu delivery; status `Delivered`. |
| `release(id)` | payer saja | Status `Funded` atau `Delivered`; transfer kontrak→agent; status `Released`. |
| `refund(id)` | payer saja | Hanya status `Funded` dan `now > deadline`; transfer kontrak→payer; status `Refunded`. |
| `claim(id)` | agent saja | Hanya status `Delivered` dan `now > delivered_at + REVIEW_WINDOW`; transfer kontrak→agent; status `Released`. `REVIEW_WINDOW` konstanta terdokumentasi (demo: pendek, mis. 1 jam; produksi: hari). |
| `get_escrow(id) -> Escrow` | siapa pun | Baca state lengkap untuk UI/juri. |
| `escrow_count() -> u64` | siapa pun | Jumlah escrow, untuk listing. |

Wajib juga: error enum jelas (bukan panic generik), event per transisi,
`extend_ttl` pada storage escrow, unit test untuk tiap transisi sah +
penolakan (release oleh bukan payer, refund sebelum deadline, claim
sebelum review window, double-settle, amount 0). Di luar scope MVP:
dispute arbiter, partial release/milestone, fee platform, multi-token
per escrow, upgrade path. Sebut sebagai roadmap, jangan dibangun diam-diam.

### Frontend — halaman/elemen wajib (satu halaman)
1. Banner mode yang jujur: demo lokal vs testnet terhubung.
2. Form buat escrow: alamat agent, jumlah, deadline, deskripsi task +
   hash SHA-256 tampil real-time.
3. Daftar escrow: id, agent, jumlah, deadline, status, task hash;
   tombol kontekstual per status: **Release** (payer), **Refund**
   (deadline lewat), **Submit delivery hash** (agent), **Claim**
   (review window lewat). Dua tombol terakhir = tambahan dari frontend
   saat ini.
4. Statistik ringkas: total terkunci / released / refunded.
5. Panel **Bukti testnet**: contract ID + tautan explorer + tx hash contoh
   dari `config.json`; bila kosong tampil "belum terhubung", bukan tautan palsu.
6. Tombol reset demo; state demo di `localStorage`, diberi label demo.

### Bukti testnet wajib sebelum submit
Contract ID ter-deploy + minimal 3 tx hash nyata: create, release, refund
(claim bila sempat). Isi ke `frontend/config.json`, README, dan submission.
Tanpa ini skor Working runtuh — ini deliverable terpenting setelah kode.

## 6. Bagian mock — jujur (tulis juga di README & submission)

- Frontend saat ini **mode demo lokal**: state `localStorage`, "demo tx"
  bukan tx on-chain, tanpa wallet. Integrasi wallet (Freighter) + panggilan
  Soroban langsung dari browser adalah langkah berikutnya; bukti on-chain
  MVP berasal dari deploy + tx testnet via CLI/script, ditautkan di panel
  bukti. Jangan pernah menampilkan demo sebagai on-chain.
- Deliverable & task asli hidup di luar chain; on-chain hanya hash-nya.
  Kualitas hasil tidak dinilai kontrak — payer yang menilai sebelum release.
- Tidak ada arbiter/dispute: bila payer menolak release padahal delivery
  bagus, perlindungan agent hanya `claim` setelah review window.
- Belum diaudit, testnet only, jangan pakai dana asli.
- Blend yield, pembayaran x402, smart account/passkey: **roadmap**, bukan
  fitur MVP. Tidak diklaim di submission.

## 7. Rencana demo 2 menit

Skrip rinci sudah ada di `DEMO-SCRIPT.md` (selaras dengan produk ini).
Ringkasnya: 0:00 masalah dua arah → 0:20 buat escrow + task hash →
0:45 dana terkunci → 1:00 release ke agent → 1:25 refund saat deadline
lewat → 1:45 panel bukti testnet, klik contract/tx di explorer.
Syarat: rekam **setelah** deploy agar tautan explorer nyata; siapkan
escrow contoh deadline lewat agar refund bisa ditunjukkan tanpa menunggu.

## 8. Risiko & mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Kategori escrow/agent ramai; inovasi dinilai "sudah ada" | Innovation & Market tertekan | Positioning agent-sebagai-pekerja + hash commitment + claim dua arah; akui pendahulu di README, jelaskan bedanya 3 baris. |
| Deploy/tx testnet gagal atau terlambat | Working (30) runtuh | Deploy kontrak minimal lebih dulu, fitur menyusul; bukti 3 tx adalah milestone pertama, bukan terakhir. |
| Frontend demo disangka on-chain oleh juri | Kepercayaan & Code quality | Banner demo + panel bukti terpisah; bahasa jujur di README/submission (§6). |
| Friksi token USDC testnet (trustline/faucet) untuk juri | Demo tidak bisa dicoba | Default XLM SAC + Friendbot; USDC hanya opsi konfigurasi terdokumentasi. |
| Detail `/rules` resmi berbeda dari ringkasan sekunder † | Eligibility/verifikasi pemenang | Cek ulang `/rules` sebelum submit; siapkan payee untuk Didit + W-8BEN/W-9. |
| Deadline terlewat karena zona waktu | Diskualifikasi | Deadline 30 Des 03:00 WIB; target submit internal 28 Des. |
| Secret key bocor di repo/video | Keamanan & diskualifikasi moral | Hanya key testnet sekali pakai di luar repo; cek video sebelum unggah. |

## 9. Roadmap pasca-hackathon (untuk submission, 3 baris saja)

Milestone/partial release · arbiter dispute opsional · integrasi wallet
penuh + USDC/EURC · agent dibayar otomatis via x402 untuk task mikro ·
dana idle escrow jangka panjang diarahkan ke Blend (opt-in, risiko
dijelaskan) · smart account/passkey untuk payer non-crypto.
