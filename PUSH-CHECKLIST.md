# Push + Submit Checklist — AgentPay Escrow (Stellar Hacks: Full Orbit)

Deadline: **30 Dec 2026 03:00 WIB** (29 Dec 12:00 PST). Target submit: **28 Dec 2026**.
Status paket (20 Dec 2026): repo lokal bersih dari secret, 1 commit siap push,
dokumen submission lengkap kecuali URL repo + URL video.

## 0. Audit secret (sudah dilakukan 20 Dec 2026)

- Tidak ada `.env`, file key/secret/seed, atau Stellar secret key (`S...` 56 char)
  di seluruh folder (di luar `target/` build artifact).
- `frontend/config.json` hanya berisi data publik testnet (contract ID, tx hash, RPC URL).
- Identity testnet tersimpan di luar repo (`~/.config/stellar/identity/`), tidak ikut.
- `.gitignore` sudah menutup: `target/`, `contracts/target/`, `*.wasm`, `.env*`,
  `.stellar/`, `stellar-identity/`, `*.secret`, `node_modules/`, `*.log`.
- Folder 1,9 GB hampir semuanya `contracts/target/` — tidak ter-track git, tidak ikut push.
- Ulangi cek cepat sebelum push:
  `git ls-files | grep -E 'target|node_modules|\.env'` → harus kosong.

## 1. Ratna bereskan GitHub (sendiri, jangan kirim password ke chat)

- [ ] Reset password GitHub lewat email (password lama pernah terlihat di screenshot
      15 Dec — wajib diganti, jangan dipakai lagi).
- [ ] Login berhasil, aktifkan 2FA bila belum.
- [ ] Bilang ke dinda "GitHub sudah bisa" — dinda TIDAK login sebagai Ratna;
      push dilakukan Ratna sendiri atau lewat sesi browser Ratna yang sudah login.

## 2. Buat repo publik + push

Nama repo yang disarankan: **`agentpay-escrow`** (publik, tanpa README awal /
jangan centang "Initialize with README" agar tidak konflik).

Di github.com → New repository → nama `agentpay-escrow` → Public → Create.
Lalu dari folder ini:

```bash
cd ~/workspace/hackathon/stellar-hacks-full-orbit
git remote add origin https://github.com/<USERNAME>/agentpay-escrow.git
git branch -M main
git push -u origin main
```

Verifikasi: buka URL repo di browser incognito — README tampil, contract ID
`CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D` terlihat,
tidak ada folder `target/`.

## 3. Video demo (±2 menit) — hanya Ratna yang bisa

- [ ] Rekam mengikuti `docs/DEMO-SCRIPT.md` (UI lokal + klik link explorer testnet).
- [ ] Jangan tampilkan secret key / seed phrase di rekaman (demo tidak butuh wallet).
- [ ] Upload (YouTube unlisted / Loom), simpan URL-nya.

## 4. Submit DoraHacks — copy-paste dari docs/SUBMISSION-DRAFT.md

Halaman: https://dorahacks.io/hackathon/stellar-hacks-full-orbit
Semua field sudah terisi di `docs/SUBMISSION-DRAFT.md`, tinggal ganti 2 baris:

- Repository: URL repo publik dari langkah 2.
- Demo video: URL video dari langkah 3.

Nilai kunci (sudah ada di draft, untuk cek cepat):

- Project name: **AgentPay Escrow**
- Tagline: Pay AI agents for finished work: funds unlock on delivery, refund on
  deadline — no trust, no intermediary, settled on Stellar.
- Contract (Stellar Testnet): `CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D`
- Explorer: https://stellar.expert/explorer/testnet/contract/CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D
- Create escrow tx: `ba19e6be4b88ae565ee753600770a73925935638cd6193d7558d3cec44bb1ac9`
- Submit delivery tx: `713e15182d35a732a624077afdd2fc8786648f854ab7d9b344af090dea965723`
- Release tx: `397d7e734eb8cf1561dfdacc5e36a5c5d9c5886700ae3da7546ed1391d70456d`
- Refund tx: `0e04ec4fc4ad8b4a983c554e633c747d7263d0cd8488728fdf2dcd5942c892da`
- Live demo: run locally — `cd frontend && python3 -m http.server 8000`
- Kejujuran status (sudah tertulis di draft): frontend demo-mode lokal,
  `claim` unit-tested saja, testnet only, not audited.

## 5. Sebelum klik submit

- [ ] Baca ulang halaman rules resmi: eligibility, verifikasi pemenang
      (ID/selfie, formulir pajak, payee) — siapkan bila diminta.
- [ ] Klik semua link explorer dari draft, pastikan terbuka.
- [ ] Clone repo publik ke folder kosong, jalankan demo UI sekali (clean-clone test).
- [ ] Submit sebelum 28 Dec 2026; screenshot bukti submit simpan.
