# zevrigo-node-vps-remote

Aplikasi Zevrigo Node — mode VPS: mengendalikan node dan penambang yang berjalan di VPS pengguna lewat SSH (tanpa
menyimpan kunci rahasia node di HP/komputer). Dipisahkan dari program gabungan `zevrigo-regtest/app` 30 November
2026 (Q225, lihat `../ai_advisory_hub/RENCANA_PISAH_APP_VPS.md`) supaya mandiri dari jaringan apa pun (regtest,
testnet, mainnet nanti) dan dari repo `zevrigo-regtest`.

Pasangannya: `zevrigo-node-desktop` (repo sendiri) — mode node + penambang LOKAL di komputer sendiri, tanpa SSH.

## Bergantung pada
- `../zevrigo/crates/wallet-core` (lewat path) — brankas kata sandi aplikasi (Argon2id + XChaCha20-Poly1305), TANPA
  kunci rahasia node.
- **TIDAK** bergantung pada `zevrigo-regtest` atau crate `mesin` — mode VPS murni mengendalikan lewat SSH + RPC
  jarak jauh (`vps_rpc`), tidak pernah menjalankan node/miner secara lokal.

## Struktur
- `src-tauri/`: `vps/` (SSH, brankas, kendali jarak jauh), `perintah_vps.rs` (18 perintah IPC), `lib.rs` (satu-satunya
  mode, tanpa flag Cargo `vps` lagi — repo ini SELALU mode VPS).
- `src/`: `components/vps/*` (layar kata sandi, sambung, pasang, amankan, terkunci, lalu layar utama) + komponen
  BERBAGI dengan desktop (`KartuNode`, `KartuTambang`, `KartuLog`, `Kepala`, `ui.tsx`) — berfungsi sama lewat
  abstraksi `Backend` (`lib/backend.ts`): `createVpsBackend` (`lib/vps.ts`) mengimplementasikannya lewat RPC jarak
  jauh, sehingga kartu yang sama menampilkan node/miner VPS tanpa kode terpisah.
- `lib/i18n.ts` dan `lib/store.ts` disalin APA ADANYA dari program asal (termasuk namespace/bagian yang sebenarnya
  tidak dipakai di sini) — sengaja tidak dipecah, karena tidak ada biaya nyata (tree-shaken saat build) dan memecah
  581 baris teks dua bahasa berisiko salah tanpa manfaat.

## Keadaan (30 November 2026)
- Struktur kode ditulis Quick, TERVERIFIKASI build (`npm run check` + `cargo check` lolos, Q226), di-push ke
  GitHub `zevrigo/zevrigo-node-vps-remote` (commit awal, riwayat bersih, pola DEC-08).

## Rilis (konvensi baru, 30 Nov 2026 — Q225/Q226, belum ada rilis sungguhan dengan konvensi ini)
Rilis Android aplikasi ini **TIDAK punya pipeline CI** (sama seperti sebelumnya di `zevrigo-regtest/app`): dibangun
dan ditandatangani manual oleh pencipta (`npm run tauri -- android build --apk ...`, lalu `zipalign` + `apksigner`
dengan kunci rilis resmi yang sama dengan Zevrigo Wallet dan Zevrigo Explorer, sidik sertifikat di `SUMBER_RESMI.md`
repo inti), lalu tag + unggah rilis dibuat manual (skrip ditulis per-rilis dengan data nyata saat itu, pola
`ai_advisory_hub/langkah/qNNN/` di `zevrigo_lab` — BUKAN skrip generik yang disimpan di repo ini).

**Konvensi penamaan baru** (ganti dari sebelumnya, karena pindah repo):
| Hal | Lama (zevrigo-regtest/app, fitur vps) | Baru (repo ini) |
|---|---|---|
| Tag rilis | `demo-zevrigo-node-android` | `zevrigo-node-vps-remote-android` |
| Nama berkas APK | `zevrigo-node-<versi>-android.apk` | `zevrigo-node-vps-remote-<versi>-android.apk` |

Rilis lama (tag `demo-zevrigo-node-android` di `zevrigo-regtest`) DIBIARKAN sebagai arsip, tidak dihapus/dipindah.
