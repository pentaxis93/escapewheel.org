use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use course::store;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::{Connection, PgConnection, PgPool};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
pub(super) const DATABASE: &str = "course_db_test";

pub(super) fn private_cluster(directory: &Path) -> TestResult<PathBuf> {
    let canonical = directory.canonicalize()?;
    let named_for_runner = canonical
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("course-db.") && name.len() == 20);
    if canonical != directory
        || canonical.parent() != Some(Path::new("/tmp"))
        || !named_for_runner
        || canonical.metadata()?.permissions().mode() & 0o777 != 0o700
        || !canonical.join("data/PG_VERSION").is_file()
    {
        return Err("expected the private cluster created by tools/test/course-db.sh".into());
    }
    Ok(canonical)
}

pub(super) fn options(directory: &Path, user: &str, database: &str) -> PgConnectOptions {
    PgConnectOptions::new()
        .socket(directory)
        .port(5432)
        .username(user)
        .database(database)
        .ssl_mode(PgSslMode::Disable)
}

pub(super) async fn pool(directory: &Path, user: &str) -> TestResult<PgPool> {
    Ok(PgPoolOptions::new()
        .max_connections(4)
        .connect_with(options(directory, user, DATABASE))
        .await?)
}

pub(super) async fn create(directory: &Path) -> TestResult<(PgConnection, PgPool, PgPool)> {
    let mut admin =
        PgConnection::connect_with(&options(directory, "course_db_test_admin", "postgres")).await?;
    let data: String = sqlx::query_scalar("SHOW data_directory")
        .fetch_one(&mut admin)
        .await?;
    let listen: String = sqlx::query_scalar("SHOW listen_addresses")
        .fetch_one(&mut admin)
        .await?;
    if Path::new(&data) != directory.join("data") || !listen.is_empty() {
        return Err("the server must be the private socket-only test cluster".into());
    }

    sqlx::raw_sql("CREATE ROLE course_owner LOGIN; CREATE ROLE course_web LOGIN; CREATE ROLE course_jobs LOGIN;")
        .execute(&mut admin)
        .await?;
    sqlx::query("CREATE DATABASE course_db_test OWNER course_owner")
        .execute(&mut admin)
        .await?;
    let owner = pool(directory, "course_owner").await?;
    let web = pool(directory, "course_web").await?;
    assert!(!matches!(store::check_schema(&web).await, Ok(true)));
    store::migrate(&owner).await?;
    Ok((admin, owner, web))
}
