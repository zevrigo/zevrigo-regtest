// Utilitas kecil dipakai lib/store.ts (galat generik, tema, dan bahasa disimpan di komputer). Diekstrak dari
// src/lib/vps.ts program asal (zevrigo-regtest/app) saat pemisahan 30 Nov 2026 (Q225): file itu penuh klien SSH
// khusus mode VPS yang tidak relevan di sini (repo ini TIDAK punya mode VPS, lihat zevrigo-node-vps-remote).

import type { Tema } from './backend';
import type { Lang } from './i18n';

/** Galat dari perintah Tauri (`{kode, pesan}`) atau JavaScript. Nama "Vps" historis (kode ini awalnya hanya program
 * mode VPS sebelum digabung dengan mode desktop, lalu dipisah lagi 30 Nov 2026); dipertahankan sama di sini supaya
 * `store.ts` yang disalin apa adanya dari program asal tidak perlu diubah selain baris impor. */
export interface GalatVps {
  kode: string;
  pesan: string;
}

export function keGalat(e: unknown): GalatVps {
  if (typeof e === 'object' && e !== null && 'kode' in e && 'pesan' in e) {
    const o = e as { kode: unknown; pesan: unknown };
    return { kode: String(o.kode), pesan: String(o.pesan) };
  }
  if (e instanceof Error) {
    return { kode: 'sistem', pesan: e.message };
  }
  return { kode: 'sistem', pesan: String(e) };
}

const KUNCI_TEMA = 'zevrigo-node-tema';

/** Tema tampilan disimpan di komputer. */
export function temaLokal(): Tema {
  if (typeof localStorage === 'undefined') {
    return 'sistem';
  }
  const tema = localStorage.getItem(KUNCI_TEMA);
  return tema === 'terang' || tema === 'gelap' ? tema : 'sistem';
}

export function simpanTemaLokal(tema: Tema): void {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem(KUNCI_TEMA, tema);
  }
}

const KUNCI_BAHASA = 'zevrigo-node-bahasa';

/** Bahasa antarmuka, disimpan di komputer (bukan di backend). */
export function bahasaLokal(): Lang {
  if (typeof localStorage === 'undefined') {
    return 'id';
  }
  return localStorage.getItem(KUNCI_BAHASA) === 'en' ? 'en' : 'id';
}

export function simpanBahasaLokal(bahasa: Lang): void {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem(KUNCI_BAHASA, bahasa);
  }
}
