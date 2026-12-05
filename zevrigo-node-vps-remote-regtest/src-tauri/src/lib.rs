//! Zevrigo Node — mode VPS (dipisahkan dari zevrigo-regtest/app 30 Nov 2026, Q225, RENCANA_PISAH_APP_VPS.md): node
//! dan penambang berjalan di VPS pengguna, dikendalikan lewat SSH (modul `vps`, perintah IPC di `perintah_vps`).
//! Kunci SSH dan token pengendali disimpan di brankas kata sandi aplikasi. Titik masuk Android adalah [`run`]
//! (atribut `tauri::mobile_entry_point`); juga bisa dibangun untuk desktop (uji tanpa HP, pola asal DEC-46, Q199a/b).
//!
//! Berbeda dari program asal: di sini mode VPS adalah SATU-SATUNYA mode (bukan lagi di belakang fitur Cargo `vps`),
//! karena repo ini sendiri sudah didedikasikan untuk itu — lihat zevrigo-node-desktop untuk mode desktop (node dan
//! penambang di komputer sendiri, lewat crate `zevrigo-node-mesin`).

#![forbid(unsafe_code)]

mod perintah_vps;
/// Klien VPS (SSH, brankas, kendali jarak jauh) — DEC-46, Q199a, Q199b.
pub mod vps;

use std::sync::Arc;

use tauri::Manager as _;

/// Menjalankan aplikasi mode VPS. Node dan penambang berjalan di VPS pengguna; aplikasi hanya mengendalikannya lewat
/// SSH ([`vps::Layanan`]). Brankas di folder data aplikasi (`vps-brankas.json`), atau di `ZVRG_VPS_BRANKAS` bila
/// diatur (uji). Menutup aplikasi tidak menghentikan node.
///
/// # Errors
///
/// [`tauri::Error`] jika folder data aplikasi tidak ditemukan atau jendela dan WebView gagal dibuat.
pub fn try_run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        // Tautan dibuka hanya lewat perintah Rust `buka_tautan` (daftar tautan resmi); skrip tautan JS plugin
        // dimatikan dan tanpa capabilities antarmuka tidak bisa memanggil perintah plugin sendiri.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            let berkas = match std::env::var_os("ZVRG_VPS_BRANKAS") {
                Some(berkas) => std::path::PathBuf::from(berkas),
                None => app.path().app_data_dir()?.join(vps::BERKAS_BRANKAS),
            };
            app.manage(Arc::new(vps::Layanan::baru(berkas)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            perintah_vps::mode_aplikasi,
            perintah_vps::vps_keadaan,
            perintah_vps::vps_buat_sandi,
            perintah_vps::vps_batal,
            perintah_vps::vps_sambung,
            perintah_vps::vps_pasang,
            perintah_vps::vps_amankan,
            perintah_vps::vps_lewati_amankan,
            perintah_vps::vps_buka,
            perintah_vps::vps_kunci,
            perintah_vps::vps_rpc,
            perintah_vps::vps_status,
            perintah_vps::vps_kendali,
            perintah_vps::vps_ganti_token,
            perintah_vps::vps_ekspor,
            perintah_vps::vps_impor,
            perintah_vps::vps_lupakan,
            perintah_vps::vps_cabut_akses,
            perintah_vps::vps_copot,
            perintah_vps::buka_tautan,
        ])
        .run(tauri::generate_context!())
}

/// Titik masuk aplikasi Android (dan pemanggilan dari desktop tanpa kode keluar): galat dicatat ke stderr (logcat di
/// Android). Pola wallet MOD-15 dan aplikasi Explorer.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(error) = try_run() {
        eprintln!("zevrigo-node-vps-remote: {error}");
    }
}
