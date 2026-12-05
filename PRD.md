# Product Requirement Document (PRD): FreeBerita

* **Nama Produk:** FreeBerita
* **Tagline:** Berita Gratis Untuk Semua, Cepat Dan Update.
* **Versi Dokumen:** 1.2 (Final MVP Blueprint — Terverifikasi)
* **Target Tech Stack:** Laravel Rust (Tokio + Axum, MiniJinja HTML/CSS/JS), SQLite (Internal Database)
* **Sistem Desain:** VoiceBox Design System

---

## 1. Ringkasan Produk & Visi

**FreeBerita** adalah portal agregator berita Indonesia berbasis *real-time* RSS Feed yang menggabungkan pembaruan berita otomatis dari berbagai media nasional dengan kurasi redaksi mandiri.

Pengunjung dapat mengakses, mencari, memfilter, dan menyimpan berita secara bebas tanpa perlu registrasi atau login. Sementara itu, pengelola memiliki **Dashboard Admin** terproteksi autentikasi sebagai pusat kendali untuk mengelola sumber RSS, memetakan kategori, menyaring konten *clickbait*, menentukan *headline* utama, menerbitkan berita/opini manual, serta mengelola akun admin.

---

## 2. Identitas Visual & Sistem Desain (VoiceBox — Spesifikasi Lengkap)

Seluruh antarmuka publik maupun Dashboard Admin **FreeBerita** wajib menerapkan **VoiceBox Design System** berikut secara penuh dan konsisten.

### VoiceBox: Bold, Opinionated, Magazine-Style

#### Overview
VoiceBox is a high-contrast editorial design system for opinion blogs and cultural commentary sites. It channels the energy of print magazines — massive headlines, stark black-and-white foundations, and a single aggressive red accent that punctuates like an exclamation mark. The density is intentionally mixed: bold, oversized headers create dramatic entries while compact body text maintains readability for long-form argument. Every element is flat and sharp, with borders doing all the structural work.

#### Colors

**Brand Palette**

| Token     | Hex       | Role                                         |
|-----------|-----------|-----------------------------------------------|
| Primary   | `#0A0A0A` | Black — headings, primary UI, dominant tone    |
| Secondary | `#EF4444` | Red — accent, emphasis, editorial highlights   |
| Tertiary  | `#FAFAFA` | White — backgrounds, inverse text              |

**Surface Palette**

| Token          | Hex       | Role                                    |
|----------------|-----------|------------------------------------------|
| Background     | `#FAFAFA` | Pure white page background               |
| Surface        | `#F5F5F5` | Card backgrounds, aside blocks           |
| Surface Raised | `#E5E5E5` | Hover backgrounds, pull-quote blocks     |

**Content Palette**

| Token          | Hex       | Role                                  |
|----------------|-----------|---------------------------------------|
| Text Primary   | `#0A0A0A` | Headlines, body copy                  |
| Text Secondary | `#525252` | Bylines, datelines, secondary prose   |
| Text Tertiary  | `#A3A3A3` | Placeholders, disabled text           |

**Border Palette**

| Token         | Hex       |
|---------------|-----------|
| Border Subtle | `#E5E5E5` |
| Border Medium | `#D4D4D4` |
| Border Strong | `#0A0A0A` |

**Semantic Colors**

| Token   | Hex       |
|---------|-----------|
| Success | `#16A34A` |
| Warning | `#CA8A04` |
| Error   | `#EF4444` |
| Info    | `#0A0A0A` |

#### Typography

**Font Stack**

| Role             | Font                                                        |
|------------------|-------------------------------------------------------------|
| Display/Headings | Archivo Black, Impact, 'Arial Black', sans-serif            |
| UI/Body          | Work Sans, -apple-system, 'Segoe UI', Helvetica, sans-serif |
| Mono/Code        | Space Mono, 'Courier New', Consolas, monospace              |

**Type Scale**

| Level        | Font          | Size   | Weight | Line Height | Letter Spacing | Usage                         |
|--------------|---------------|--------|--------|-------------|----------------|-------------------------------|
| Display      | Archivo Black | 56px   | 400    | 1.05        | -0.03em        | Hero opinion headlines        |
| Headline     | Archivo Black | 38px   | 400    | 1.1         | -0.02em        | Article titles                |
| Subhead      | Archivo Black | 24px   | 400    | 1.2         | -0.01em        | Section breaks                |
| Body Large   | Work Sans     | 20px   | 400    | 1.65        | 0              | Lede paragraphs, pull quotes  |
| Body         | Work Sans     | 16px   | 400    | 1.7         | 0              | Default article text          |
| Body Small   | Work Sans     | 14px   | 400    | 1.6         | 0              | Sidebar, related links        |
| Caption      | Work Sans     | 12px   | 500    | 1.5         | 0.01em         | Photo credits, timestamps     |
| Overline     | Work Sans     | 11px   | 700    | 1.4         | 0.12em         | Section labels, rubrics       |
| Code         | Space Mono    | 14px   | 400    | 1.6         | 0              | Inline code, embeds           |

#### Spacing

| Property                    | Value   |
|-----------------------------|---------|
| Base unit                   | 8px     |
| Scale                       | 4, 8, 16, 24, 32, 48, 64, 96 |
| Component padding — small   | 8px     |
| Component padding — medium  | 16px    |
| Component padding — large   | 32px    |
| Section spacing — mobile    | 48px    |
| Section spacing — tablet    | 64px    |
| Section spacing — desktop   | 96px    |

#### Border Radius

| Token  | Value  | Usage                               |
|--------|--------|-------------------------------------|
| None   | 0px    | All elements — default              |
| Small  | 0px    | Not used                            |
| Medium | 0px    | Not used                            |
| Large  | 0px    | Not used                            |
| XL     | 0px    | Not used                            |
| Full   | 9999px | Radio buttons only                  |

Sharp, square edges are mandatory across every component. The magazine aesthetic demands geometric precision.

#### Shadows

**Philosophy:** VoiceBox is completely flat with borders. Hierarchy comes from weight, scale, and black-white contrast — never from elevation.

| Level   | CSS Value | Usage |
|---------|-----------|-------|
| Subtle  | `none`    | —     |
| Medium  | `none`    | —     |
| Large   | `none`    | —     |
| Overlay | `none`    | —     |

* **Special — Focus Ring:** `0 0 0 2px #FAFAFA, 0 0 0 4px #0A0A0A` — stark black focus indicator.
* **Special — Red Underline:** A 3px bottom border in `#EF4444` used as a highlight accent on featured articles and active nav items.

#### Components

**Buttons**
* **Primary:** Background `#0A0A0A`, Text `#FAFAFA`, Border `2px solid #0A0A0A`, Padding `10px 24px`, Font `Work Sans, 14px, weight 700, uppercase`, Letter spacing `0.06em`, Radius `0px`. Hover: Background `#EF4444`, border `#EF4444`. Active: Background `#DC2626`, border `#DC2626`.
* **Secondary:** Background `transparent`, Text `#0A0A0A`, Border `2px solid #0A0A0A`, Padding `10px 24px`, Font `Work Sans, 14px, weight 700, uppercase`, Letter spacing `0.06em`, Radius `0px`. Hover: Background `#0A0A0A`, text `#FAFAFA`. Active: Background `#262626`.
* **Ghost:** Background `transparent`, Text `#0A0A0A`, Border `none`, Padding `10px 24px`, Font `Work Sans, 14px, weight 700, uppercase`, Letter spacing `0.06em`, Radius `0px`. Hover: text `#EF4444`. Active: text `#DC2626`.
* **Destructive:** Background `#EF4444`, Text `#FAFAFA`, Border `2px solid #EF4444`, Padding `10px 24px`, Font `Work Sans, 14px, weight 700, uppercase`, Letter spacing `0.06em`, Radius `0px`. Hover: Background `#DC2626`, border `#DC2626`. Active: Background `#B91C1C`, border `#B91C1C`.
* **Sizes:** Small `6px 16px / 12px`, Medium `10px 24px / 14px`, Large `14px 32px / 16px`.
* **Disabled:** Opacity `0.35`, cursor `not-allowed`, no hover transition.

**Cards**
* **Default:** Background `#FAFAFA`, Border `2px solid #E5E5E5`, Radius `0px`, Padding `24px`, Shadow `none`. Hover: Border `#0A0A0A`.
* **Elevated:** Background `#FAFAFA`, Border-top `4px solid #EF4444`, Border-left/right/bottom `2px solid #E5E5E5`, Radius `0px`, Padding `24px`, Shadow `none`.

**Inputs**
* **Text Input:** Height `44px`, Background `#FAFAFA`, Border `2px solid #D4D4D4`, Radius `0px`, Padding `8px 14px`, Font `Work Sans, 14px, weight 400`, Text color `#0A0A0A`, Placeholder color `#A3A3A3`. Focus: Border `#0A0A0A`, ring `0 0 0 2px #FAFAFA, 0 0 0 4px #0A0A0A`. Error: Border `#EF4444`. Disabled: Background `#F5F5F5`, opacity `0.5`.
* **Label:** `Work Sans, 12px, weight 700, color #0A0A0A, uppercase, letter-spacing 0.06em, margin-bottom 6px`.
* **Helper Text:** `Work Sans, 12px, weight 400, color #525252, margin-top 4px`. Error helper color `#EF4444`.

**Chips**
* **Filter Chip:** Background `transparent`, Border `2px solid #D4D4D4`, Radius `0px`, Padding `4px 14px`, Font `Work Sans, 12px, weight 700, uppercase`, Letter spacing `0.04em`, Text `#525252`. Selected: Background `#0A0A0A`, text `#FAFAFA`, border `#0A0A0A`.
* **Status Chip:** Padding `4px 12px`, Font `Work Sans, 11px, weight 700, uppercase`, Letter spacing `0.06em`, Radius `0px`.
  * Success: Background `#F0FDF4`, text `#16A34A`, border `2px solid #16A34A`.
  * Warning: Background `#FEFCE8`, text `#CA8A04`, border `2px solid #CA8A04`.
  * Error: Background `#FEF2F2`, text `#EF4444`, border `2px solid #EF4444`.

**Lists**
* **Default List Item:** Padding `14px 0`, Border bottom `1px solid #E5E5E5`, Font `Work Sans, 16px, weight 400`, Text `#0A0A0A`, Secondary text `#A3A3A3, 12px`. Hover: Background `#F5F5F5`. Active: Background `#E5E5E5`. Leading element: `20px` icon, color `#0A0A0A`.

**Checkboxes**
* Size `18px`, Border `2px solid #0A0A0A`, Radius `0px`, Background `#FAFAFA`. Checked: Background `#0A0A0A`, border `#0A0A0A`, checkmark `#FAFAFA`. Indeterminate: Background `#0A0A0A`, dash `#FAFAFA`. Hover: Background `#F5F5F5`. Focus: Ring `0 0 0 2px #FAFAFA, 0 0 0 4px #0A0A0A`. Disabled: Opacity `0.35`. Label: `Work Sans, 14px, weight 400, margin-left 10px`.

**Radio Buttons**
* Size `18px`, Border `2px solid #0A0A0A`, Radius `9999px`, Background `#FAFAFA`. Selected: Border `#0A0A0A`, inner dot `#0A0A0A` (`8px`). Hover: Background `#F5F5F5`. Focus: Ring `0 0 0 2px #FAFAFA, 0 0 0 4px #0A0A0A`. Disabled: Opacity `0.35`. Label: `Work Sans, 14px, weight 400, margin-left 10px`.

**Tooltips**
* Background `#0A0A0A`, Text `#FAFAFA`, Font `Work Sans, 12px, weight 600`, Padding `8px 14px`, Radius `0px`, Max width `220px`, Arrow `6px` (same background), Delay `250ms` enter / `0ms` leave, Shadow `none`.

#### Do's and Don'ts
1. **Do** make headlines massive and unapologetic — Archivo Black at 38px+ demands attention.
2. **Don't** use red (`#EF4444`) for more than one element per viewport di halaman editorial publik — it is a scalpel, not a paintbrush *(pada tabel data dan Status Chip di Dashboard Admin diperbolehkan lebih fleksibel demi kejelasan operasional)*.
3. **Do** use thick 2px borders for interactive elements to maintain the editorial weight.
4. **Don't** introduce rounded corners or soft shadows — VoiceBox is angular and assertive.
5. **Do** use pull quotes styled with a left `4px solid #EF4444` border and Body Large italic.
6. **Don't** use more than three type sizes on a single editorial block — headline, body, caption is the standard *(label Overline & Subhead digunakan secara terukur)*.
7. **Do** set overline category labels in uppercase Work Sans to establish section identity.
8. **Do** maintain stark black-on-white contrast — the palette is intentionally limited.
9. **Don't** add decorative imagery, gradients, or background textures that dilute the typographic focus.
10. **Do** use the red accent on hover states for primary buttons to create a visceral interaction cue.

#### Animasi Interaktif, Hover Card, & Loading Skeleton (VoiceBox Motion)
Untuk menjaga pengalaman pengguna tetap responsif dan modern tanpa mengorbankan ketajaman estetika editorial VoiceBox:
* **Loading Skeleton:** Setiap area yang sedang memuat data secara asinkron (perpindahan tab `TERKINI` / `TERPOPULER`, tombol *"Muat Lebih Banyak"*, pencarian, serta tabel di Dashboard Admin) wajib menampilkan *skeleton placeholder* bersudut tajam (`0px`) dengan animasi *shimmer* monokrom halus (`#F5F5F5` ↔ `#E5E5E5`).
* **Efek Hover Card Berita:** Saat kursor mendekati atau berada di atas card berita, terapkan transisi *fluid* (`transition: all 0.25s cubic-bezier(0.22, 1, 0.36, 1)`):
  * Border card berubah tegas ke `#0A0A0A` dengan pergeseran latar halus ke `#F5F5F5`.
  * Gambar thumbnail di dalam bingkai (`overflow: hidden`) melakukan *zoom-in* lembut (`transform: scale(1.03)`).
  * Judul artikel mendapat penekanan kontras/garis bawah tajam yang mulus.
* **Animasi Button, Tombol, Filter Chip & Logo:**
  * Seluruh tombol aksi, filter chip, tautan navigasi, dan logo **FREEBERITA.** memiliki animasi *hover* dan *press* yang *fluid* dan *smooth* (`cubic-bezier(0.22, 1, 0.36, 1)`): transisi warna/border halus, sedikit terangkat saat *hover* (`translateY(-1px)`), serta efek tekan taktil (`scale(0.97)` / `translateY(1px)`) saat diklik.
  * Logo **FREEBERITA.** menampilkan animasi responsif saat kursor mendekat maupun diklik (misalnya pergeseran aksen garis bawah merah `#EF4444` yang *fluid* dan *press feedback*).
  * Tetap menghormati preferensi aksesibilitas `prefers-reduced-motion: reduce`.

---

## 3. Alur & Fitur Pengunjung (Frontend Publik)

Seluruh halaman publik bersifat terbuka tanpa fitur login atau pendaftaran pembaca.

### A. Masthead & Navigasi Global
* **Top Bar:** Menampilkan tagline *"Berita Gratis Untuk Semua, Cepat Dan Update."* di sisi kiri dan tautan akses menuju `/admin` di sisi kanan.
* **Masthead:** Logo tipografi raksasa **FREEBERITA.** dengan garis pembatas tebal hitam, didampingi kotak pencarian cepat dan tautan **Bookmark**.
* **Menu Navigasi Kategori:**
  * **Tab Utama (`Utama`):** Tautan beranda (`/`) yang langsung aktif dengan garis bawah merah `#EF4444` saat berada di halaman utama.
  * **Tab Pengurutan di Sidebar Beranda (*Sorotan Lintas Kanal*):** `TERKINI` (urutan waktu terbit terbaru lintas kategori) dan `TERPOPULER` (urutan jumlah klik tertinggi dalam 24–48 jam terakhir, dihitung melalui pencatatan `article_clicks`). Pergantian tab memuat ulang daftar berita secara halus dengan *loading skeleton*.
  * **7 Kategori Bawaan (Dinamis dari Dashboard):**
    1. Nasional & Politik
    2. Ekonomi & Bisnis
    3. Olahraga
    4. Hiburan & Drama
    5. Teknologi
    6. Otomotif
    7. Gaya Hidup

### B. Halaman Beranda (`/`)
* **Hero Section (Kolom Kiri Utama):** Menampilkan **1 artikel** yang di-*pin* oleh Admin (*Editor's Pick*) dengan judul berukuran `Display`, meta sumber & waktu, ringkasan pembuka, gambar utama tajam, serta tombol primer **"BACA SELENGKAPNYA"**. Jika tidak ada berita yang di-*pin*, sistem otomatis mengangkat berita terbaru yang memiliki thumbnail valid.
* **Sidebar Terkini / Terpopuler (Kolom Kanan):** Daftar vertikal **6 berita** lintas kategori (mengikuti tab pengurutan `TERKINI` atau `TERPOPULER` yang aktif) lengkap dengan thumbnail kecil, label kategori *overline*, judul ringkas, waktu relatif (misal: *12m lalu • Antara*). **Artikel yang tampil di Hero dikecualikan dari Sidebar dan Grid Kategori agar tidak tampil ganda.**
* **Grid Kategori (Bagian Bawah):** Blok-blok berita per kategori (masing-masing **4 berita** per blok pada tampilan desktop dalam tata letak kolom surat kabar yang rapat dan seimbang).

### C. Halaman Kategori (`/kategori/{slug}`)
* Menampilkan daftar berita khusus kategori yang dipilih dengan tombol **"Muat Lebih Banyak"** (**12 berita per batch**, disertai *loading skeleton* saat memuat batch berikutnya).
* Dilengkapi **Filter Chip** (gaya VoiceBox: border `2px`, latar hitam saat aktif) untuk menyaring berita berdasarkan sumber media yang tersedia di kategori tersebut (misal: *Semua*, *CNN Indonesia*, *Antara*, *CNBC Indonesia*, *Tempo*, atau *Redaksi FreeBerita* jika ada berita manual).

### D. Halaman Detail / Preview (`/preview/{id}`) — *Dibuka di Halaman/Tab Baru*
Setiap tautan berita yang diklik pengunjung dari beranda, kategori, hasil pencarian, maupun bookmark **wajib terbuka di tab/halaman baru** menuju `/preview/{id}`:
* **Pencatatan Popularitas:** Setiap kunjungan valid ke halaman preview otomatis menambah nilai `click_count` dan mencatat baris di `article_clicks` (dengan *cooldown* session/cookie singkat 5 menit per artikel serta filter bot dasar agar *refresh* berulang tidak memanipulasi tab **TERPOPULER**). Artikel yang berstatus `is_hidden = true` mengembalikan `404 Not Found`.
* **Struktur Halaman:**
  * *Header:* Label kategori *overline*, judul besar (`38px`), nama sumber media (`source_name`), nama penulis (`author_name`, khusus berita manual), dan tanggal/jam terbit.
  * *Visual Utama:* Gambar thumbnail resolusi penuh tanpa sudut membulat. Jika sumber RSS tidak menyertakan gambar atau gambar eksternal gagal dimuat, tampilkan *placeholder* tipografis hitam-putih bergaya VoiceBox.
  * *Konten & Aksi:*
    * **Jika Berita RSS (`is_manual = false`):** Menampilkan ringkasan bersih hasil *parsing* RSS (bebas tag HTML rusak) dengan gaya kutipan editorial (`4px solid #EF4444`), diikuti tombol primer besar **"BACA SELENGKAPNYA DI [NAMA MEDIA]"** yang mengarah ke URL asli berita di media sumber.
    * **Jika Berita Manual (`is_manual = true`):** Menampilkan keseluruhan isi artikel/opini buatan admin secara penuh (mendukung Markdown/paragraf terformat yang disanitasi aman) langsung di halaman tersebut tanpa tombol keluar ke media lain.
  * *Aksi Pembaca:* Tombol simpan/hapus ke **Bookmark Lokal** dan tombol salin tautan.
  * *Berita Terkait:* Menampilkan **3 artikel** terbaru lain dari kategori yang sama di bagian bawah.

### E. Pencarian & Bookmark Lokal
* **Pencarian (`/search?q=...`):** Mencari artikel berdasarkan kata kunci pada `title`, `summary`, dan `content` (khusus berita manual) langsung dari database SQLite dengan tombol *"Muat Lebih Banyak"* (12 item per batch + *loading skeleton*).
* **Bookmark Lokal (`/bookmark`):** Pengunjung dapat menyimpan daftar berita favorit di `localStorage` browser tanpa akun. Data yang disimpan berupa *snapshot* ringkas (`id`, `title`, `source_name`, `thumbnail`, `published_at`, `link`, `is_manual`), sehingga bila artikel RSS terkait sudah terhapus oleh *auto-cleanup* 7 hari, item bookmark tetap menampilkan info berita dan tautan ke media sumber aslinya.

---

## 4. Fitur Dashboard Admin (`/admin`)

Area khusus pengelola yang terkunci sistem autentikasi sesi. Tampilan dashboard tetap menggunakan gaya **VoiceBox** (tabel tegas, *Status Chip* semantik, tombol kotak tajam).

### A. Autentikasi (`/admin/login`)
* Halaman login bergaya minimalis editorial dengan input `username` dan `password`.
* Perlindungan sesi menggunakan *HTTP-only cookie* (durasi sesi 24 jam), proteksi CSRF, serta *rate limiting* percobaan login (maksimal 5 percobaan gagal per menit).
* Redirect otomatis ke `/admin/login` jika pengguna belum terautentikasi mencoba mengakses rute di bawah `/admin/*`.

### B. Manajemen Akun Admin & Keamanan (`/admin/users` & `/admin/profile`)
* **Kesetaraan Role:** Seluruh akun admin memiliki hak akses dan wewenang yang setara di Dashboard Admin.
* **Akun Admin Awal (*Initial Seeding*):** Saat instalasi/inisialisasi database pertama kali, sistem otomatis membuat dua akun admin bawaan:
  * Username: `rasya` | Password sementara: `12345`
  * Username: `rasky` | Password sementara: `12345`
  * *(Catatan keamanan: Password wajib langsung disimpan dalam bentuk hash aman seperti Argon2/bcrypt di SQLite, tidak pernah disimpan sebagai teks polos).*
* **Fitur Ubah Password (`/admin/profile`):**
  * Admin yang sedang login dapat mengganti password akunnya sendiri kapan saja.
  * Form wajib meminta: **Password Lama** (diverifikasi terhadap hash di database), **Password Baru** (validasi panjang minimal **5 karakter**), dan **Konfirmasi Password Baru**.
  * *(Tidak perlu menampilkan indikator peringatan/warning chip untuk password awal `12345` di dashboard).*
* **Fitur Tambah & Kelola User Admin (`/admin/users`):**
  * **Daftar Admin:** Tabel berisi daftar seluruh akun admin terdaftar (`username`, nama tampilan, tanggal dibuat, terakhir login).
  * **Tambah Admin Baru:** Form untuk mendaftarkan admin baru dengan input `username` (wajib unik), `display_name` (opsional, digunakan juga sebagai nama penulis default saat menulis berita manual), `password` (minimal **5 karakter**), dan `konfirmasi password`.
  * **Hapus Admin:** Tombol hapus (*Destructive Button*) untuk menonaktifkan/menghapus akun admin lain, dengan aturan pengaman:
    1. Admin tidak dapat menghapus akun miliknya sendiri yang sedang aktif login.
    2. Sistem tidak mengizinkan penghapusan jika hanya tersisa 1 akun admin.

### C. Manajemen Kategori (`/admin/categories`)
* Menambah, mengubah nama/slug, mengatur urutan tampil (`sort_order`) di navbar, dan menghapus kategori.
* Validasi sebelum hapus: mencegah penghapusan kategori yang masih memiliki sumber RSS aktif atau menawarkan pemindahan kategori terlebih dahulu.

### D. Manajemen Sumber RSS & Mapping (`/admin/sources`)
* Menambah dan mengubah sumber feed dengan input: Nama Sumber (misal: *CNN Indonesia Nasional*), URL RSS, dan **Mapping Kategori** ke salah satu kategori sistem. Jika kategori diubah saat edit sumber, berlaku untuk tarikan baru dengan opsi centang *"Pindahkan juga artikel lama dari sumber ini"*.
* *Toggle* Aktif/Nonaktif per sumber agar admin bisa menghentikan penarikan dari media bermasalah tanpa menghapus konfigurasinya.
* **Indikator Kesehatan Feed:** Menampilkan *Status Chip* (`SUCCESS` hijau jika lancar, `ERROR` merah jika terkena `403`, *timeout*, atau XML rusak), waktu sinkronisasi terakhir (`Space Mono`), dan detail pesan error terakhir.
* **Tombol Force Sync ("SYNC SEKARANG"):** Memicu penarikan seluruh RSS aktif secara manual dan langsung di luar jadwal otomatis.

### E. Kurasi & Moderasi Berita (`/admin/articles`)
* Daftar seluruh artikel (baik dari RSS maupun manual) dengan filter kategori, tipe (RSS/Manual), dan status (*Pinned* / *Hidden*).
* **Pin Headline:** Menjadikan satu artikel terpilih sebagai *Hero Banner* utama di beranda (menggantikan pin sebelumnya). Jika artikel yang di-*pin* di-*hide*, status `is_pinned` otomatis dicabut.
* **Hide / Unhide Artikel:** Menyembunyikan artikel yang gambarnya rusak, judulnya terpotong, atau duplikat antar media dari halaman publik dalam sekali klik. *(Artikel RSS hanya dikurasi melalui Pin & Hide, sedangkan artikel manual mendukung Edit & Hapus penuh).*
* **Blacklist Kata Kunci (`/admin/blacklist`):** Menambah dan menghapus daftar kata terlarang (misal kata *clickbait* atau topik promosi tertentu) dengan pencocokan **kata utuh (*whole-word*, tidak peka huruf besar/kecil)** agar berita yang mengandung kata tersebut otomatis ditolak saat sinkronisasi RSS serta langsung menyembunyikan artikel RSS yang sudah ada.

### F. Tulis & Kelola Berita Manual (`/admin/articles/create` & `/admin/articles/{id}/edit`)
* Formulir bagi admin untuk menerbitkan berita lokal, artikel opini, atau pengumuman redaksi secara mandiri.
* Input meliputi: Judul, Kategori, Ringkasan singkat (*lede*), Isi Artikel Lengkap (mendukung Markdown/paragraf terformat dengan sanitasi HTML anti-XSS), **Thumbnail (bisa pilih Paste URL Gambar langsung atau Upload File Lokal maks 5 MB)**, dan Nama Penulis (default mengikuti `display_name` admin pembuat; `source_name` otomatis *"Redaksi FreeBerita"*).
* **Aturan Format Gambar:** Semua format gambar web umum diizinkan (`JPG/JPEG`, `PNG`, `WebP`, `AVIF`), **kecuali format `.gif` / `image/gif` yang ditolak secara ketat** baik pada upload file maupun validasi Paste URL gambar. File upload lokal disimpan di `storage/uploads/thumbnails/`.
* Mendukung edit dan hapus penuh terhadap artikel manual (sekaligus membersihkan file thumbnail lokal lama saat dihapus/diganti).

### G. Ringkasan Dashboard & Analitik (`/admin`)
* Kartu ringkasan metrik: Total Artikel Aktif, Total Sumber RSS Aktif vs Error, Total Klik Pembaca, dan Waktu Sync Terakhir.
* Tabel **Top 10 Berita Terpopuler** berdasarkan jumlah klik.
* Panel **Log Error RSS Terbaru** untuk memantau kesehatan sistem secara cepat.

---

## 5. Skema Database (SQLite)

Seluruh data aplikasi disimpan dalam satu berkas database SQLite lokal agar ringan, portabel, dan tanpa kebutuhan server database terpisah.

| Tabel | Kolom Utama | Keterangan |
| :--- | :--- | :--- |
| **`admins`** | `id` (PK), `username` (UNIQUE), `display_name`, `password_hash`, `last_login_at`, `created_at`, `updated_at` | Menyimpan akun pengelola (`rasya`, `rasky`, dan admin tambahan dengan role setara). |
| **`categories`** | `id` (PK), `name`, `slug` (UNIQUE), `sort_order`, `created_at` | Daftar kategori dinamis untuk navbar dan pemetaan RSS. |
| **`rss_sources`** | `id` (PK), `name`, `rss_url` (UNIQUE), `category_id` (FK), `is_active` (BOOL), `last_synced_at`, `last_status`, `last_error`, `created_at` | Endpoint RSS media Indonesia beserta status hasil tarik terakhir. |
| **`articles`** | `id` (PK), `title`, `slug`, `link` (NULLABLE, UNIQUE), `summary`, `content` (NULLABLE), `thumbnail` (NULLABLE), `source_name`, `author_name` (NULLABLE), `category_id` (FK), `admin_id` (FK NULLABLE), `published_at`, `is_manual` (BOOL), `is_pinned` (BOOL), `is_hidden` (BOOL), `click_count` (INT DEFAULT 0), `created_at` | Penyimpanan terpadu untuk hasil tarikan RSS dan artikel manual buatan admin (`admin_id` & `author_name` mencatat pembuat artikel manual). |
| **`article_clicks`** | `id` (PK), `article_id` (FK CASCADE), `clicked_at` | Mencatat stempel waktu klik untuk kalkulasi akurat tab `TERPOPULER` (24–48 jam terakhir). |
| **`blacklisted_keywords`** | `id` (PK), `keyword` (UNIQUE), `created_at` | Daftar kata kunci penyaring otomatis saat proses *sync* RSS. |

### Data Awal (*Initial Seeding*)
1. **Tabel `admins`:**
   * `username`: `rasya`, `display_name`: `Rasya`, password awal: `12345` (di-hash Argon2/bcrypt).
   * `username`: `rasky`, `display_name`: `Rasky`, password awal: `12345` (di-hash Argon2/bcrypt).
2. **Tabel `categories`:**
   * 7 kategori utama: `Nasional & Politik`, `Ekonomi & Bisnis`, `Olahraga`, `Hiburan & Drama`, `Teknologi`, `Otomotif`, `Gaya Hidup`.
3. **Tabel `rss_sources`:**
   * Seeder awal berisi beberapa sumber RSS media nasional Indonesia terverifikasi yang memetakan ketujuh kategori bawaan (misalnya kanal-kanal resmi Antara News, CNN Indonesia, CNBC Indonesia, Tempo, Republika) dengan `is_active = true` agar beranda langsung terisi berita setelah sinkronisasi pertama.

---

## 6. Mekanisme Background Sync & Retensi Data

Agar halaman pengunjung selalu cepat dan tidak bergantung langsung pada kecepatan respon server media asal:

1. **Penjadwalan Otomatis (*Task Scheduler*):** Berjalan di latar belakang setiap **15 menit** (dapat dikonfigurasi).
2. **Penarikan & Parsing Paralel:**
   * Mengambil seluruh baris `rss_sources` yang `is_active = true` dan melakukan *HTTP fetch* secara paralel (*async*).
   * Wajib menyertakan header `User-Agent` standar dan batas *timeout* **5–8 detik** per sumber untuk menghindari blokir `403` maupun antrean macet.
   * **Isolasi Error:** Kegagalan pada satu media hanya dicatat pada `last_status` dan `last_error` sumber tersebut, tanpa menghentikan pemrosesan sumber lain.
3. **Normalisasi Data RSS Media Indonesia:**
   * Ekstraksi thumbnail diprioritaskan dari tag media/enclosure (menolak `.gif`); jika kosong, lakukan ekstraksi cadangan dari tag `<img>` non-GIF di dalam HTML deskripsi.
   * Sanitasi seluruh tag HTML pada ringkasan agar teks tampil rapi dan aman dari celah XSS.
   * Jika `pubDate` kosong atau tidak valid, gunakan waktu saat *sync* sebagai `published_at`.
4. **Penyaringan & Deduplikasi:**
   * Artikel yang `published_at`-nya sudah berumur lebih dari **7 hari** saat *sync* otomatis diabaikan agar berita lama yang sudah dibersihkan tidak masuk ulang.
   * Artikel yang judul atau ringkasannya cocok dengan daftar `blacklisted_keywords` (*whole-word*, tidak peka huruf besar/kecil) langsung dibuang.
   * Pengecekan duplikasi menggunakan kolom `link` unik agar berita yang sama tidak tersimpan berulang.
5. **Retensi Otomatis (*Auto-Cleanup*):**
   * Tugas harian untuk menghapus artikel RSS yang berumur lebih dari **7 hari** agar ukuran berkas SQLite tetap ringkas dan pencarian tetap instan, sekaligus membersihkan log `article_clicks` yang lebih tua dari **48 jam**.
   * **Pengecualian:** Artikel manual (`is_manual = true`), artikel yang sedang di-*pin* (`is_pinned = true`), dan artikel yang sedang di-*hide* (`is_hidden = true`, ditahan hingga 30 hari) **tidak boleh** dihapus oleh pembersihan 7 hari ini agar status moderasi tetap terjaga.

---

## 7. Prioritas Pengembangan (Roadmap Implementasi)

* **Fase 1 — Fondasi & Data:** Inisialisasi proyek Laravel Rust + SQLite, pembuatan skema migrasi tabel, serta *seeder* akun `rasya` & `rasky` beserta 7 kategori bawaan.
* **Fase 2 — Mesin RSS & Scheduler:** Pembuatan layanan *fetch* & *parsing* RSS paralel, deduplikasi, filter *blacklist*, dan penjadwalan 15 menit + *auto-cleanup* 7 hari.
* **Fase 3 — Dashboard Admin:** Implementasi login, manajemen akun admin (ubah password & tambah admin), manajemen kategori & sumber RSS, tombol *Force Sync*, kurasi (*pin/hide/blacklist*), serta form berita manual.
* **Fase 4 — Antarmuka Publik (VoiceBox):** Pembangunan Beranda, Halaman Kategori + Filter Media, Halaman `/preview/{id}` (tab baru + tracking klik), Pencarian, dan Bookmark Lokal sesuai penuh aturan desain VoiceBox.