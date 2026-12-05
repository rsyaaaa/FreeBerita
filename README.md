# FREEBERITA.

**Berita Gratis Untuk Semua, Cepat Dan Update.**

## Tampilan Aplikasi

### 1. Halaman Utama Publik (`/`)
![Halaman Utama FreeBerita](./docs/screenshots/home.png)

### 2. Halaman Utama Dashboard Admin (`/admin`)
![Dashboard Admin FreeBerita](./docs/screenshots/admin-dashboard.png)

---

## Penjelasan Singkat

**FreeBerita** adalah portal agregator dan penerbitan berita Indonesia berbasis **RSS Feed *real-time*** yang menggabungkan pembaruan berita otomatis dari media nasional (**Antara News, CNN Indonesia, CNBC Indonesia, dan Tempo**) dengan artikel mandiri yang ditulis langsung oleh tim redaksi.

Pengunjung dapat membaca, mencari, memfilter kategori, melihat pratinjau, serta menyimpan bookmark berita secara gratis tanpa perlu registrasi atau login. Sementara itu, pengelola redaksi memiliki **Dashboard Admin** terproteksi untuk memantau statistik pembaca, menyaring kata *clickbait*, mengkurasi *headline* utama, mengelola sumber RSS dan kategori, hingga menerbitkan berita manual.

---

## Fitur Utama

### Portal Publik (Tanpa Login)

| Fitur | Rute | Deskripsi |
| --- | --- | --- |
| **Beranda Utama & Hero** | `/` | Menampilkan 1 berita utama (*Pinned Hero* atau terpopuler otomatis), panel **Sorotan Lintas Kanal** (`Terkini` & `Terpopuler`), serta grid berita terbaru dengan tombol muat lebih banyak. |
| **Navigasi Kanal / Kategori** | `/kategori/{slug}` | Menyaring berita berdasarkan 7 kanal bawaan (`Nasional & Politik`, `Ekonomi & Bisnis`, `Olahraga`, `Hiburan & Drama`, `Teknologi`, `Otomotif`, `Gaya Hidup`) atau kategori tambahan dari admin. |
| **Pencarian Berita** | `/search` | Pencarian kata kunci pada judul dan ringkasan artikel di seluruh kanal aktif. |
| **Pratinjau & Pelacak Klik** | `/preview/{id}` | Menampilkan ringkasan & gambar untuk berita RSS (dengan tautan ke sumber asli), atau artikel lengkap untuk tulisan redaksi, sambil mencatat jumlah pembaca dengan proteksi *cooldown* anti-spam. |
| **Bookmark Lokal** | `/bookmark` | Menyimpan dan mengelola daftar berita favorit langsung di `localStorage` browser tanpa akun. |

### Dashboard Admin (`/admin`)

| Fitur | Rute | Deskripsi |
| --- | --- | --- |
| **Autentikasi & Keamanan** | `/admin/login` | Login admin dengan sesi terenkripsi, proteksi CSRF, dan *rate limiting* percobaan masuk. |
| **Ringkasan Dashboard** | `/admin` | Metrik artikel aktif, status sumber RSS (aktif vs error), total klik pembaca, grafik top klik, daftar artikel terbaru, dan tombol **Sync Sekarang**. |
| **Kurasi Berita** | `/admin/articles` | Memfilter artikel, menentukan berita utama (*Pin Hero*), menyembunyikan (*hide*), mengedit, atau menghapus artikel. |
| **Tulis Berita Manual** | `/admin/articles/create` | Menerbitkan berita/opini asli tim redaksi lengkap dengan isi paragraf penuh dan unggah gambar lokal atau tempel URL gambar. |
| **Manajemen Sumber RSS** | `/admin/sources` | Menambah, mengubah, mengaktifkan/nonaktifkan, menghapus sumber feed RSS, melihat status error terakhir, dan memicu sinkronisasi manual. |
| **Manajemen Kategori** | `/admin/categories` | Menambah, mengedit, mengatur urutan tampilan, dan menghapus kategori kanal portal. |
| **Blacklist Kata** | `/admin/blacklist` | Memblokir judul berita yang mengandung kata/frasa *clickbait* atau terlarang secara otomatis saat penarikan RSS. |
| **Kelola Admin & Profil** | `/admin/users`, `/admin/profile` | Menambah/menghapus sesama akun admin serta mengganti nama tampilan dan password akun aktif. |

### Mesin RSS & Otomasi Latar Belakang

| Fitur | Perintah CLI | Deskripsi |
| --- | --- | --- |
| **Sinkronisasi RSS Paralel** | `rss:sync` | Menarik, menormalisasi URL gambar, membersihkan tag HTML, memfilter *blacklist*, dan mencegah duplikasi artikel dari seluruh sumber RSS aktif. |
| **Penjadwal Otomatis** | `schedule:work` | Menjalankan `rss:sync` otomatis setiap **15 menit** dan pembersihan data (`rss:cleanup`) setiap hari. |
| **Retensi & Pembersihan** | `rss:cleanup` | Menghapus artikel RSS kedaluwarsa (`> 7 hari`, kecuali artikel yang di-*pin*), artikel tersembunyi lama (`> 30 hari`), dan log klik lama (`> 48 jam`). |

---

## Tech Stack

- **Backend & Web Framework:** Rust (`edition 2024`) + **Laravel for Rust (`0.2.0`)** (Tokio, Axum, MiniJinja)
- **Database:** **SQLite** (internal file database di `freeberita/storage/app/database.sqlite`, tanpa setup server database terpisah)
- **RSS & Sanitizer:** `feed-rs`, `html-escape`, `regex`, `url`
- **Antarmuka:** HTML/CSS/Vanilla JS bertema **VoiceBox Design System** (kontras tinggi `#0A0A0A` / `#FAFAFA`, aksen `#EF4444`, sudut tajam `0px`)

---

## Cara Install & Menjalankan Lokal

### 1. Prasyarat
- **Rust & Cargo** (`rust-version >= 1.99`)
- **Git**
- *(Opsional)* `laravel` CLI untuk menjalankan perintah lebih singkat (bisa diganti `cargo run -- ...`).

### 2. Clone Repository
```bash
git clone https://github.com/rsyaaaa/FreeBerita.git
cd FreeBerita/freeberita
```

### 3. Konfigurasi Environment
Salin file `.env.example` menjadi `.env`, lalu buat folder storage dan generate `APP_KEY`:
```bash
cp .env.example .env
mkdir -p storage/app
cargo run -- key:generate
```
Pastikan konfigurasi SQLite di `.env` sudah aktif:
```env
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal
```

### 4. Migrasi & Seeding Database
Jalankan migrasi tabel SQLite dan seeder data awal (mengisi 2 admin default, 7 kategori kanal, dan 17 sumber RSS Indonesia):
```bash
cargo run -- migrate
cargo run -- db:seed
```

### 5. Tarik Berita Awal & Jalankan Aplikasi
Tarik berita pertama kali dari sumber RSS:
```bash
cargo run -- rss:sync
```

Jalankan server web lokal:
```bash
cargo run -- serve --host 127.0.0.1 --port 8000
```

*(Opsional)* Di terminal terpisah, jalankan scheduler untuk sinkronisasi otomatis tiap 15 menit:
```bash
cargo run -- schedule:work
```

### 6. Akses Lokal & Akun Default Admin
- **Portal Publik:** `http://localhost:8000`
- **Dashboard Admin:** `http://localhost:8000/admin`
- **Akun Admin Default (hasil `db:seed`):**
  - Username: `rasya` atau `rasky`
  - Password: `12345` *(segera ubah melalui menu **Profil & Password** setelah login)*

### 7. Menjalankan Pengujian
Untuk memastikan seluruh migrasi, mesin RSS, admin, dan halaman publik berjalan baik:
```bash
cargo test
```
