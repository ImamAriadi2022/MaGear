# MaGear — Development Backlog (AI Agent Ready)

> **Dokumen ini dirancang sebagai panduan eksekusi bertahap untuk AI Coding Agent.**
>
> **Referensi Wajib:**
> - Arsitektur: `magear_architecture.md` (akan dipindahkan ke `docs/architecture.md` pada Fase 0)
> - Sistem Desain: `magear_design_system_ui_ux.md` (akan dipindahkan ke `docs/design.md` pada Fase 0)
> - Lisensi: `LICENSE` (`GNU AGPL-3.0-only`)
> - Aset Brand: `logo.jpeg`, `animasi_magear.gif`

---

## 🤖 Aturan Eksekusi untuk AI Agent (WAJIB DIBACA)

1. **Kerjakan Berurutan:** Jangan melompati fase sebelum *Acceptance Criteria* pada tugas prasyarat terpenuhi.
2. **Update Status:** Ubah `[ ]` menjadi `[x]` setelah tugas selesai dan lulus verifikasi.
3. **Prinsip Non-Negotiable:**
   - **No Editing/Transcoding:** Dilarang menambahkan *library* pemrosesan/kompresi video atau gambar (FFmpeg, Sharp, dll.). Media selalu disimpan dan dikirim dalam bentuk asli.
   - **Windows-Only Local Archive:** Fitur *local auto-archive* dan verifikasi *checksum* hanya dikompilasi/diaktifkan untuk target **Windows**. Target **Android** tidak boleh melakukan *background archive*.
   - **Security by Default:** `SUPABASE_SERVICE_ROLE_KEY`, `TOKEN_ENCRYPTION_KEY`, dan *client secret* OAuth hanya boleh ada di `workers/api` (Cloudflare Secrets), **tidak pernah** di `apps/client` atau `apps/web`.
   - **Transparent Telemetry:** Telemetry harus anonim (`instance_id` UUID acak, `app_version`, `os`, `run_mode`) dan dapat dimatikan via `VITE_MAGEAR_TELEMETRY=false` atau UI Settings.
   - **Design Tokens:** Selalu gunakan palet `#141B29` (Deep Navy), `#F9572A` (Vibrant Orange), `#FFFFFF`, `#F4F6F9`, `#E2E8F0`, font `Inter`, dan gaya *flat UI* (`1px` border, tanpa *drop shadow* berat) sesuai `design.md`.

---

## Phase 0: Workspace Hygiene & Monorepo Foundation

### [ ] MG-001 — Rapikan Struktur Dokumen & Aset Awal
- **Tujuan:** Menata file yang sudah ada di *root* ke struktur monorepo standar.
- **Langkah:**
  1. Buat folder `docs/` dan `assets/brand/`.
  2. Pindahkan `magear_architecture.md` → `docs/architecture.md`.
  3. Pindahkan `magear_design_system_ui_ux.md` → `docs/design.md`.
  4. Pindahkan `logo.jpeg` dan `animasi_magear.gif` → `assets/brand/`.
  5. Pastikan `LICENSE` dan `README.md` tetap di *root*.
- **Acceptance Criteria:** Struktur folder rapi, tidak ada file duplikat di *root*.

### [ ] MG-002 — Inisialisasi Monorepo (pnpm Workspace + Rust Workspace)
- **Tujuan:** Menyiapkan fondasi monorepo TypeScript + Rust dengan lisensi `AGPL-3.0-only`.
- **File yang dibuat:**
  - `package.json` (root, `private: true`, `license: "AGPL-3.0-only"`, scripts `dev`, `lint`, `typecheck`, `build`).
  - `pnpm-workspace.yaml` (`packages: ["apps/*", "packages/*"]`).
  - `Cargo.toml` (root workspace: `members = ["crates/*", "workers/api", "apps/client/src-tauri"]`, `workspace.package.license = "AGPL-3.0-only"`).
  - `.gitignore` (Node, pnpm, Rust `target/`, Tauri build artifacts, `.env`, `.wrangler/`).
  - `.env.example` (sesuai Bagian 12 `docs/architecture.md`).
- **Catatan Multi-Target:** Pastikan `crates/*` bebas dependency OS native/OpenSSL/tokio-full agar aman dikompilasi untuk `wasm32-unknown-unknown` (`workers/api`) maupun native Windows/Android (`apps/client/src-tauri`).
- **Verifikasi:** `pnpm --version` dan `cargo metadata --no-deps` berjalan tanpa error.

### [ ] MG-003 — Buat Shared Rust Crates (`crates/`)
- **Tujuan:** Memisahkan *domain model* dan kontrak tipe data dari runtime Cloudflare Workers dan Tauri.
- **File yang dibuat:**
  - `crates/shared-types/` (DTO request/response, enum `Platform`, `ContentStatus`, `TargetStatus`, `PublishingJobStatus`, `MediaStorageStatus`, `LocalArchiveStatus`, `ArchiveJobStatus`, `CloudCleanupMode`, `DevicePlatform`, `UserRole`, `RunMode`, `TelemetryPayload`, `ReleaseInfo`).
  - `crates/domain/` (aturan validasi retensi, validasi multi-media/carousel per platform, kalkulasi status agregat post dari status target, *state machine* status publikasi).
  - `crates/provider-contracts/` (trait `SocialProvider` untuk Instagram, TikTok, YouTube).
- **Verifikasi:** `cargo test --workspace` dan `cargo check -p shared-types -p domain -p provider-contracts --target wasm32-unknown-unknown` lulus tanpa error.

---

## Phase 1: Database Schema, RLS, & Atomic Job RPC (Supabase)

### [ ] MG-004 — Setup Supabase CLI & Initial Migration
- **Tujuan:** Membuat skema tabel inti di `supabase/migrations/0001_initial_schema.sql`.
- **Tabel yang wajib dibuat:**
  - `profiles` (termasuk `role` (`user`/`admin`), `timezone`, `retention_days`, `cloud_cleanup_mode`)
  - `social_accounts`
  - `oauth_credentials` (kolom ciphertext)
  - `media_assets`
  - `posts`, `post_media`, `post_targets`
  - `publishing_jobs`, `publishing_attempts`
  - `media_archive_jobs`
  - `user_devices` (`platform`, `archive_capable`)
  - `instance_telemetry`
  - `release_announcements`
  - `audit_logs`
- **Acceptance Criteria:** Semua tabel memiliki `PRIMARY KEY` (UUID), `FOREIGN KEY` dengan `ON DELETE` yang tepat, `created_at`/`updated_at`, serta *index* pada kolom pencarian (`user_id`, `scheduled_at`, `status`, `run_at`).

### [ ] MG-005 — Row Level Security (RLS) & Trigger Profil Otomatis
- **Tujuan:** Mengamankan seluruh tabel agar pengguna hanya bisa mengakses datanya sendiri.
- **File:** `supabase/migrations/0002_rls_and_triggers.sql`
- **Detail:**
  - Aktifkan RLS di semua tabel.
  - Buat trigger `on_auth_user_created` untuk otomatis membuat baris di `profiles`.
  - Policy: `user_id = auth.uid()` untuk tabel milik user.
  - Policy `profiles`: user boleh membaca/memperbarui profil miliknya sendiri, namun **wajib blokir perubahan kolom `role`** (cegah *privilege escalation* ke `admin` via `WITH CHECK` atau trigger `BEFORE UPDATE`).
  - Policy `oauth_credentials` & `instance_telemetry`: **blokir akses langsung dari client** (hanya boleh diakses via `service_role` di Cloudflare Worker).
  - Policy `release_announcements`: `SELECT` publik untuk `is_active = true`; `INSERT/UPDATE/DELETE` khusus `role = 'admin'`.

### [ ] MG-006 — PostgreSQL RPC untuk Atomic Job Claiming
- **Tujuan:** Mencegah *race condition* dan publikasi ganda saat Cron Trigger berjalan.
- **File:** `supabase/migrations/0003_job_rpc.sql`
- **Detail:**
  - Buat fungsi `claim_due_publishing_jobs(worker_id text, batch_size int, lease_seconds int)` menggunakan `FOR UPDATE SKIP LOCKED`.
  - Buat fungsi `claim_due_archive_jobs(device_id uuid, user_id uuid, lease_seconds int)` khusus perangkat dengan `archive_capable = true`.

---

## Phase 2: Cloud API Foundation (Rust + Cloudflare Workers)

### [ ] MG-007 — Inisialisasi `workers/api` (`workers-rs`)
- **Tujuan:** Menyiapkan proyek Cloudflare Workers berbasis Rust/Wasm.
- **File:** `workers/api/Cargo.toml`, `workers/api/wrangler.toml`, `workers/api/src/lib.rs`.
- **Detail:**
  - Konfigurasi `wrangler.toml` dengan R2 bucket binding (`MEDIA_BUCKET`), Cron Triggers (`*/5 * * * *`), dan variabel non-rahasia.
  - Setup router HTTP dasar + CORS middleware + *health check* endpoint `GET /health`.
  - Setup *structured logging* dengan `request_id` (tanpa pernah mencetak token/secret).
- **Verifikasi:** `wrangler dev` dapat dijalankan lokal dan `GET /health` mengembalikan `200 OK`.

### [ ] MG-008 — Auth Middleware, Enkripsi Token, & Supabase Client
- **Tujuan:** Memverifikasi JWT Supabase Auth di Worker dan menyediakan utilitas enkripsi token OAuth.
- **File:**
  - `workers/api/src/auth/jwt.rs` (validasi JWT Supabase, ekstraksi `user_id` dan pengecekan `role = 'admin'`).
  - `workers/api/src/security/crypto.rs` (enkripsi/dekripsi AES-256-GCM menggunakan `TOKEN_ENCRYPTION_KEY` dengan crate pure-Rust Wasm-compatible / Web Crypto API tanpa OpenSSL).
  - `workers/api/src/security/internal.rs` (verifikasi `SCHEDULER_INTERNAL_SECRET` untuk endpoint internal).
- **Verifikasi:** Unit test enkripsi/dekripsi lulus; endpoint terproteksi mengembalikan `401` tanpa JWT valid dan `403` untuk non-admin di route `/admin/*`.

---

## Phase 3: Tauri 2 Client Core & UI Foundation (`apps/client`)

### [ ] MG-009 — Inisialisasi `apps/client` (React + TypeScript + Vite + Tailwind + Tauri 2)
- **Tujuan:** Menyiapkan shell aplikasi Windows & Android dengan sistem desain `@magear_clean_ui`.
- **Langkah:**
  1. Setup React + TS + Vite + Tailwind CSS + `lucide-react` + font `Inter`.
  2. Konfigurasi tema Tailwind sesuai `docs/design.md` (`#141B29`, `#F9572A`, `#FFFFFF`, `#F4F6F9`, `#E2E8F0`, status badge pastel).
  3. Inisialisasi Tauri 2 (`apps/client/src-tauri`) dengan target Windows dan konfigurasi Android.
  4. Siapkan varian aset logo transparan dari `assets/brand/logo.jpeg` (icon-only, light-surface lockup, dan dark-surface lockup dengan teks `Ma` berwarna `#F8FAFC` untuk sidebar `#141B29`), lalu generate ikon aplikasi menggunakan `tauri icon`.
- **Verifikasi:** `pnpm --filter client dev` dan `cargo tauri dev` terbuka di Windows dengan tampilan bersih.

### [ ] MG-010 — Autentikasi, Deep Linking (`magear://callback`), & Device Registration
- **Tujuan:** Login lintas perangkat (Windows & Android) dan pendaftaran perangkat otomatis.
- **Detail:**
  - Integrasikan `tauri-plugin-deep-link` untuk menangani `magear://callback`.
  - Buat layar Login sesuai `docs/design.md` (termasuk **Footer Atribusi GNU AGPL-3.0**).
  - Setelah login sukses, otomatis daftarkan/update perangkat di tabel `user_devices` dengan `archive_capable = true` (Windows) atau `archive_capable = false` (Android).
- **Verifikasi:** User dapat login, sesi tersimpan, dan baris perangkat muncul di `user_devices`.

### [ ] MG-011 — Adaptive Navigation Shell (Windows vs Android)
- **Tujuan:** Membangun kerangka layout utama yang adaptif.
- **Detail:**
  - **Windows:** Fixed Left Sidebar `240px` (`#141B29`), logo MaGear, tombol `+ New Post` (`#F9572A`), menu navigasi (*Dashboard, Content Studio, Calendar, Media Library, Local Archive, Accounts, Settings*, dan *Admin* jika `role === 'admin'`).
  - **Android:** Bottom Navigation Bar (*Calendar, Studio, Library, Settings/More*) + FAB oranye `+ New Post`. **Sembunyikan menu `Local Archive` di Android.**
  - Buat komponen `StorageHealthWidget` (indikator R2 Free Tier + status arsip/auto-cleanup).

---

## Phase 4: Media Library (R2 Direct Upload), Content CRUD, & Calendar

### [ ] MG-012 — Backend: Signed Upload URL & Konfirmasi Media R2
- **Endpoint di `workers/api/src/media/`:**
  - `POST /v1/media/upload-url` (validasi MIME & batas ukuran, buat record `media_assets` status `pending`, kembalikan *presigned PUT URL* R2).
  - `POST /v1/media/:id/confirm` (validasi kepemilikan, simpan `checksum` SHA-256 & metadata, ubah status ke `uploaded`).
  - `DELETE /v1/media/:id` (hapus objek R2 via binding `MEDIA_BUCKET` jika tidak terikat jadwal aktif).
- **Catatan Teknis R2:** Binding native `MEDIA_BUCKET` di Workers tidak menyediakan helper presigned URL bawaan. Implementasikan penandatanganan **S3 SigV4** (pure-Rust, Wasm-compatible) memakai `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, dan `R2_SECRET_ACCESS_KEY` untuk *presigned PUT/GET URL*, sementara `MEDIA_BUCKET` dipakai untuk baca/hapus server-side.

### [ ] MG-013 — Client: Media Library & Direct Upload ke R2
- **Detail:**
  - Command Rust di Tauri untuk memilih file lokal dan menghitung `SHA-256 checksum` secara *streaming* tanpa memuat seluruh file ke RAM.
  - Upload langsung dari client ke R2 menggunakan *presigned URL* dengan *progress bar*.
  - UI Media Library dengan filter status (`In Cloud`, `Archived Locally`, `Cloud Deleted`).

### [ ] MG-014 — Content Studio & Content Calendar
- **Detail:**
  - Endpoint CRUD `posts` dan `post_targets` di `workers/api/src/content/`.
  - UI **Content Studio**: pilih media asli, input caption/hashtag, pilih akun target, atur jadwal + *timezone* eksplisit, dan panel **Pre-flight Validation** (cek ukuran/format/jumlah media per platform tanpa mengubah file: YouTube 1 video saja, Instagram 1 media/carousel, TikTok 1 video/photo mode).
  - UI **Content Calendar** sesuai `docs/design.md`: switcher `Month / Week / Day / List` (default `Month` di Windows, `List` di Android), filter platform, pencarian, dan *badge* status pastel.

---

## Phase 5: Social Provider Integrations (Instagram, TikTok, YouTube)

### [ ] MG-015 — OAuth Flow & Account Connection Management
- **Endpoint di `workers/api/src/oauth/` & `accounts/`:**
  - `GET /v1/oauth/:platform/start` (generate OAuth URL + `state` terverifikasi).
  - `GET /v1/oauth/:platform/callback` (tukar code → token, enkripsi dengan `crypto.rs`, simpan ke `oauth_credentials` & `social_accounts`, lalu kembalikan halaman HTML transit yang auto-redirect ke `magear://callback` sekaligus menyediakan tombol fallback **"Open MaGear"** untuk browser mobile yang memblokir redirect custom scheme otomatis).
  - `GET /v1/accounts` & `DELETE /v1/accounts/:id`.
- **Client UI:** Halaman **Accounts** menampilkan status koneksi, indikator token kedaluwarsa, dan tombol *Connect / Reconnect*.

### [ ] MG-016 — Provider Adapter: Instagram, TikTok, & YouTube
- **Implementasi di `workers/api/src/providers/`:**
  - `instagram/`: implementasi `SocialProvider` via Instagram Graph API (validasi akun bisnis/kreator, *signed read URL* sementara dari R2, publish container, cek status).
  - `tiktok/`: implementasi TikTok Content Posting API (pisahkan *Direct Post* dan *Upload for Inbox*, cek scope).
  - `youtube/`: implementasi YouTube Data API (*resumable upload* dengan *zero-copy streaming pass-through* dari `MEDIA_BUCKET` ke YouTube tanpa buffering seluruh video ke `Vec<u8>` di memori Worker; jaga tetap aman di batas CPU 10 ms / RAM 128 MB Workers Free).
- **Verifikasi:** Unit/integration test dengan *mock HTTP response* untuk skenario sukses, *rate limit* (`429`), *transient error* (`5xx`), dan *permanent error* (`400`/`401`).

---

## Phase 6: Publishing Engine & Cloud Scheduler

### [ ] MG-017 — Publishing Worker & Cron Trigger
- **Detail (`workers/api/src/scheduler/` & `publishing/`):**
  - Implementasi handler `scheduled` di Cloudflare Workers.
  - Panggil RPC `claim_due_publishing_jobs` dengan batas batch kecil (aman untuk batas CPU Workers Free).
  - Eksekusi adapter provider secara independen per `post_target`.
  - Catat hasil ke `publishing_attempts` dan update `post_targets` (`provider_post_id`, `provider_post_url`).
  - Hitung ulang `content_status` agregat di tabel `posts`.
  - Terapkan *exponential backoff + jitter* untuk *transient error*; tandai `action_required` / `failed` untuk error permanen atau token kedaluwarsa.

---

## Phase 7: Windows Local Auto-Archive & Android Cloud Cleanup

### [ ] MG-018 — Backend: Retention Scanner & Dual-Mode Cleanup
- **Detail (`workers/api/src/archive/`):**
  - Cron job mencari `media_assets` yang seluruh target publikasinya `published` dan sudah melewati `retention_until` serta tidak di-*exclude*.
  - **Mode 1 (User punya perangkat Windows `archive_capable = true`):** Buat `media_archive_jobs` untuk perangkat Windows. Sediakan endpoint `GET /v1/archive/jobs`, `POST /v1/archive/jobs/:id/confirm` (verifikasi `checksum` & `file_size`, lalu hapus objek R2 secara idempoten).
  - **Stale Windows Device Guard:** Jika seluruh perangkat Windows user tidak aktif (`last_seen_at`) > 14 hari sejak jatuh tempo retensi, tandai status peringatan agar UI Android/Windows memberi tahu risiko penuhnya kuota R2 10 GB. Jangan menghapus file tanpa konfirmasi/perubahan mode `auto_delete_only`.
  - **Mode 2 (User khusus Android / `cloud_cleanup_mode = 'auto_delete_only'`):** Langsung hapus objek R2 secara idempoten dan tandai `cloud_deleted_at` tanpa menghapus metadata/riwayat di Supabase.

### [ ] MG-019 — Client Windows: Rust Local Archive Engine
- **Detail (`apps/client/src-tauri/src/archive/` — `#[cfg(target_os = "windows")]`):**
  - Dialog pemilihan folder arsip lokal & pengecekan izin tulis + ruang disk.
  - Polling `GET /v1/archive/jobs` saat aplikasi aktif.
  - Unduh file dari *signed download URL* R2 ke folder lokal secara *streaming*.
  - Hitung `SHA-256 checksum` file lokal; jika cocok, kirim konfirmasi ke backend. Jika gagal/offline, biarkan file tetap aman di R2.
  - UI **Local Archive** (khusus Windows) + notifikasi transparan di Settings Android bahwa *auto-archive* hanya tersedia di Windows dan file R2 akan otomatis dibersihkan setelah masa retensi.

---

## Phase 8: Update Checker, Transparent Telemetry, & Admin Dashboard

### [ ] MG-020 — Backend: Release Info, Telemetry, & Admin Metrics
- **Endpoint:**
  - `GET /v1/release-info` (publik, read-only, cacheable di edge): mengembalikan pengumuman rilis aktif dari `release_announcements`.
  - `POST /v1/telemetry/heartbeat` (publik, opsional/opt-out): menerima payload JSON anonim (`instance_id`, `app_version`, `os`, `run_mode`) dan melakukan *upsert* ke `instance_telemetry` (dipisah dari `GET /v1/release-info` agar `GET` tidak membawa body dan tetap cacheable).
  - `GET /v1/admin/metrics` (khusus `role = 'admin'`): agregasi total user resmi, rasio Windows vs Android, dan statistik *instance* (`official_binary` vs `local_source`).
  - `POST /v1/admin/releases` (khusus `role = 'admin'`): buat/kelola pengumuman fitur baru.

### [ ] MG-021 — Client: Update Notifier, Telemetry Opt-Out, & Admin Dashboard
- **Detail:**
  - Panggil `VITE_MAGEAR_UPSTREAM_INFO_URL` (`GET /v1/release-info`) saat startup (dengan *cache* lokal 24 jam). Tampilkan banner/badge jika ada versi/fitur baru.
  - Kirim `POST /v1/telemetry/heartbeat` hanya jika `VITE_MAGEAR_TELEMETRY !== "false"` dan toggle Settings aktif.
  - Integrasikan `tauri-plugin-updater` khusus Windows untuk *one-click auto-update*.
  - Di **Settings**: tambahkan toggle **Anonymous Telemetry** (`On/Off`), tombol **Check for Updates**, dan bagian **About & License** (GNU AGPL-3.0 `AGPL-3.0-only` + link GitHub resmi + peringatan anti-jual ulang).
  - Buat halaman **Admin Dashboard** (hanya dirender jika `profile.role === 'admin'`).

---

## Phase 9: Landing Page, Docs, & CI/CD Release (`apps/web`)

### [ ] MG-022 — Bangun Landing Page & Tutorial (`apps/web` — React + Vite)
- **Tujuan:** Situs promosi, dokumentasi tutorial download/instalasi, dan link GitHub.
- **Detail:**
  - Gunakan palet `@magear_clean_ui` dan aset `assets/brand/logo.jpeg` serta `animasi_magear.gif`.
  - **Hero Section:** Tagline MaGear, tombol **Download Windows (.exe)** & **Download Android (.apk)** yang otomatis mengambil aset terbaru dari GitHub Releases API, serta tombol **View on GitHub**.
  - **Tutorial Section:** Panduan instalasi Windows, instalasi APK Android, dan panduan *self-hosting* dari *source code*.
  - Buat `docs/telemetry-and-privacy.md` dan perbarui `README.md` dengan badge GNU AGPL-3.0 & penjelasan *telemetry* transparan.

### [ ] MG-023 — CI/CD GitHub Actions & Automated Releases
- **File di `.github/workflows/`:**
  - `checks.yml`: jalankan `pnpm lint`, `pnpm typecheck`, `cargo fmt --check`, `cargo clippy`, `cargo test`.
  - `windows-build.yml`: build installer Windows (`.exe`/`.msi`) + manifest `latest.json` untuk `tauri-plugin-updater`, lalu upload ke GitHub Releases.
  - `android-build.yml`: build `.apk` Android dan upload ke GitHub Releases.
- **Acceptance Criteria:** Push tag `v1.0.0` otomatis menghasilkan draft GitHub Release berisi installer Windows dan Android.
