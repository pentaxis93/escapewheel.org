use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::store::StoreError;

/// The protected recovery record carries these fields, never journal contents.
#[derive(Clone, Debug, Eq, FromRow, PartialEq)]
pub struct Marker {
    pub id: i64,
    pub incarnation: Uuid,
    pub scope: String,
    pub lesson: Option<i64>,
    pub generation_cutoff: i64,
}

pub async fn ledger(owner: &PgPool) -> Result<Vec<Marker>, StoreError> {
    Ok(sqlx::query_as(
        "SELECT id, incarnation, scope, lesson, generation_cutoff FROM course_removals ORDER BY id",
    )
    .fetch_all(owner)
    .await?)
}

/// Apply a verified removal prefix to an offline database using the owner role.
/// Proving the prefix complete and restoring outstanding revocations are recovery
/// operations. The serving role cannot read this ledger or run replay.
pub async fn replay(owner: &PgPool, markers: &[Marker]) -> Result<(), StoreError> {
    if markers.windows(2).any(|pair| pair[0].id >= pair[1].id) {
        return Err(StoreError::InvalidRemoval);
    }
    let mut tx = owner.begin().await?;
    sqlx::query("SET LOCAL synchronous_commit = 'on'")
        .execute(&mut *tx)
        .await?;
    for marker in markers {
        if marker.id <= 0
            || marker.generation_cutoff < 0
            || marker
                .lesson
                .is_some_and(|lesson| !(1..=i64::from(u32::MAX)).contains(&lesson))
        {
            return Err(StoreError::InvalidRemoval);
        }
        match (marker.scope.as_str(), marker.lesson) {
            ("account", None) => {
                sqlx::query(
                    "SELECT purge_course_member(m) FROM members m
                     LEFT JOIN journal_state j ON j.member_id = m.id
                     WHERE m.removal_incarnation = $1 AND COALESCE(j.generation, 0) <= $2",
                )
                .bind(marker.incarnation)
                .bind(marker.generation_cutoff)
                .execute(&mut *tx)
                .await?;
            }
            ("entry", Some(_)) | ("journal", None) => {
                sqlx::query(
                    "DELETE FROM journal_entries e USING journal_state j
                     WHERE j.incarnation = $1 AND j.member_id = e.member_id
                       AND e.generation <= $2 AND ($3::bigint IS NULL OR e.lesson = $3)",
                )
                .bind(marker.incarnation)
                .bind(marker.generation_cutoff)
                .bind(marker.lesson)
                .execute(&mut *tx)
                .await?;
                sqlx::query(
                    "UPDATE journal_state SET generation = $2 + 1
                     WHERE incarnation = $1 AND generation <= $2",
                )
                .bind(marker.incarnation)
                .bind(marker.generation_cutoff)
                .execute(&mut *tx)
                .await?;
            }
            _ => return Err(StoreError::InvalidRemoval),
        }
    }
    tx.commit().await?;
    Ok(())
}
