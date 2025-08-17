create table
    sessions (
        id uuid primary key default gen_random_uuid (),
        user_id uuid not null references users on delete cascade,
        token text not null unique,
        expires_at bigint not null default timestamp_now ('7 days'),
        created_at bigint not null default timestamp_now (),
        updated_at bigint not null default timestamp_now ()
    );