# langkah/ (khusus ekosistem zevrigo-regtest)

Folder ini adalah susunan kerja langkah (step) **khusus untuk ekosistem `zevrigo-regtest`** — terpisah dari
`ai_advisory_hub/langkah/qNNN/` yang dipakai bersama lintas-jaringan/proyek.

Alasan pemisahan: sesuai `EKOSISTEM_MANDIRI.md` (keputusan pencipta 5 Des 2026), ekosistem regtest ini harus
mandiri dan tidak bercampur dengan hal di luar foldernya — termasuk catatan kerja. Langkah yang murni menyentuh
isi ekosistem ini (keenam repo submodule: `zevrigo`, `zevrigo-node-regtest`, `zevrigo-explorer-regtest`,
`zevrigo-wallet-regtest`, `zevrigo-node-desktop-regtest`, `zevrigo-node-vps-remote-regtest`) dicatat di sini,
bukan di `ai_advisory_hub/`.

## Pola penamaan

Sama dengan pola `qNNN` di `ai_advisory_hub/langkah/`, tapi bernomor terpisah dan diberi awalan `r` supaya tidak
tertukar dengan nomor langkah umum:

```
langkah/rNNN/rNNN.md   — isi langkah: konteks, izin & larangan, perkiraan waktu, cara jalan, format laporan
langkah/rNNN/*.sh       — skrip yang dijalankan langkah tersebut (bila ada)
langkah/rNNN/rNNN_hasil.log — log hasil (bila ada)
```

Format tiap `rNNN.md` mengikuti pola yang sudah baku di `ai_advisory_hub/langkah/qNNN/qNNN.md`: bagian
"Izin dan larangan", perkiraan waktu, cara jalankan, dan format laporan.

## Belum ada langkah tercatat di sini

Folder ini baru dibuat 5 Des 2026 — langkah-langkah sebelumnya terkait regtest (Q253, Q260–Q272, dst.) masih
tercatat di `../ai_advisory_hub/langkah/` karena dibuat sebelum pemisahan ini. Tidak dipindah mundur; penomoran
`rNNN` di sini mulai dari r001 untuk langkah baru sejak sekarang.

Lihat juga `../EKOSISTEM_MANDIRI.md` (aturan isolasi) dan `../README.md` (daftar submodule).
