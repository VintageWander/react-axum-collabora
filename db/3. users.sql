create table
    users (
        id uuid primary key default gen_random_uuid (),
        name varchar(30) not null,
        email text not null unique check (
            email ~ '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$'
        ),
        password text not null,
        created_at bigint not null default timestamp_now (),
        updated_at bigint not null default timestamp_now ()
    );