MaGear — Architecture

Dokumen arsitektur teknis untuk MaGear, aplikasi open-source manajemen dan publikasi konten media sosial lintas platform.

Status: Draft arsitektur v2.2 (Synced & Hardened — Windows-Only Local Archive)

Tanggal: 2 Januari 2027

Lisensi: GNU AGPL-3.0 (`AGPL-3.0-only`)

Target awal: MVP dengan biaya infrastruktur Rp0 selama pemakaian berada dalam kuota free tier.

1. Ringkasan Produk

MaGear (Manage + Gear) adalah aplikasi open-source untuk mengelola akun, konten, media, kalender, penjadwalan, dan publikasi ke Instagram, TikTok, serta YouTube melalui API resmi masing-masing platform.

Aplikasi ini bukan editor video. Ruang lingkupnya adalah content management dan automated publishing. File foto/video disimpan dalam bentuk asli; sistem tidak melakukan editing, rendering, encoding, transcoding, atau kompresi media.

Luaran (Deliverables) Proyek

Aplikasi Windows & Android (Tauri 2): Aplikasi utama dengan feature parity untuk manajemen konten, login, penjadwalan, dan pemantauan status publikasi. Khusus fitur Local Auto-Archive hanya tersedia di Windows.

Landing Page & Portal Download (apps/web): Situs promosi untuk pengenalan MaGear, tutorial instalasi/penggunaan, tautan repositori GitHub, dan tombol unduh installer terbaru langsung dari GitHub Releases.

Cloud Backend (workers/api): API serverless Rust di Cloudflare Workers untuk OAuth, penjadwalan cloud, publishing engine, update checker, dan anonymous telemetry.

Admin Dashboard: Antarmuka khusus maintainer (peran admin) untuk memantau metrik pengguna resmi, distribusi OS, serta statistik instance lokal/self-hosted secara anonim.

Fitur Utama

Menghubungkan akun media sosial melalui OAuth.

Autentikasi pengguna lintas perangkat (Windows & Android) dengan sinkronisasi data.

Mengelola konten, caption, hashtag, media, dan status.

Menyusun kalender konten dan jadwal publikasi.

Mempublikasikan konten ke beberapa platform secara independen.

Memantau status dan riwayat publikasi per platform.

Menyimpan media sementara di Cloudflare R2.

Windows: Mengarsipkan media lama ke perangkat lokal secara otomatis dan menghapus salinan cloud setelah checksum diverifikasi.

Android: Pembersihan otomatis salinan cloud (R2) setelah masa retensi berakhir tanpa mengunduh arsip ke HP (menghemat baterai & memori HP).

Notifikasi pembaruan versi & fitur baru (Update & Changelog Checker) untuk pengguna resmi maupun self-hosted.

Auto-update bawaan untuk versi Windows (tauri-plugin-updater).

Prinsip Desain

Management, not editing: media dipertahankan dalam bentuk asli.

Cloud scheduling: publikasi terjadwal tidak bergantung pada aplikasi pengguna yang terus terbuka.

Desktop-only local archive: pengarsipan lokal otomatis hanya berjalan di Windows agar tidak membebani baterai, background execution, dan storage HP Android.

Provider-specific publishing: setiap platform memiliki adapter dan aturan publikasi sendiri.

Idempotent operations: retry tidak boleh menyebabkan publikasi atau penghapusan ganda.

Free-tier aware: desain awal meminimalkan layanan berbayar dan pekerjaan komputasi yang tidak diperlukan.

Security by default: token OAuth dan secret hanya berada di lingkungan backend.

Transparent Open-Source: tidak ada pelacakan tersembunyi (no spyware); telemetry bersifat anonim, terbuka di kode sumber, dan dapat dimatikan (opt-out).

2. Keputusan Teknologi

Area

Teknologi

Tanggung Jawab

Windows application

Tauri 2 + tauri-plugin-updater

Shell aplikasi desktop Windows, local archive, & auto-update

Android application

Tauri 2

Shell aplikasi Android (tanpa local auto-archive)

Shared App UI

React + TypeScript + Vite

Antarmuka lintas platform (Windows & Android)

Native application core

Rust

Akses filesystem, deep link, checksum (Windows), dan logika lokal

Landing Page & Docs

React + Vite (Static Build)

Promosi, tutorial download, link GitHub, & integrasi GitHub Releases (berbagi stack Tailwind/Lucide dengan `apps/client`)

Web hosting

Cloudflare Pages / Vercel Hobby

Hosting statis untuk Landing Page & Docs

Cloud API

Rust + Cloudflare Workers (workers-rs)

API serverless, OAuth, publishing, update checker, & telemetry

Scheduler

Cloudflare Workers Cron Triggers

Memicu pemeriksaan job terjadwal & cloud cleanup

Database

Supabase PostgreSQL

Data utama aplikasi, job, metrik admin, & pengumuman rilis

Authentication

Supabase Auth

Autentikasi pengguna lintas Windows & Android

Object storage

Cloudflare R2

Penyimpanan media sementara

CI/CD & Distribution

GitHub Actions & GitHub Releases

Pemeriksaan kode, build .exe/.msi/.apk, dan distribusi rilis

Catatan Keputusan Backend Rust

Rust tetap digunakan untuk cloud backend. Cloudflare Workers menjalankan kode melalui runtime Workers/WebAssembly, bukan sebagai server Linux biasa.

Implementasi Rust menggunakan pendekatan yang kompatibel dengan Workers dan workers-rs. Jangan mengasumsikan aplikasi Axum biasa dapat dijalankan tanpa adaptasi. Library yang membutuhkan API OS, thread, proses native, atau fitur sistem operasi tertentu mungkin tidak kompatibel.

Untuk itu:

Gunakan API runtime Workers untuk request, environment binding, dan scheduled event.

Pisahkan domain logic Rust dari adapter runtime.

Hindari dependency native yang tidak kompatibel dengan target Wasm (mis. OpenSSL, tokio full runtime, atau filesystem API). Gunakan kriptografi pure-Rust yang Wasm-compatible (mis. `aes-gcm` / Web Crypto API runtime Workers).

Jangan membuat proses worker permanen atau mengandalkan daemon yang terus hidup.

Pastikan `crates/*` tetap *target-agnostic* dan Wasm-safe agar dapat dipakai bersama oleh `workers/api` (`wasm32-unknown-unknown`) dan `apps/client/src-tauri` (Windows native & Android NDK) dalam satu Cargo workspace.

Evaluasi kompatibilitas dependency sebelum memilih framework HTTP.

Jika kebutuhan runtime atau batas free tier tidak lagi mencukupi, backend dapat dipindahkan ke hosting container/VPS tanpa mengubah domain model dan kontrak API secara besar-besaran.

3. Arsitektur Tingkat Tinggi

flowchart TD
    USER["User"]
    ADMIN["Admin (Maintainer)"]
    LANDING["Landing Page & Docs<br/>Cloudflare Pages / Vercel"]
    GH["GitHub Releases<br/>(.exe / .msi / .apk)"]
    CLIENT["MaGear Client (Tauri 2)<br/>Windows (Archive) & Android (No Archive)"]
    LOCAL["Self-Hosted / Local Source<br/>(Open-Source User)"]
    API["Cloudflare Workers<br/>Rust API"]
    CRON["Cloudflare Cron Trigger"]
    DB[("Supabase<br/>Auth + PostgreSQL")]
    R2[("Cloudflare R2<br/>Original Media")]
    SOCIAL["Instagram / TikTok / YouTube"]

    USER --> LANDING
    LANDING -.->|Fetch latest installer| GH
    USER --> CLIENT
    ADMIN --> CLIENT
    CLIENT --> API
    CLIENT --> DB
    LOCAL -.->|Update Check & Opt-out Telemetry| API
    API --> DB
    API --> R2
    CRON --> API
    API --> SOCIAL
    SOCIAL --> API


Tanggung Jawab Komponen

Landing Page & Docs (apps/web)

Menyajikan halaman pengenalan produk, fitur utama, dan tautan repositori GitHub.

Menyediakan panduan/tutorial instalasi untuk Windows, Android, dan self-hosting.

Mengambil tautan unduhan installer terbaru secara dinamis dari GitHub Releases API.

Tidak berfungsi sebagai Web Dashboard dan tidak menangani data/media pengguna.

MaGear Client — Windows & Android (Tauri 2)

Menyediakan UI manajemen konten yang seragam antara Windows dan Android.

Menangani login dan OAuth callback via Deep Linking (magear://callback).

Memilih file dari perangkat dan mengunggah media ke R2 melalui signed upload URL.

Khusus Windows: Mengunduh media untuk arsip lokal, memverifikasi checksum, dan mengirim konfirmasi arsip ke backend sebelum R2 dibersihkan.

Khusus Android: Tidak menjalankan background archive maupun menyimpan arsip lokal; hanya menampilkan status penyimpanan cloud dan tombol unduh manual jika sewaktu-waktu dibutuhkan sebelum masa retensi habis.

Mengecek pembaruan versi & pengumuman fitur baru secara berkala.

Cloudflare Workers

Menyediakan endpoint API utama, callback OAuth, dan publishing engine.

Menjalankan scheduled task melalui Cron Trigger (publikasi & cloud cleanup).

Menyediakan endpoint publik `GET /v1/release-info` (murni read-only & cacheable di edge) untuk update checker/changelog, serta `POST /v1/telemetry/heartbeat` terpisah untuk anonymous telemetry.

Menyediakan endpoint khusus admin untuk metrik pemantauan.

Tidak melakukan video transcoding atau editing.

Supabase

Menjadi sumber kebenaran data aplikasi, autentikasi, jadwal, status publikasi, dan metadata media.

Menyimpan data anonymous telemetry, daftar pengumuman rilis, dan peran admin.

Cloudflare R2

Menyimpan file media asli sementara selama masa retensi.

Menyediakan akses upload/download langsung ke client melalui S3-compatible presigned URL (SigV4 menggunakan `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, dan `R2_SECRET_ACCESS_KEY`). Binding native Workers `MEDIA_BUCKET` digunakan untuk operasi server-side seperti pembacaan streaming dan penghapusan objek (karena binding native tidak menyediakan helper presigned URL bawaan).

4. Repository Structure

Struktur monorepo yang disarankan:

magear/
├── apps/
│   ├── client/                         # Aplikasi utama Windows & Android (Tauri 2)
│   │   ├── src/
│   │   │   ├── app/
│   │   │   ├── components/
│   │   │   ├── features/
│   │   │   │   ├── auth/
│   │   │   │   ├── dashboard/
│   │   │   │   ├── accounts/
│   │   │   │   ├── content-studio/
│   │   │   │   ├── calendar/
│   │   │   │   ├── publishing/
│   │   │   │   ├── media-library/
│   │   │   │   ├── archive/            # Aktif khusus di Windows
│   │   │   │   ├── admin/              # Admin Dashboard (khusus role admin)
│   │   │   │   └── settings/           # Termasuk toggle telemetry & About/License
│   │   │   ├── lib/
│   │   │   │   ├── api/
│   │   │   │   ├── supabase/
│   │   │   │   ├── telemetry/
│   │   │   │   └── tauri/
│   │   │   └── styles/
│   │   └── src-tauri/
│   │       ├── src/
│   │       │   ├── commands/
│   │       │   ├── filesystem/
│   │       │   ├── archive/            # Dikompilasi/aktif untuk target Windows
│   │       │   ├── deep_link/
│   │       │   └── main.rs
│   │       ├── capabilities/
│   │       └── tauri.conf.json
│   │
│   └── web/                            # Landing Page, Docs, & Tutorial Download
│       ├── src/
│       │   ├── pages/
│       │   ├── components/
│       │   └── docs/
│       └── package.json
│
├── workers/
│   └── api/
│       ├── src/
│       │   ├── routes/
│       │   ├── auth/
│       │   ├── oauth/
│       │   ├── accounts/
│       │   ├── content/
│       │   ├── media/
│       │   ├── publishing/
│       │   ├── providers/
│       │   │   ├── instagram/
│       │   │   ├── tiktok/
│       │   │   └── youtube/
│       │   ├── archive/
│       │   ├── scheduler/
│       │   ├── releases/               # Update checker & changelog
│       │   ├── telemetry/              # Anonymous telemetry ingestion
│       │   ├── admin/                  # Aggregated metrics untuk admin
│       │   ├── security/
│       │   └── lib.rs
│       ├── Cargo.toml
│       └── wrangler.toml
│
├── crates/
│   ├── domain/
│   ├── provider-contracts/
│   └── shared-types/
│
├── supabase/
│   ├── migrations/
│   └── seed.sql
│
├── docs/
│   ├── architecture.md
│   ├── design.md
│   ├── provider-capabilities.md
│   ├── security.md
│   ├── telemetry-and-privacy.md        # Penjelasan transparan soal telemetry
│   ├── deployment.md
│   └── data-retention.md
│
├── .github/
│   └── workflows/
│       ├── checks.yml
│       ├── windows-build.yml
│       └── android-build.yml
│
├── LICENSE                             # GNU AGPL-3.0
├── .env.example
├── Cargo.toml
├── package.json
├── pnpm-lock.yaml
└── README.md


5. Domain dan Modul Utama

5.1 Auth & Deep Linking (Windows & Android)

Login menggunakan Supabase Auth (Email/Password atau OAuth).

Aplikasi Windows dan Android mendaftarkan Custom URL Scheme (magear://callback) menggunakan plugin deep link Tauri 2 agar alur login OAuth dan koneksi akun media sosial dapat kembali dengan mulus ke aplikasi.

Menampilkan pemberitahuan atribusi dan lisensi singkat di footer layar login serta halaman About.

5.2 Accounts

Menghubungkan akun sosial melalui OAuth.

Menampilkan status koneksi, memperbarui, atau mencabut koneksi.

Menangani token kedaluwarsa dan kebutuhan re-authentication.

5.3 Content Management

Membuat, membaca, memperbarui, dan menghapus draft (caption, hashtag, media, catatan).

Mengatur target platform dan jadwal publikasi.

Memvalidasi persyaratan dasar sebelum publikasi.

5.4 Media Library

Memilih file lokal dan meminta signed upload URL dari backend.

Mengunggah file asli langsung dari client ke R2 tanpa mengubah isi file.

Menyimpan metadata file di Supabase (original_filename, mime_type, file_size, checksum, dimensi/durasi opsional, cloud_storage_key, storage_status).

5.5 Publishing & Calendar

Membuat satu target publikasi per platform/akun tujuan dan memprosesnya secara independen.

Menampilkan jadwal konten dengan timezone eksplisit (disimpan UTC di database, ditampilkan sesuai timezone pengguna).

Menangani retry untuk kegagalan sementara dan menandai kegagalan permanen.

5.6 Archive & Cloud Cleanup

Menentukan media yang memenuhi masa retensi (default 30 hari setelah seluruh target berhasil dipublikasikan).

Menerapkan kebijakan pembersihan R2 sesuai perangkat pengguna (arsip lokal terverifikasi di Windows, atau auto-delete langsung untuk pengguna khusus Android).

6. Open-Source, Lisensi, Telemetry Anonim, & Update Checker

6.1 Lisensi & Perlindungan Karya

MaGear dirilis di bawah lisensi GNU AGPL-3.0 (LICENSE di root repo, disinkronkan di package.json dan Cargo.toml).

Siapa pun bebas mempelajari, memakai, dan memodifikasi kode sumber, namun wajib mencantumkan atribusi asli dan membuka kode sumber modifikasinya di bawah lisensi yang sama jika didistribusikan atau dijalankan sebagai layanan jaringan.

Pesan Atribusi di UI: Halaman About/Settings dan footer login mencantumkan keterangan bahwa MaGear adalah proyek gratis dan terbuka dari repositori resmi, sebagai pengingat agar pengguna tidak tertipu oleh pihak yang menjual ulang aplikasi ini.

6.2 Update Checker & Pengumuman Fitur Baru

Untuk memberi tahu pengguna (baik pengguna installer resmi maupun pengguna yang menjalankan source code secara lokal/self-hosted) jika ada versi atau fitur baru:

Aplikasi memanggil endpoint GET /v1/release-info ke Upstream Info URL milik maintainer saat aplikasi dibuka (dengan caching lokal agar tidak membebani kuota Worker).

Response berisi versi terbaru, daftar fitur baru (changelog), pengumuman penting, dan tautan GitHub Releases.

Di Windows, tauri-plugin-updater memanfaatkan informasi ini untuk menawarkan pembaruan otomatis.

Konfigurasi Upstream Info URL (`VITE_MAGEAR_UPSTREAM_INFO_URL`) dipisahkan dari konfigurasi database/storage inti agar pengguna self-hosted tetap bisa menerima info fitur baru meski memakai Supabase/R2 sendiri.

6.3 Transparent Anonymous Telemetry (No Spyware)

MaGear tidak mengumpulkan data pribadi, IP permanen, email, konten, atau daftar akun sosial dari pengguna lokal/self-hosted.

Data yang dikirim (jika aktif) melalui `POST /v1/telemetry/heartbeat` (terpisah dari `GET /v1/release-info` agar `GET` tidak membawa body dan tetap cacheable di CDN/edge):

instance_id: UUID acak yang dibuat sekali secara lokal per instalasi.

app_version: Versi MaGear yang dijalankan.

os: windows atau android.

run_mode: official_binary (installer rilis resmi) atau local_source (dijalankan dari source code / self-hosted).

Kontrol Pengguna (Opt-Out):

Didokumentasikan secara terbuka di README.md dan docs/telemetry-and-privacy.md.

Dapat dimatikan kapan saja melalui environment variable `VITE_MAGEAR_TELEMETRY=false` atau toggle di menu Settings.

Jika dimatikan, aplikasi tidak memanggil `/v1/telemetry/heartbeat`, namun tetap dapat mengambil info pembaruan fitur dari `GET /v1/release-info`.

6.4 Admin Dashboard

Khusus untuk akun dengan role = 'admin' di tabel profiles:

Menampilkan ringkasan pengguna terdaftar (versi cloud resmi) dan rasio perangkat Windows vs Android.

Menampilkan agregasi instance aktif dari anonymous telemetry (berapa banyak instalasi resmi vs local/self-hosted, serta distribusi versi yang dipakai).

Antarmuka sederhana untuk mempublikasikan pengumuman fitur baru (changelog) yang akan dibaca oleh endpoint /v1/release-info.

7. Alur Upload Media & Publishing

Alur Upload Media

sequenceDiagram
    participant U as User
    participant C as MaGear Client (Tauri)
    participant API as Cloudflare Worker
    participant R2 as Cloudflare R2
    participant DB as Supabase

    U->>C: Pilih foto/video
    C->>API: Request signed upload URL
    API->>DB: Validasi user dan buat metadata awal
    API-->>C: Signed upload URL + media ID
    C->>R2: Upload file asli
    R2-->>C: Upload result
    C->>API: Konfirmasi upload + checksum
    API->>DB: Simpan status uploaded dan metadata
    API-->>C: Upload selesai


Alur Publishing

flowchart TD
    A["User membuat konten"] --> B["Upload media ke R2"]
    B --> C["Simpan konten dan target platform"]
    C --> D["Atur jadwal"]
    D --> E["Status Scheduled"]
    E --> F["Cron Trigger"]
    F --> G["Claim job secara atomik"]
    G --> H["Validasi akun, token, media, dan platform"]
    H --> I["Provider adapter"]
    I --> J{"Hasil provider"}
    J -->|Sukses| K["Simpan provider post ID dan URL"]
    J -->|Transient error| L["Retry dengan exponential backoff"]
    J -->|Permanent error| M["Status Failed / Action Required"]
    K --> N["Update target Published"]


Status yang Disarankan

Content: draft, scheduled, publishing, published, partially_published, failed, cancelled.

Per target publikasi: pending, processing, published, retry_wait, failed, action_required, cancelled.

Status agregat konten dihitung dari status seluruh target agar informasi per platform tidak hilang.

8. Provider Integration

Adapter terpisah per platform di workers/api/src/providers/:

Instagram: Menggunakan Instagram Graph API. Memeriksa jenis akun yang didukung, izin, dan menyediakan akses URL media sementara jika dibutuhkan platform.

TikTok: Menggunakan TikTok Content Posting API. Memisahkan Direct Post dan Upload for Inbox sesuai status audit/approval aplikasi.

YouTube: Menggunakan YouTube Data API dengan dukungan resumable upload dan pemeriksaan kuota serta status channel.

OAuth Redirect di Mobile & Desktop: Callback provider selalu diarahkan dulu ke HTTPS endpoint Worker (`GET /v1/oauth/:platform/callback`). Endpoint ini merender halaman HTML transit ringan yang mencoba auto-redirect ke `magear://callback` sekaligus menyediakan tombol fallback **"Open MaGear"** apabila browser mobile / Chrome Custom Tabs memblokir redirect otomatis ke custom scheme.

Aturan Media Lintas Provider:

Tidak ada encoding/transcoding.

Jangan memuat file besar ke memori Worker (batas memori 128 MB & batas CPU time 10 ms di Workers Free). Untuk Instagram/TikTok yang mendukung *pull from URL*, kirimkan presigned read URL R2 sementara. Untuk YouTube resumable upload, wajib gunakan *zero-copy streaming pass-through* dari `MEDIA_BUCKET` ke endpoint upload YouTube (tanpa buffering ke `Vec<u8>`), atau catat kebutuhan batas ukuran/timeout yang aman di dokumen `provider-capabilities.md`.

Validasi pre-flight per platform sebelum penjadwalan/publikasi (termasuk aturan multi-media pada `post_media`):
- **Instagram:** 1 foto, 1 video/reel, atau carousel sesuai batas platform.
- **TikTok:** 1 video atau photo mode sesuai scope/audit aplikasi.
- **YouTube:** tepat 1 file video (carousel tidak didukung).

Validasi format, ukuran, durasi, dan rasio sebelum publikasi; jika tidak memenuhi syarat, tampilkan pesan yang jelas ke pengguna.

9. Automatic Media Archiving & Cloud Cleanup

Mengurangi penggunaan storage R2 agar tetap berada di kuota free tier dengan membersihkan media lama yang sudah selesai dipublikasikan. Yang dihapus hanya salinan media sementara di R2, sedangkan postingan yang sudah tayang di sosmed serta metadata/riwayat di Supabase tetap utuh.

Kebijakan Retensi & Mode Cleanup

Default masa retensi adalah 30 hari setelah seluruh target publikasi wajib berstatus published (dapat diatur 7/14/30/60/90 hari).

Sistem membedakan alur pembersihan R2 berdasarkan perangkat yang dimiliki pengguna:

Mode 1 — Windows Auto-Archive (Pengguna memiliki perangkat Windows aktif / archive_capable = true):

Media yang jatuh tempo retensi akan masuk antrean media_archive_jobs.

Aplikasi Windows mengunduh file asli ke folder lokal pilihan pengguna, memverifikasi ukuran dan checksum, lalu mengirim konfirmasi ke backend.

Salinan di R2 hanya dihapus setelah verifikasi lokal Windows berhasil.

Jika pengguna memakai Windows dan Android secara bersamaan, Android tidak akan memicu penghapusan R2 mendahului arsip Windows.

Edge Case — Perangkat Windows Tidak Aktif (*Stale Device*): Jika seluruh perangkat Windows milik pengguna tidak terlihat (`last_seen_at`) selama lebih dari 14 hari sejak media jatuh tempo retensi, aplikasi menampilkan peringatan jelas di Android/Windows serta pengingat batas kuota R2. Penghapusan otomatis tanpa arsip **tidak** dilakukan diam-diam; pengguna dapat memilih beralih ke mode `auto_delete_only` atau mengecualikan/mengarsipkan media secara manual.

Mode 2 — Auto-Delete Tanpa Arsip Lokal (Pengguna khusus Android / fitur arsip dimatikan):

Aplikasi Android tidak melakukan auto-archive untuk menjaga kesehatan baterai, menghindari pembatasan background execution OS, dan menghemat penyimpanan HP (lagipula file asli umumnya sudah ada di galeri HP saat diunggah).

Setelah masa retensi berakhir dan seluruh target publikasi sudah published, Cron Trigger langsung menghapus salinan sementara di R2 secara aman dan idempoten.

UI Android menampilkan pemberitahuan transparan bahwa auto-archive hanya tersedia di Windows dan file di R2 akan otomatis dibersihkan setelah masa retensi berakhir.

10. Data Model

Tabel inti di Supabase PostgreSQL:

profiles: id, display_name, role (user | admin), timezone, retention_days, cloud_cleanup_mode (archive_then_delete | auto_delete_only), created_at, updated_at.

social_accounts: id, user_id, platform, provider_account_id, account_name, account_type, connection_status, created_at, updated_at.

oauth_credentials: id, social_account_id, access_token_ciphertext, refresh_token_ciphertext, expires_at, scopes, updated_at. (Terenkripsi; kunci tidak disimpan di database atau client).

media_assets: id, user_id, original_filename, mime_type, file_size, checksum, width, height, duration_seconds, cloud_storage_key, storage_status, retention_until, local_archive_status, archived_at, cloud_deleted_at, auto_archive_excluded, created_at.

posts: id, user_id, caption, content_status, scheduled_at, timezone, published_at, created_at, updated_at.

post_media: post_id, media_asset_id, position.

post_targets: id, post_id, social_account_id, platform, target_status, provider_post_id, provider_post_url, last_error_code, last_error_message, published_at, created_at, updated_at.

publishing_jobs: id, post_target_id, run_at, status, attempt_count, next_attempt_at, locked_at, locked_by, idempotency_key, last_error, created_at, updated_at.

publishing_attempts: id, publishing_job_id, attempt_number, started_at, finished_at, result, provider_request_id, error_code, error_message.

media_archive_jobs: id, media_asset_id, user_id, target_device_id, status, attempt_count, lease_expires_at, verified_checksum, verified_file_size, requested_at, verified_at, cloud_deleted_at, last_error. (Hanya menargetkan perangkat Windows).

user_devices: id, user_id, device_name, platform (windows | android), app_version, last_seen_at, archive_capable (true khusus Windows, false untuk Android), created_at.

instance_telemetry (anonim): instance_id (UUID acak), app_version, os (windows | android), run_mode (official_binary | local_source), first_seen_at, last_seen_at.

release_announcements: id, version, title, changelog_md, download_url, is_active, published_at.

audit_logs: id, user_id, action, entity_type, entity_id, metadata, created_at.

Terapkan foreign key, index, unique constraint, dan Row Level Security (RLS) pada seluruh tabel yang diakses client.

11. Job Processing, Concurrency, & Security

Job Processing

MVP menggunakan Supabase PostgreSQL sebagai job store tanpa Redis.

Cron Trigger memanggil endpoint internal scheduler → job di-claim secara atomik menggunakan transaksi/RPC PostgreSQL (FOR UPDATE SKIP LOCKED) dengan lease/lock berbatas waktu.

Batasi jumlah job per invocation agar tetap aman di bawah batas CPU Cloudflare Workers Free.

Security Architecture

Supabase Auth untuk identitas pengguna; RLS aktif di semua tabel pengguna.

Proteksi Privilege Escalation pada `profiles.role`: policy `UPDATE` bagi user wajib mencegah perubahan kolom `role` (hanya boleh diubah via `service_role` / proses admin terkontrol).

SUPABASE_SERVICE_ROLE_KEY, provider client secrets, dan TOKEN_ENCRYPTION_KEY hanya disimpan di Cloudflare Worker secrets, tidak pernah di client atau repositori.

Validasi kepemilikan (ownership) di setiap endpoint.

Endpoint /admin/* wajib memverifikasi role = 'admin' di sisi backend.

Endpoint internal scheduler menggunakan autentikasi rahasia khusus.

Tauri capabilities menggunakan prinsip least privilege (akses filesystem untuk arsip hanya diaktifkan pada build Windows).

Jangan pernah mencatat token, signed URL, atau secret ke dalam log.

12. Deployment — Target Free Tier

Komponen

Layanan

Catatan

Landing Page & Docs

Cloudflare Pages / Vercel Hobby

Hosting statis untuk promosi & tutorial

Rust Cloud API

Cloudflare Workers Free

Rust/Wasm melalui workers-rs

Scheduler

Cloudflare Cron Triggers

Memicu publishing & retention scan

Database & Auth

Supabase Free

PostgreSQL, Auth, & RLS

Media Storage

Cloudflare R2 Free Tier

File asli sementara selama masa retensi

CI/CD

GitHub Actions

Build installer Windows & Android

Distribusi Installer

GitHub Releases

Hosting .exe/.msi & .apk + manifest updater

Contoh .env.example

# Frontend / Client (Publik)
VITE_SUPABASE_URL=
VITE_SUPABASE_ANON_KEY=
VITE_API_BASE_URL=
VITE_MAGEAR_UPSTREAM_INFO_URL=https://api.magear.example/v1/release-info
VITE_MAGEAR_TELEMETRY=true

# Backend (Cloudflare Worker Secrets - JANGAN taruh di client)
SUPABASE_URL=
SUPABASE_ANON_KEY=
SUPABASE_SERVICE_ROLE_KEY=

R2_ACCOUNT_ID=
R2_ACCESS_KEY_ID=
R2_SECRET_ACCESS_KEY=
R2_BUCKET_NAME=

INSTAGRAM_CLIENT_ID=
INSTAGRAM_CLIENT_SECRET=
TIKTOK_CLIENT_KEY=
TIKTOK_CLIENT_SECRET=
YOUTUBE_CLIENT_ID=
YOUTUBE_CLIENT_SECRET=

TOKEN_ENCRYPTION_KEY=
SCHEDULER_INTERNAL_SECRET=
APP_BASE_URL=
OAUTH_CALLBACK_BASE_URL=


Catatan Free-Tier: Target Rp0 berlaku selama pemakaian berada dalam kuota masing-masing layanan. Perhatikan batas pause project tidak aktif di Supabase Free, batas CPU di Workers Free, dan kuota penyimpanan R2.

13. Scope dan Non-Goals

Termasuk dalam Scope

Landing Page promosi, tutorial download/instalasi, dan link GitHub.

Aplikasi Windows & Android (Tauri 2) dengan feature parity manajemen konten dan login lintas perangkat.

Multi-account management & OAuth.

Content CRUD, Media Library, Calendar, & Cloud Scheduling.

Multi-platform publishing dengan atomic claim, retry, dan idempotency.

Automatic local media archiving (khusus Windows dengan verifikasi checksum) & R2 auto-cleanup (untuk Windows maupun Android).

Update & Changelog Checker, auto-updater Windows, serta transparent anonymous telemetry (opt-out).

Admin Dashboard untuk metrik agregat dan pengelolaan pengumuman rilis.

Tidak Termasuk dalam Scope

Web Dashboard (seluruh aktivitas manajemen konten dilakukan di aplikasi Windows & Android).

Automatic local archiving di Android.

Video editor, image editor, encoding/transcoding, rendering, atau kompresi otomatis.

Pelacakan identitas pribadi pengguna self-hosted secara tersembunyi (spyware).

Pengunduhan ulang postingan dari platform sosial.

14. Roadmap Implementasi

Phase 1 — Foundation & Open-Source Setup: Setup monorepo, tambah LICENSE (GNU AGPL-3.0), setup Tauri 2 (Windows & Android), Supabase Auth + PostgreSQL, Cloudflare Worker Rust, dan R2.

Phase 2 — Content, Media, & Deep Link: CRUD konten, direct upload R2, kalender, dan deep linking login (magear://callback).

Phase 3 — Account Integration: OAuth flow Instagram/TikTok/YouTube, penyimpanan token terenkripsi, dan validasi kapabilitas provider.

Phase 4 — Publishing Engine: Publishing jobs, atomic claim, adapter provider, retry, dan riwayat publikasi.

Phase 5 — Archive (Windows) & Cloud Cleanup: Kebijakan retensi, archive jobs khusus Windows, verifikasi checksum, dan auto-delete R2 untuk mode khusus Android.

Phase 6 — Landing Page, Telemetry, & Release: Bangun apps/web (Landing Page + Tutorial + GitHub Releases), implementasi /v1/release-info, anonymous telemetry (opt-out), Admin Dashboard, auto-updater Windows, serta build CI/CD GitHub Actions.

15. Definition of Done

Arsitektur MVP MaGear dianggap siap rilis ketika:

Landing page aktif, menampilkan tutorial yang jelas, link GitHub, dan tautan unduhan otomatis dari GitHub Releases.

Pengguna dapat login dan menyinkronkan data dengan mulus di Windows dan Android.

Pengguna dapat menghubungkan akun sosial via OAuth, mengunggah file asli ke R2, dan menjadwalkan konten.

Scheduler tetap berjalan di cloud saat aplikasi ditutup, dengan status independen per platform dan retry idempoten.

Media lama berhasil diarsipkan ke perangkat Windows dengan verifikasi checksum sebelum salinan R2 dihapus; sedangkan untuk pengguna khusus Android, salinan R2 dibersihkan otomatis setelah masa retensi berakhir.

Pengguna (resmi maupun local/self-hosted) menerima notifikasi fitur baru dari /v1/release-info, dan dapat mematikan anonymous telemetry dengan mudah.

Admin dapat memantau metrik ringkas melalui Admin Dashboard.

Lisensi GNU AGPL-3.0 (`AGPL-3.0-only`) dan catatan atribusi terpasang jelas di repositori maupun UI aplikasi.
