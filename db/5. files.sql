create table
    files (
        id uuid primary key default gen_random_uuid (),
        user_id uuid not null references users on delete cascade,
        name text not null,
        size bigint not null,
        mime text not null,
        url text not null,
        extension text not null,
        created_at bigint not null default timestamp_now (),
        updated_at bigint not null default timestamp_now ()
    );