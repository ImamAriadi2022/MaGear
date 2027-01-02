-- MaGear — Initial Database Schema (MG-004)
-- Aligned with docs/architecture.md (v2.2) and crates/shared-types enums.
-- License: AGPL-3.0-only

create extension if not exists "pgcrypto";

-- Helper function to keep updated_at synchronized on mutable tables.
create or replace function public.set_updated_at()
returns trigger
language plpgsql
as $$
begin
    new.updated_at = now();
    return new;
end;
$$;

-- 1. User profiles (1:1 with auth.users)
create table if not exists public.profiles (
    id uuid primary key references auth.users(id) on delete cascade,
    display_name text,
    role text not null default 'user'
        check (role in ('user', 'admin')),
    timezone text not null default 'UTC',
    retention_days integer not null default 30
        check (retention_days in (7, 14, 30, 60, 90)),
    cloud_cleanup_mode text not null default 'archive_then_delete'
        check (cloud_cleanup_mode in ('archive_then_delete', 'auto_delete_only')),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create trigger trg_profiles_updated_at
    before update on public.profiles
    for each row execute function public.set_updated_at();

-- 2. Connected social accounts (Instagram, TikTok, YouTube)
create table if not exists public.social_accounts (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references public.profiles(id) on delete cascade,
    platform text not null
        check (platform in ('instagram', 'tiktok', 'youtube')),
    provider_account_id text not null,
    account_name text not null,
    account_type text,
    connection_status text not null default 'connected'
        check (connection_status in ('connected', 'expired', 'revoked', 'error')),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (user_id, platform, provider_account_id)
);

create index if not exists idx_social_accounts_user_id
    on public.social_accounts(user_id);
create index if not exists idx_social_accounts_platform_status
    on public.social_accounts(platform, connection_status);

create trigger trg_social_accounts_updated_at
    before update on public.social_accounts
    for each row execute function public.set_updated_at();

-- 3. Encrypted OAuth credentials (accessed strictly via service_role in Workers)
create table if not exists public.oauth_credentials (
    id uuid primary key default gen_random_uuid(),
    social_account_id uuid not null unique references public.social_accounts(id) on delete cascade,
    access_token_ciphertext text not null,
    refresh_token_ciphertext text,
    expires_at timestamptz,
    scopes text[] not null default '{}',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_oauth_credentials_expires_at
    on public.oauth_credentials(expires_at);

create trigger trg_oauth_credentials_updated_at
    before update on public.oauth_credentials
    for each row execute function public.set_updated_at();

-- 4. Original media metadata (files stored temporarily in Cloudflare R2)
create table if not exists public.media_assets (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references public.profiles(id) on delete cascade,
    original_filename text not null,
    mime_type text not null,
    file_size bigint not null check (file_size >= 0),
    checksum text,
    width integer,
    height integer,
    duration_seconds integer,
    cloud_storage_key text not null unique,
    storage_status text not null default 'pending_upload'
        check (storage_status in (
            'pending_upload',
            'uploaded',
            'archiving',
            'archived',
            'pending_cleanup',
            'cloud_deleted'
        )),
    retention_until timestamptz,
    local_archive_status text not null default 'not_applicable'
        check (local_archive_status in (
            'not_applicable',
            'pending',
            'downloading',
            'verified',
            'failed',
            'excluded'
        )),
    archived_at timestamptz,
    cloud_deleted_at timestamptz,
    auto_archive_excluded boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_media_assets_user_id
    on public.media_assets(user_id);
create index if not exists idx_media_assets_storage_status
    on public.media_assets(storage_status);
create index if not exists idx_media_assets_retention_until
    on public.media_assets(retention_until)
    where cloud_deleted_at is null and auto_archive_excluded = false;

create trigger trg_media_assets_updated_at
    before update on public.media_assets
    for each row execute function public.set_updated_at();

-- 5. Content posts
create table if not exists public.posts (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references public.profiles(id) on delete cascade,
    caption text not null default '',
    hashtags text[] not null default '{}',
    internal_notes text,
    content_status text not null default 'draft'
        check (content_status in (
            'draft',
            'scheduled',
            'publishing',
            'published',
            'partially_published',
            'failed',
            'cancelled'
        )),
    scheduled_at timestamptz,
    timezone text not null default 'UTC',
    published_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_posts_user_id
    on public.posts(user_id);
create index if not exists idx_posts_scheduled_at
    on public.posts(scheduled_at);
create index if not exists idx_posts_content_status
    on public.posts(content_status);

create trigger trg_posts_updated_at
    before update on public.posts
    for each row execute function public.set_updated_at();

-- 6. Post <-> Media ordering join table
create table if not exists public.post_media (
    post_id uuid not null references public.posts(id) on delete cascade,
    media_asset_id uuid not null references public.media_assets(id) on delete restrict,
    position integer not null default 0 check (position >= 0),
    created_at timestamptz not null default now(),
    primary key (post_id, media_asset_id),
    unique (post_id, position)
);

create index if not exists idx_post_media_media_asset_id
    on public.post_media(media_asset_id);

-- 7. Independent per-platform / per-account publishing targets
create table if not exists public.post_targets (
    id uuid primary key default gen_random_uuid(),
    post_id uuid not null references public.posts(id) on delete cascade,
    social_account_id uuid not null references public.social_accounts(id) on delete restrict,
    platform text not null
        check (platform in ('instagram', 'tiktok', 'youtube')),
    target_status text not null default 'pending'
        check (target_status in (
            'pending',
            'processing',
            'published',
            'retry_wait',
            'failed',
            'action_required',
            'cancelled'
        )),
    provider_post_id text,
    provider_post_url text,
    last_error_code text,
    last_error_message text,
    published_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (post_id, social_account_id)
);

create index if not exists idx_post_targets_post_id
    on public.post_targets(post_id);
create index if not exists idx_post_targets_status
    on public.post_targets(target_status);
create index if not exists idx_post_targets_social_account_id
    on public.post_targets(social_account_id);

create trigger trg_post_targets_updated_at
    before update on public.post_targets
    for each row execute function public.set_updated_at();

-- 8. Durable publishing job queue (claimed atomically via FOR UPDATE SKIP LOCKED)
create table if not exists public.publishing_jobs (
    id uuid primary key default gen_random_uuid(),
    post_target_id uuid not null references public.post_targets(id) on delete cascade,
    run_at timestamptz not null,
    status text not null default 'pending'
        check (status in (
            'pending',
            'locked',
            'succeeded',
            'retry_wait',
            'failed',
            'cancelled'
        )),
    attempt_count integer not null default 0 check (attempt_count >= 0),
    next_attempt_at timestamptz,
    locked_at timestamptz,
    locked_by text,
    idempotency_key text not null unique,
    last_error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_publishing_jobs_due
    on public.publishing_jobs(status, run_at, next_attempt_at);
create index if not exists idx_publishing_jobs_post_target_id
    on public.publishing_jobs(post_target_id);

create trigger trg_publishing_jobs_updated_at
    before update on public.publishing_jobs
    for each row execute function public.set_updated_at();

-- 9. Immutable publishing attempt logs
create table if not exists public.publishing_attempts (
    id uuid primary key default gen_random_uuid(),
    publishing_job_id uuid not null references public.publishing_jobs(id) on delete cascade,
    attempt_number integer not null check (attempt_number > 0),
    started_at timestamptz not null default now(),
    finished_at timestamptz,
    result text not null
        check (result in ('succeeded', 'retry_wait', 'failed', 'action_required')),
    provider_request_id text,
    error_code text,
    error_message text,
    created_at timestamptz not null default now(),
    unique (publishing_job_id, attempt_number)
);

create index if not exists idx_publishing_attempts_job_id
    on public.publishing_attempts(publishing_job_id);

-- 10. Registered user devices (archive_capable is strictly Windows-only)
create table if not exists public.user_devices (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references public.profiles(id) on delete cascade,
    device_name text not null,
    platform text not null
        check (platform in ('windows', 'android')),
    app_version text not null,
    last_seen_at timestamptz not null default now(),
    archive_capable boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    check (
        (platform = 'windows' and archive_capable = true)
        or (platform = 'android' and archive_capable = false)
    )
);

create index if not exists idx_user_devices_user_id
    on public.user_devices(user_id);
create index if not exists idx_user_devices_archive_capable
    on public.user_devices(user_id, archive_capable, last_seen_at);

create trigger trg_user_devices_updated_at
    before update on public.user_devices
    for each row execute function public.set_updated_at();

-- 11. Windows-only local archive job queue
create table if not exists public.media_archive_jobs (
    id uuid primary key default gen_random_uuid(),
    media_asset_id uuid not null references public.media_assets(id) on delete cascade,
    user_id uuid not null references public.profiles(id) on delete cascade,
    target_device_id uuid references public.user_devices(id) on delete set null,
    status text not null default 'pending'
        check (status in (
            'pending',
            'leased',
            'verified',
            'cloud_deleted',
            'failed',
            'cancelled'
        )),
    attempt_count integer not null default 0 check (attempt_count >= 0),
    lease_expires_at timestamptz,
    verified_checksum text,
    verified_file_size bigint,
    requested_at timestamptz not null default now(),
    verified_at timestamptz,
    cloud_deleted_at timestamptz,
    last_error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_media_archive_jobs_user_status
    on public.media_archive_jobs(user_id, status);
create index if not exists idx_media_archive_jobs_media_asset_id
    on public.media_archive_jobs(media_asset_id);
create index if not exists idx_media_archive_jobs_target_device_id
    on public.media_archive_jobs(target_device_id);

create trigger trg_media_archive_jobs_updated_at
    before update on public.media_archive_jobs
    for each row execute function public.set_updated_at();

-- 12. Anonymous opt-out telemetry (no user_id, no IP, no PII)
create table if not exists public.instance_telemetry (
    instance_id uuid primary key,
    app_version text not null,
    os text not null
        check (os in ('windows', 'android')),
    run_mode text not null
        check (run_mode in ('official_binary', 'local_source')),
    first_seen_at timestamptz not null default now(),
    last_seen_at timestamptz not null default now()
);

create index if not exists idx_instance_telemetry_last_seen_at
    on public.instance_telemetry(last_seen_at);
create index if not exists idx_instance_telemetry_os_run_mode
    on public.instance_telemetry(os, run_mode);

-- 13. Public release announcements for GET /v1/release-info
create table if not exists public.release_announcements (
    id uuid primary key default gen_random_uuid(),
    version text not null unique,
    title text not null,
    changelog_md text not null default '',
    download_url text not null,
    is_active boolean not null default true,
    published_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_release_announcements_active_published
    on public.release_announcements(is_active, published_at desc);

create trigger trg_release_announcements_updated_at
    before update on public.release_announcements
    for each row execute function public.set_updated_at();

-- 14. Audit logs
create table if not exists public.audit_logs (
    id uuid primary key default gen_random_uuid(),
    user_id uuid references public.profiles(id) on delete set null,
    action text not null,
    entity_type text not null,
    entity_id text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create index if not exists idx_audit_logs_user_id
    on public.audit_logs(user_id);
create index if not exists idx_audit_logs_created_at
    on public.audit_logs(created_at desc);
