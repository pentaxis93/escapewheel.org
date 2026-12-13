#!/bin/sh
# Exercise the course store on a new local PostgreSQL cluster.
set -eu

if ! command -v initdb >/dev/null 2>&1 || ! command -v pg_ctl >/dev/null 2>&1; then
    if ! command -v nix >/dev/null 2>&1; then
        echo 'course-db: initdb and pg_ctl or Nix are required' >&2
        exit 1
    fi
    memory=$(free -m)
    printf '%s\n' "$memory"
    available=$(printf '%s\n' "$memory" | awk '/^Mem:/ { print $7 }')
    [ -n "$available" ] && [ "$available" -ge 1024 ] || {
        echo 'course-db: less than 1 GiB available for Nix' >&2
        exit 1
    }
    pin=$(cat tools/song-release/ffmpeg-pin)
    initdb_path=$(nix shell "github:NixOS/nixpkgs/$pin#postgresql" --command sh -c 'command -v initdb')
    PATH="$(dirname "$initdb_path"):$PATH"
    export PATH
fi

sh tools/build-course.sh course-db-test
umask 077
cluster=$(mktemp -d /tmp/course-db.XXXXXXXXXX)
cleanup() {
    if [ -f "$cluster/data/postmaster.pid" ]; then
        pg_ctl -D "$cluster/data" -m immediate -w stop >/dev/null || return 1
    fi
    rm -rf -- "$cluster"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

initdb -D "$cluster/data" -U course_db_test_admin --auth=trust --no-locale --encoding=UTF8 >/dev/null
cat >> "$cluster/data/postgresql.conf" <<CONFIG
listen_addresses = ''
unix_socket_directories = '$cluster'
unix_socket_permissions = 0700
port = 5432
CONFIG
pg_ctl -D "$cluster/data" -l "$cluster/postgres.log" -w start >/dev/null
target/bin/course-db-test "$cluster"
