# FREEBERITA.

**Berita Gratis Untuk Semua, Cepat Dan Update.**

> Dokumentasi utama proyek ada di [`../README.md`](../README.md).

## Tampilan Aplikasi

### 1. Halaman Utama Publik (`/`)
![Halaman Utama FreeBerita](../docs/screenshots/home.png)

### 2. Halaman Utama Dashboard Admin (`/admin`)
![Dashboard Admin FreeBerita](../docs/screenshots/admin-dashboard.png)

---

## Penjelasan Singkat

**FreeBerita** adalah aplikasi portal agregator dan penerbitan berita Indonesia berbasis **RSS Feed *real-time*** yang dibangun di folder `freeberita/` menggunakan **Laravel for Rust (`0.2.0`)**, **SQLite**, dan **VoiceBox Design System**. Sumber berita otomatis berasal dari **Antara News, CNN Indonesia, CNBC Indonesia, dan Tempo**, dilengkapi fitur tulis berita manual dan kurasi redaksi di Dashboard Admin.

---

## Fitur Utama

| Bagian | Fitur | Ringkasan |
| --- | --- | --- |
| **Publik** | Beranda Hero & Sorotan (`/`) | Berita utama (*Pinned Hero*), tab **Terkini & Terpopuler**, 7 kategori kanal, serta muat lebih banyak. |
| **Publik** | Kategori, Search, Pratinjau & Bookmark | Filter `/kategori/{slug}`, cari `/search`, baca pratinjau `/preview/{id}` dengan pelacak klik, dan bookmark lokal `/bookmark`. |
| **Admin** | Dashboard & Kurasi (`/admin`) | Statistik ringkas, grafik klik terbanyak, pin hero, hide/edit/hapus artikel, serta tulis berita manual (`/admin/articles/create`). |
| **Admin** | Sumber RSS, Kategori & Blacklist | Kelola sumber RSS & sync manual (`/admin/sources`), kategori (`/admin/categories`), kata terlarang (`/admin/blacklist`), serta akun admin (`/admin/users`, `/admin/profile`). |
| **CLI / Cron** | Sync & Pembersihan RSS | `rss:sync` (paralel), `rss:cleanup` (retensi artikel/log klik), dan `schedule:work` (otomatis setiap 15 menit). |

---

## Tech Stack

- **Framework:** Laravel for Rust `0.2.0` (Tokio, Axum, MiniJinja)
- **Database:** SQLite (`storage/app/database.sqlite`)
- **RSS & Sanitasi:** `feed-rs`, `html-escape`, `regex`, `url`

---

## Cara Install & Menjalankan Lokal

Pastikan **Rust & Cargo** (`rust-version >= 1.99`) sudah terpasang, lalu jalankan perintah berikut dari dalam direktori `freeberita/`:

```bash
# 1. Siapkan konfigurasi environment & key aplikasi
cp .env.example .env
mkdir -p storage/app
cargo run -- key:generate

# 2. Migrasi skema SQLite & isi data awal (admin, kategori, sumber RSS)
cargo run -- migrate
cargo run -- db:seed

# 3. Tarik berita RSS pertama kali
cargo run -- rss:sync

# 4. Jalankan web server lokal (http://127.0.0.1:8000)
cargo run -- serve --host 127.0.0.1 --port 8000
```

Untuk menyalakan sinkronisasi RSS otomatis setiap 15 menit, jalankan di terminal terpisah:
```bash
cargo run -- schedule:work
```

### Akun Login Admin Default
- **URL Login:** `http://localhost:8000/admin`
- **Username:** `rasya` atau `rasky`
- **Password:** `12345`

### Pengujian & Pemeriksaan Kode
```bash
cargo test
cargo clippy --all-targets
```
