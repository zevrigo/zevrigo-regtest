# zevrigo-node-desktop

Aplikasi Zevrigo Node — mode desktop (Windows, Linux): node dan penambang berjalan di komputer ini sendiri lewat
sidecar `zevrigo-node` + `zevrigo-miner` (dijalankan oleh crate `mesin` di `../mesin`, repo ini sendiri). Dipisahkan
dari program gabungan `zevrigo-regtest/app` 30 November 2026 (Q225, lihat `../ai_advisory_hub/RENCANA_PISAH_APP_VPS.md`).

Pasangannya: `zevrigo-node-vps-remote` (repo sendiri) — mode kendali jarak jauh VPS lewat SSH, tanpa node/penambang
lokal.

## Bergantung pada
- `../zevrigo/crates/{primitives,rpc,wallet-core}` (lewat path, dari crate `mesin` di repo ini) — folder `zevrigo`
  harus berdampingan dengan repo ini (sama pola dengan `zevrigo-wallet`, `zevrigo-explorer`, dst).
- Sidecar `zevrigo-node` dan `zevrigo-miner` (biner dari repo inti, ditaruh di `src-tauri/binaries/` oleh
  workflow/skrip build — BELUM dipasang di sini, menyusul).
- **TIDAK** bergantung pada `zevrigo-regtest`: crate `mesin` disalin MANDIRI TOTAL ke `./mesin` (keputusan pencipta
  30 Nov 2026), Cargo.toml-nya tidak lagi memakai `.workspace = true` — versi dependensi ditulis eksplisit.

## Struktur
- `src-tauri/`: `perintah.rs` (16 perintah IPC), `lib.rs` (satu-satunya mode, tanpa flag Cargo `vps` lagi).
- `mesin/`: crate `zevrigo-node-mesin`, disalin dari `zevrigo-regtest/mesin`, mandiri (lihat `mesin/Cargo.toml`).
- `src/`: `components/KartuNode.tsx`, `KartuTambang.tsx`, `KartuLog.tsx`, `Kepala.tsx` — kode SAMA dengan
  `zevrigo-node-vps-remote` (disalin, bukan dibagi lewat modul bersama; duplikasi kecil, bukan masalah untuk dua
  aplikasi independen). `lib/util.ts` (BARU): utilitas kecil (galat generik, tema, bahasa) diekstrak dari `lib/vps.ts`
  program asal — repo ini tidak punya mode VPS sama sekali, jadi tidak membawa klien SSH yang tidak relevan.
- `lib/i18n.ts` disalin APA ADANYA dari program asal (termasuk namespace `vps` yang tidak dipakai di sini) — sengaja
  tidak dipecah, karena tidak ada biaya nyata (tree-shaken saat build) dan memecah 581 baris teks dua bahasa
  berisiko salah tanpa manfaat.

## Keadaan (30 November 2026)
- Struktur kode SUDAH ditulis (Quick): Cargo.toml (desktop + mesin), lib.rs, main.rs, App.tsx, tauri.conf.json,
  package.json, semua file bersama disalin dari `zevrigo-regtest/app`.
- **BELUM dijalankan/diverifikasi**: `npm install`, `cargo check`/`cargo build`, `npm run check` — Cargo.lock dan
  package-lock.json SENGAJA tidak disalin (set dependensi berubah, mesin tidak lagi lewat workspace), perlu dibuat
  ulang oleh pencipta.
- **BELUM dipasang**: sidecar binaries (`src-tauri/binaries/zevrigo-node`, `zevrigo-miner`) — perlu dibangun dari
  repo inti dan ditaruh manual, atau skrip/workflow CI diadaptasi dari pola `zevrigo-wallet`.
- **SUDAH di-push**: repo GitHub `zevrigo/zevrigo-node-desktop-regtest` sudah ada dan `main` lokal sama dengan
  `origin/main` (dua commit: struktur awal + workflow rilis desktop).
