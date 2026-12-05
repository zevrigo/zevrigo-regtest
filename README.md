# zevrigo-regtest (repo tunggal)

Repo ini adalah **repo tunggal** yang berisi enam komponen proyek Zevrigo Coin (ZVRG) terkait jaringan regtest
sebagai folder biasa di dalamnya, sehingga seluruh ekosistem regtest berada dalam satu riwayat commit dan satu
remote GitHub (keputusan pencipta, 5 Des 2026).

## Folder yang dibungkus

| Folder | Isi |
|---|---|
| `zevrigo/` | Salinan kerja crate inti (node, miner, CLI, aturan konsensus) khusus ekosistem regtest — **bukan** repo inti resmi (lihat `zevrigo/SUMBER_RESMI.md`) |
| `zevrigo-node-regtest/` | Layanan dan paket Docker jaringan demo regtest |
| `zevrigo-explorer-regtest/` | Block explorer untuk jaringan regtest |
| `zevrigo-wallet-regtest/` | Wallet desktop (Windows, Linux) dan Android untuk jaringan regtest |
| `zevrigo-node-desktop-regtest/` | Aplikasi desktop node + penambang untuk jaringan regtest |
| `zevrigo-node-vps-remote-regtest/` | Aplikasi Android untuk mengendalikan node regtest di VPS lewat SSH |

## Mengklon repo ini

```bash
git clone https://github.com/zevrigo/zevrigo-regtest.git
```

Tidak perlu `--recurse-submodules` atau `git submodule update` — seluruh folder di atas sudah ikut dalam clone biasa.

## Catatan penting

- Seluruh enam folder di atas adalah bagian dari repo tunggal ini — tidak punya riwayat commit atau remote
  GitHub sendiri-sendiri. Perubahan di folder mana pun langsung jadi bagian dari riwayat commit repo ini.
- `zevrigo/` adalah salinan kerja regtest, bukan repo inti resmi. Repo ini sepenuhnya berada di akun GitHub
  `zevrigo`, terpisah dari repo inti resmi di luar ekosistem regtest.
- Status jaringan yang dibungkus saat ini hanya **regtest**. Testnet belum dapat dijalankan oleh kode node saat ini.
- Compose memisahkan volume data peserta dan operator regtest. Jangan gunakan volume node regtest untuk jaringan lain;
  setiap jaringan harus memiliki konfigurasi dan volume data sendiri.
