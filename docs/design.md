# MaGear — Design System & UI/UX Specification

> Dokumen panduan desain visual, sistem komponen, dan tata letak antarmuka untuk **MaGear** (Windows, Android, dan Landing Page).
>
> **Status:** Draft v1.1 (Synced with Architecture v2.2 — Windows-Only Local Archive)  
> **Tanggal:** 2 Januari 2027  
> **Referensi Gaya:** Flat, Clean, Functional (`@magear_clean_ui`)

------------------------------------------------------------------------

## 1. Filosofi Desain

Antarmuka **MaGear** dirancang agar terasa ringan, cepat, dan bebas distraksi—mencerminkan prinsip produk *"Management, not editing"*.

1.  **Clarity over Decoration:** Gunakan gaya datar (*flat UI*) dengan batas tipis (`1px`) dan ruang kosong yang lega. Hindari bayangan berat (*drop shadow* tebal), gradien mencolok, atau elemen 3D.
2.  **High-Contrast Navigation:** Pisahkan area navigasi (*Deep Navy*) dengan area kerja utama (*Crisp White / Soft Slate*) agar pengguna fokus pada kalender dan jadwal konten.
3.  **Status-First Visibility:** Status publikasi per platform (`Published`, `Scheduled`, `Failed`) serta status penyimpanan (`Cloud R2` vs `Local Archive Verified`) harus langsung terbaca sekilas.
4.  **Cross-Platform Parity:** Windows dan Android berbagi bahasa visual, warna, dan ikon yang sama, dengan penyesuaian ergonomis pada pola navigasi.

------------------------------------------------------------------------

## 2. Identitas Visual & Palet Warna

### 2.1 Brand & Surface Colors

| Peran | Nama Warna | Hex | Penggunaan |
| :--- | :--- | :--- | :--- |
| **Primary Brand / CTA** | Vibrant Orange | `#F9572A` | Tombol utama (`+ New Post`), indikator aktif, *progress bar* R2, aksen logo |
| **Primary Hover** | Deep Orange | `#E0461B` | Status *hover* tombol utama |
| **Sidebar / Dark Surface** | Deep Navy | `#141B29` | Sidebar desktop, *header* gelap, teks judul utama |
| **Sidebar Active Item** | Slate Navy | `#232D3F` | Latar menu navigasi yang sedang aktif |
| **Main Canvas** | Crisp White | `#FFFFFF` | Latar utama area kerja, kartu konten, modal |
| **Secondary Surface** | Soft Slate | `#F4F6F9` | Latar *container* sekunder, sel kalender non-aktif, *input* |
| **Border / Divider** | Cool Gray | `#E2E8F0` | Garis tepi `1px` pada kartu, tabel, dan *grid* kalender |

### 2.2 Text Colors

| Peran | Hex | Penggunaan |
| :--- | :--- | :--- |
| **Text Primary** | `#0F172A` | Judul halaman, nama konten, angka metrik |
| **Text Secondary** | `#475569` | Label, deskripsi, *timestamp*, teks *placeholder* |
| **Text Muted** | `#94A3B8` | Teks *footer*, versi aplikasi, metadata minor |
| **Text on Dark** | `#F8FAFC` | Teks menu di *sidebar* Deep Navy |

### 2.3 Semantic & Status Badges (Pastel)

Gunakan kombinasi latar pastel dengan teks kontras tinggi untuk status *publishing* dan *archive*:

*   **Published / Verified Archive / Synced:** Background `#DCFCE7`, Text `#166534`
*   **Scheduled / Pending / Processing:** Background `#FEF3C7`, Text `#92400E`
*   **Failed / Action Required / Token Expired:** Background `#FEE2E2`, Text `#991B1B`
*   **Draft / Cancelled / Local Only:** Background `#F1F5F9`, Text `#334155`

------------------------------------------------------------------------

## 3. Tipografi

Menggunakan **Inter** sebagai font utama lintas platform (dengan *fallback* `system-ui, -apple-system, sans-serif`).

| Gaya | Ukuran | Weight | Line Height | Penggunaan |
| :--- | :--- | :--- | :--- | :--- |
| **H1 / Page Title** | `24px` | Bold (`700`) | `32px` | Judul layar (misal: *Content Calendar*) |
| **H2 / Section** | `18px` | SemiBold (`600`) | `26px` | Judul bulan, judul kartu metrik, modal |
| **H3 / Card Title** | `14px` | SemiBold (`600`) | `20px` | Judul post, nama akun sosial |
| **Body** | `14px` | Regular (`400`) | `20px` | Caption, deskripsi, teks pengaturan |
| **Caption / Meta** | `12px` | Medium (`500`) | `16px` | Jam tayang, status *badge*, ukuran file |
| **Monospace** | `12px` | Regular (`400`) | `16px` | Checksum (SHA-256), versi app, ID job |

------------------------------------------------------------------------

## 4. Layout, Spacing, & Radius

*   **Base Grid:** Kelipatan `4px` (`4, 8, 12, 16, 20, 24, 32px`).
*   **Border Radius:**
    *   Tombol & Input: `8px`
    *   Kartu & Sel Kalender: `10px`
    *   Modal & Panel Utama: `12px`
    *   Badge / Pill: `6px` atau `9999px` (full pill)
*   **Borders:** Gunakan `1px solid #E2E8F0` sebagai pemisah utama, bukan *box-shadow*.

------------------------------------------------------------------------

## 5. Adaptasi Platform: Windows vs Android

### 5.1 Windows Desktop (Tauri 2)
*   **Navigasi:** *Fixed Left Sidebar* selebar `240px` berwarna `#141B29`.
    *   Atas: Logo **MaGear** + tombol utama `+ New Post` (`#F9572A`).
    *   Tengah: Menu (*Dashboard*, *Content Studio*, *Calendar*, *Media Library*, *Local Archive*, *Accounts*, *Settings*, dan *Admin* khusus role `admin`).
    *   Bawah: Profil user, status koneksi Supabase, dan indikator *Free Tier / Cloud Connected*.
*   **Area Kerja:** Header atas berisi judul halaman, *search bar*, filter platform, dan *widget* ringkasan **Cloud Storage (R2)** & **Local Archive**.

### 5.2 Android (Tauri 2)
*   **Navigasi:** *Bottom Navigation Bar* (4 tab utama: *Calendar*, *Studio*, *Library*, *More/Settings*) dengan *Floating Action Button (FAB)* oranye (`#F9572A`) untuk `+ New Post`. Menu **Local Archive** disembunyikan di Android.
*   **Header:** Kompak dengan judul halaman, filter platform, dan tombol menu laci (*drawer*) untuk *Accounts* serta *Admin Dashboard* (khusus role `admin`).
*   **Kalender Mobile:** Default menggunakan tampilan **List** atau **Week** agar mudah digulir dengan satu tangan, dengan opsi pindah ke *Month*.

------------------------------------------------------------------------

## 6. Spesifikasi Layar Utama

### 6.1 Login & Auth Screen
*   Kartu login terpusat di atas latar `#F4F6F9`.
*   Logo MaGear, input Email/Password, dan tombol OAuth (jika diaktifkan).
*   Indikator status saat menunggu *deep link callback* (`magear://callback`).
*   **Footer Atribusi (Wajib):** Teks halus di bagian bawah:
    > *"MaGear adalah proyek gratis & open-source (GNU AGPL-3.0). Sumber resmi hanya di GitHub. Jangan membeli aplikasi ini dari pihak lain."*

### 6.2 Content Calendar (Layar Utama)
*   **Top Bar:** Switcher tampilan (`Month`, `Week`, `Day`, `List`), navigasi bulan (`< Today >`), pencarian, dan filter platform (`All`, `Instagram`, `TikTok`, `YouTube`).
*   **Storage Health Widget:** Kartu ringkas di kanan atas yang menampilkan:
    *   *Cloud Storage (R2):* Progress bar oranye (misal `1.4 GB / 10 GB Free Tier`) + keterangan *Auto-Cleanup: 30 Days*.
    *   *Local Archive (Khusus Windows):* Total ukuran terverifikasi (misal `42.8 GB Verified • 24 items`) + indikator hijau *All Synced*. Di **Android**, bagian ini diganti indikator mode *Cloud Auto-Cleanup* (tanpa arsip lokal) serta peringatan jika perangkat Windows tidak aktif lama.
*   **Grid Kalender:** Setiap kartu jadwal menampilkan ikon platform, jam tayang, judul/potongan caption, *thumbnail* media asli, dan *badge* status (`Published`, `Scheduled`, `Verified Archive`).

### 6.3 Content Studio (Create / Edit Post)
*   **Layout 2 Kolom (Desktop) / Bertumpuk (Android):**
    *   *Kiri:* Area pemilihan file media asli (drag & drop / pilih dari Media Library), input Caption, Hashtag, dan Catatan internal.
    *   *Kanan:* Pilihan akun target (Instagram, TikTok, YouTube), pemilih tanggal & waktu dengan label *timezone* eksplisit, serta panel **Pre-flight Validation** (memeriksa format/ukuran/durasi sesuai aturan platform tanpa mengubah file).

### 6.4 Media Library & Local Archive
*   **Media Library (Windows & Android):** Menampilkan daftar media asli dengan filter: `In Cloud (R2)`, `Archived Locally`, `Pending Cleanup`, `Cloud Deleted`.
*   Setiap item menampilkan nama file, ukuran, *checksum* singkat, sisa hari retensi, serta tombol aksi yang sesuai platform:
    *   **Windows:** **Archive Now**, **Exclude from Auto-Archive**, dan **Download Original**.
    *   **Android:** **Download Original** (manual sebelum masa retensi habis) + label transparan bahwa arsip lokal otomatis hanya tersedia di Windows.
*   **Local Archive (Khusus Windows):** Menampilkan lokasi folder arsip lokal (path Windows), daftar item terverifikasi, peringatan jika ruang disk rendah, dan tombol verifikasi ulang checksum.

### 6.5 Accounts & Settings
*   **Accounts:** Daftar akun IG, TikTok, dan YouTube dengan status koneksi, tanggal kedaluwarsa token, dan tombol *Reconnect OAuth*.
*   **Settings:**
    *   *Auto-Archive & Cleanup:* Di **Windows**, toggle *Auto-Archive* aktif/nonaktif, pilihan retensi (`7/14/30/60/90 hari`), dan pemilihan folder arsip lokal. Di **Android**, tampilkan pengaturan retensi, indikator `cloud_cleanup_mode`, dan pemberitahuan transparan bahwa *auto-archive* hanya berjalan di Windows (file di R2 otomatis dibersihkan setelah masa retensi berakhir).
    *   *Updates:* Tombol **Check for Updates** (menampilkan *changelog* dari `GET /v1/release-info` dan tombol *auto-update* di Windows).
    *   *Privacy & Telemetry:* Penjelasan transparan + toggle **Anonymous Telemetry** (`On/Off`).
    *   *About & License:* Versi aplikasi, link GitHub resmi, dan ringkasan lisensi **GNU AGPL-3.0 (`AGPL-3.0-only`)**.

### 6.6 Admin Dashboard (Khusus Role `admin`)
*   **KPI Cards:** Total Pengguna Resmi, Distribusi OS (Windows vs Android), dan Total *Instance* Aktif (*Official Binary* vs *Local Source/Self-Hosted*).
*   **Release Announcements Manager:** Form sederhana untuk membuat/mengaktifkan pengumuman versi & fitur baru yang otomatis muncul di aplikasi pengguna.

### 6.7 Landing Page & Portal Download (`apps/web`)
*   Menggunakan palet warna yang sama (`#141B29`, `#F9572A`, `#FFFFFF`).
*   **Hero Section:** Logo MaGear, *tagline* singkat, cuplikan antarmuka aplikasi, dan 2 tombol utama: **Download Windows (.exe)** & **Download Android (.apk)** (otomatis mengambil versi terbaru dari GitHub Releases) + tombol sekunder **View on GitHub**.
*   **Feature Highlights:** 3–4 kartu ringkas (*Multi-Platform Scheduling*, *Original Media Only*, *Local-First Auto Archive*, *Free & Open-Source*).
*   **Tutorial Section:** Panduan langkah demi langkah instalasi Windows, instalasi APK Android, dan cara *self-hosting* dari *source code*.

------------------------------------------------------------------------

## 7. Ikonografi & Aset

*   **Icon Library:** Gunakan **Lucide Icons** (`lucide-react`) dengan ketebalan garis seragam (`strokeWidth={1.75}` atau `2`).
*   **Platform Icons:** Gunakan ikon resmi monokrom atau berwarna standar untuk Instagram, TikTok, dan YouTube.
*   **Logo MaGear:** `logo.jpeg` saat ini berlatar terang dengan wordmark `Ma` berwarna *Deep Navy* (`#141B29`). Sebelum integrasi UI/build, siapkan varian **PNG/SVG transparan**:
    *   *Icon-only* (roda gigi + pesawat kertas) untuk *app icon* (`.ico` Windows, adaptive icon Android, favicon web).
    *   *Light-surface lockup* untuk latar `#FFFFFF`/`#F4F6F9` (layar Login, dokumen).
    *   *Dark-surface lockup* (teks `Ma` diubah ke `#F8FAFC`) untuk *sidebar* Deep Navy `#141B29` dan bagian gelap Landing Page.
