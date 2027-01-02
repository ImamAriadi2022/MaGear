-- Optional local development seed for MaGear.
-- Kept safe and idempotent for repeated `supabase db reset` runs.

insert into public.release_announcements (
    version,
    title,
    changelog_md,
    download_url,
    is_active
) values (
    '0.1.0',
    'MaGear Initial Preview',
    '- Foundation monorepo, Rust shared crates, and initial Supabase schema.',
    'https://github.com/ImamAriadi2022/MaGear/releases',
    true
)
on conflict (version) do nothing;
