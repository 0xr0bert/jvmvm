-- Your SQL goes here
create table versions (
    id integer primary key autoincrement not null,
    candidate text not null,
    version text not null,
    vendor text not null,
    platform text not null,
    url text not null,
    visible boolean not null,
    sha256sum text null
);