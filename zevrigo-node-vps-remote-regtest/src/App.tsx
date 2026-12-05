import { useEffect, useState } from 'react';
import { AppVps } from './components/vps/AppVps';
import { aturBackend } from './lib/backend';
import { useAppStore } from './lib/store';
import { ambilVpsApi, createVpsBackend } from './lib/vps';

/**
 * Aplikasi Zevrigo Node — mode VPS (dipisahkan dari program gabungan zevrigo-regtest/app 30 Nov 2026, Q225,
 * RENCANA_PISAH_APP_VPS.md): satu-satunya mode di repo ini, mengendalikan node dan penambang di VPS pengguna lewat
 * SSH (src-tauri/src/vps). Backend harus diatur SEBELUM `<AppVps/>` dirender (komponennya langsung memanggil
 * `backend.info()` dkk di effect pertama); urutan ini dijaga dengan flag `siap`, sama seperti App.tsx asal menunggu
 * `deteksiMode()` sebelum merender salah satu sisi.
 */
export default function App() {
  const [siap, setSiap] = useState(false);

  useEffect(() => {
    aturBackend(createVpsBackend(ambilVpsApi()));
    useAppStore.getState().aturMode('vps');
    setSiap(true);
  }, []);

  if (!siap) {
    return <div className="min-h-screen bg-slate-50 dark:bg-slate-950" />;
  }
  return <AppVps />;
}
