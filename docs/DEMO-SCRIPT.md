# Skrip Demo Video — AgentPay Escrow (±2 menit)

Persiapan: `cd frontend && python3 -m http.server 8000`, buka
`http://localhost:8000`, klik **↺ Reset demo** sekali, rekam layar 1080p.
Siapkan alamat agent contoh (boleh salin dari escrow contoh di daftar).

| Waktu | Di layar | Narasi |
|---|---|---|
| 0:00–0:20 | Halaman utama, banner demo + 3 langkah | “Ini AgentPay Escrow. Masalahnya: membayar AI agent itu serba salah — bayar di muka takut agent kabur, bayar belakangan agent takut tidak dibayar. Solusinya escrow di Stellar Soroban: dana dikunci smart contract, cair hanya saat task selesai.” |
| 0:20–0:45 | Isi formulir: alamat agent, 25 XLM, deadline besok, deskripsi task; tunjuk task hash berubah saat mengetik | “Payer membuat escrow: alamat agent, jumlah, deadline, dan deskripsi task. Hash SHA-256 task tercatat otomatis sebagai bukti kesepakatan — isi task tidak perlu dibuka ke publik.” |
| 0:45–1:00 | Klik **Kunci dana di escrow**, escrow baru muncul status `Funded`, statistik “Terkunci” naik | “Dana terkunci. Di kontrak Soroban ini deposit payer; di demo ini state lokal, ditandai jelas banner Demo mode.” |
| 1:00–1:25 | Klik **Release ke agent** pada escrow tadi; status jadi `Released`, statistik berubah | “Agent selesai, payer puas, klik Release — dana cair ke agent. Selesai tanpa perantara, biaya Stellar nyaris nol dan final dalam hitungan detik.” |
| 1:25–1:45 | Tunjuk escrow contoh / buat escrow deadline lewat, klik **Refund ke payer** | “Kalau agent gagal atau deadline lewat, payer klik Refund dan dana kembali. Dua jalan keluar, tidak ada dana yang menggantung selamanya.” |
| 1:45–2:00 | Scroll ke panel **Bukti testnet**; klik tautan contract/tx bila sudah terisi | “Kontraknya di Stellar Testnet — ini contract ID dan transaksinya di explorer, bisa diverifikasi siapa pun. AgentPay Escrow: bayar agent tanpa saling percaya. Terima kasih.” |

Catatan:
- Bila `config.json` belum terisi saat rekaman, panel menampilkan “belum
  terhubung” — narasi 1:45 diganti: “Kontrak testnet disambungkan lewat satu
  file config; panel bukti ini otomatis menampilkan contract ID dan tx-nya.”
  Lebih baik rekam setelah deploy agar tautan explorer bisa diklik.
- Jangan tampilkan secret key / seed phrase di rekaman. Demo tidak butuh wallet.
- Cadangan bila live demo macet: klik **↺ Reset demo**, ulangi dari 0:20.
