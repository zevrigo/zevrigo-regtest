# zevrigo-regtest (repo pembungkus)

Repo ini adalah **repo induk** yang membungkus enam repo proyek Zevrigo Coin (ZVRG) terkait jaringan regtest
sebagai **git submodule**, agar keenamnya bisa diklon dan ditarik bersama sebagai satu kesatuan, sambil tiap
repo tetap punya riwayat commit dan remote GitHub sendiri (keputusan pencipta, 5 Des 2026).

File ini bukan isi salah satu dari enam repo di bawah — ia hanya mendaftarkan dan menjelaskan hubungan antar
repo tersebut.

## Submodule yang dibungkus

| Folder | Repo GitHub | Isi |
|---|---|---|
| `zevrigo/` | [badakbesi/regtest](https://github.com/badakbesi/regtest) | Salinan kerja crate inti (node, miner, CLI, aturan konsensus) khusus riset regtest — **bukan** repo inti resmi (lihat `zevrigo/SUMBER_RESMI.md`) |
| `zevrigo-node-regtest/` | [badakbesi/zevrigo-regtest](https://github.com/badakbesi/zevrigo-regtest) | Layanan dan paket Docker jaringan demo regtest |
| `zevrigo-explorer-regtest/` | [badakbesi/zevrigo-explorer-regtest](https://github.com/badakbesi/zevrigo-explorer-regtest) | Block explorer untuk jaringan regtest |
| `zevrigo-wallet-regtest/` | [badakbesi/zevrigo-wallet-regtest](https://github.com/badakbesi/zevrigo-wallet-regtest) | Wallet desktop (Windows, Linux) dan Android untuk jaringan regtest |
| `zevrigo-node-desktop-regtest/` | [badakbesi/zevrigo-node-desktop-regtest](https://github.com/badakbesi/zevrigo-node-desktop-regtest) | Aplikasi desktop node + penambang untuk jaringan regtest |
| `zevrigo-node-vps-remote-regtest/` | [badakbesi/zevrigo-node-vps-remote-regtest](https://github.com/badakbesi/zevrigo-node-vps-remote-regtest) | Aplikasi Android untuk mengendalikan node regtest di VPS lewat SSH |

## Mengklon repo ini beserta seluruh submodule

```bash
git clone --recurse-submodules https://github.com/zevrigo/zevrigo-regtest.git
```

Atau jika sudah diklon tanpa `--recurse-submodules`:

```bash
git submodule update --init --recursive
```

## Memperbarui submodule

Repo ini mengunci commit masing-masing submodule agar versi komponen yang diuji tetap sama. Jangan memperbarui satu
submodule secara terpisah untuk deployment; setelah perubahan kode, uji komponen yang terdampak lalu commit pointer
submodule baru di repo pembungkus ini.

```bash
git submodule update --init --recursive
git submodule status --recursive
```

Setiap submodule tetap berjalan sebagai repo git normal di dalam folder masing-masing — `git log`, `git branch`,
`git push`, dsb. dijalankan di dalam folder submodule itu sendiri, bukan dari repo pembungkus ini.

## Catatan penting

- Repo pembungkus ini **tidak menggantikan** riwayat atau remote dari keenam repo di dalamnya — ia hanya mencatat
  commit mana dari masing-masing yang sedang dipakai bersama.
- `zevrigo/` adalah salinan kerja regtest, bukan repo inti resmi. Keenam remote submodule saat ini masih berada di akun
  `badakbesi`; repo pembungkus ini berada di akun `zevrigo`.
- Status jaringan yang dibungkus saat ini hanya **regtest**. Testnet belum dapat dijalankan oleh kode node saat ini.
- Compose memisahkan volume data peserta dan operator regtest. Jangan gunakan volume node regtest untuk jaringan lain;
  setiap jaringan harus memiliki konfigurasi dan volume data sendiri.
