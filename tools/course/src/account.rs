use std::sync::Arc;

use axum::extract::{Form, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Router, routing::get};
use chrono::{DateTime, Months, Utc};
use chrono_tz::Tz;
use serde::Deserialize;
use sqlx::{FromRow, PgPool};

use crate::auth::{Login, Proof};
use crate::clock::Clock;
use crate::http::{self, App};
use crate::mail::Sender;
use crate::reader::{escape, fill};
use crate::session::{COOKIE_NAME, Write, clear_cookie};
use crate::store::{Session, StoreError};

const PATH: &str = "/account/";

pub fn retention_deadline(lapse: DateTime<Utc>) -> Option<DateTime<Utc>> {
    lapse.checked_add_months(Months::new(12))
}

pub async fn close(
    login: &Login,
    write: Write<'_>,
    code: &str,
    confirmed: bool,
    clock: &impl Clock,
) -> Result<bool, StoreError> {
    if !confirmed {
        return Ok(false);
    }
    let Some((member, mut tx)) = login
        .consume_proof(write, Proof::Close, code, clock)
        .await?
    else {
        return Ok(false);
    };
    let removed = sqlx::query_scalar("SELECT close_course_member($1, $2)")
        .bind(member)
        .bind(clock.now())
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(removed)
}

#[derive(FromRow)]
struct Account {
    confirmed_lapse: Option<DateTime<Utc>>,
    zone: Option<String>,
}

async fn read(
    pool: &PgPool,
    session: &Session,
    now: DateTime<Utc>,
) -> Result<Option<Account>, StoreError> {
    Ok(sqlx::query_as(
        "SELECT m.confirmed_lapse, p.zone FROM members m JOIN places p ON p.member_id = m.id
         JOIN sessions s ON s.member_id = m.id
         WHERE m.id = $1 AND s.digest = $2 AND s.revoked_at IS NULL
           AND s.idle_until > $3 AND s.expires_at > $3
           AND COALESCE(course_retention_deadline(m.confirmed_lapse) > $3, true)",
    )
    .bind(session.member_id)
    .bind(&session.digest[..])
    .bind(now)
    .fetch_optional(pool)
    .await?)
}

pub(crate) fn routes<P, S, C>() -> Router<Arc<App<P, S, C>>>
where
    P: Send + Sync + 'static,
    S: Sender + 'static,
    C: Clock + Send + Sync + 'static,
{
    Router::new().route(PATH, get(view).post(submit))
}

fn unavailable(help: &str) -> Response {
    tracing::warn!("course account operation failed");
    http::error(
        StatusCode::SERVICE_UNAVAILABLE,
        "Account temporarily unavailable",
        "The service could not confirm the request. Sign in again to check your account.",
        help,
    )
}

async fn page<P, S, C: Clock + Send + Sync>(
    app: &App<P, S, C>,
    headers: &HeaderMap,
    renew: bool,
    status: &str,
) -> Response {
    let session = match app.session(headers, renew).await {
        Ok(Some(session)) => session,
        Ok(None) => return http::signed_out(),
        Err(_) => return unavailable(&app.help),
    };
    let account = match read(&app.pool, &session, app.clock.now()).await {
        Ok(Some(account)) => account,
        Ok(None) => return http::signed_out(),
        Err(_) => return unavailable(&app.help),
    };
    let token = http::cookie_value(headers, COOKIE_NAME)
        .and_then(|handle| app.security.form_token(handle))
        .unwrap_or_default();
    let retention = account
        .confirmed_lapse
        .and_then(retention_deadline)
        .map_or_else(String::new, |deadline| {
            let utc = deadline.to_rfc3339();
            let local = account
                .zone
                .and_then(|zone| zone.parse::<Tz>().ok())
                .map_or_else(String::new, |zone| {
                    format!(" ({} in {zone})", deadline.with_timezone(&zone).to_rfc3339())
                });
            format!("<p>Your saved place and writing expire at <time datetime=\"{utc}\">{utc}</time>{local}.</p>")
        });
    Html(fill(
        include_str!("../templates/account.html"),
        &[
            ("retention", &retention),
            ("token", &escape(&token)),
            ("status", &escape(status)),
            ("help", &escape(&app.help)),
        ],
    ))
    .into_response()
}

async fn view<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    request: Request,
) -> Response {
    page(&app, request.headers(), http::foreground(&request), "").await
}

#[derive(Deserialize)]
struct Action {
    action: String,
    token: String,
    code: Option<String>,
    confirm: Option<String>,
    mailbox: Option<String>,
    old_code: Option<String>,
    new_code: Option<String>,
}

async fn submit<P, S: Sender, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
    Form(form): Form<Action>,
) -> Response {
    let Some(write) = http::form_write(&headers, COOKIE_NAME, &form.token) else {
        return http::signed_out();
    };
    match (form.action.as_str(), form.code.as_deref()) {
        ("request-login-change", None) => {
            let Some(mailbox) = form.mailbox.as_deref() else {
                return StatusCode::BAD_REQUEST.into_response();
            };
            match app
                .login
                .request_login_change(write, mailbox, b"course", &app.sender, &app.clock)
                .await
            {
                Ok(_) => {
                    page(
                        &app,
                        &headers,
                        false,
                        "Check both mailboxes for their confirmation codes.",
                    )
                    .await
                }
                Err(_) => unavailable(&app.help),
            }
        }
        ("complete-login-change", None) => {
            let (Some(old), Some(new)) = (form.old_code.as_deref(), form.new_code.as_deref())
            else {
                return StatusCode::BAD_REQUEST.into_response();
            };
            match app.login.change_login(write, old, new, &app.clock).await {
                Ok(true) => (
                    [(header::SET_COOKIE, clear_cookie())],
                    Redirect::to("/course/sign-in/"),
                )
                    .into_response(),
                Ok(false) => page(
                    &app,
                    &headers,
                    false,
                    "Enter both current codes from the same request to change your login address.",
                )
                .await,
                Err(_) => unavailable(&app.help),
            }
        }
        ("send", None) => match app
            .login
            .request_proof(write, Proof::Close, b"course", &app.sender, &app.clock)
            .await
        {
            Ok(_) => page(&app, &headers, false, "Check your mailbox for a code.").await,
            Err(_) => unavailable(&app.help),
        },
        ("close", Some(code)) => {
            match close(&app.login, write, code, form.confirm.as_deref() == Some("yes"), &app.clock)
                .await
            {
                Ok(true) => (
                    [(header::SET_COOKIE, clear_cookie())],
                    Html(crate::reader::document(
                        "Account closed",
                        "Your course access, saved place, and writing have been erased. The service will confirm the end of your course subscription with Polar.",
                        &app.help,
                    )),
                ).into_response(),
                Ok(false) => page(&app, &headers, false, "Enter a current code and confirm that you want to close your account.").await,
                Err(_) => unavailable(&app.help),
            }
        }
        _ => StatusCode::BAD_REQUEST.into_response(),
    }
}
