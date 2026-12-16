use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Form;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use serde::Deserialize;
use sqlx::PgPool;

use crate::auth::{Login, Purchases, Requested};
use crate::clock::Clock;
use crate::edition::LessonNo;
use crate::inventory::Bundle;
use crate::jobs::Queue;
use crate::mail::Sender;
use crate::media;
use crate::place::{Action, Command};
use crate::polar::{self, WebhookVerifier};
use crate::reader;
use crate::session::{self, Security, Write};
use crate::store::{self, Access, Session, StoreError};

const CHALLENGE: &str = "__Host-course-challenge";
const SIGN_IN: &str = "/course/sign-in/";

pub struct App<P, S, C> {
    pub pool: PgPool,
    pub security: Security,
    pub login: Login,
    pub purchases: P,
    pub sender: S,
    pub clock: C,
    pub editions: PathBuf,
    pub help: String,
    pub webhook: Option<(Queue, WebhookVerifier)>,
}

pub fn router<P: Purchases + 'static, S: Sender + 'static, C: Clock + Send + Sync + 'static>(
    app: App<P, S, C>,
) -> Router {
    Router::new()
        .route("/course/", get(home))
        .route("/course/lessons/{*lesson}", get(lesson))
        .route(SIGN_IN, get(sign_in))
        .route("/course/sign-in/request", post(request_code))
        .route("/course/sign-in/complete", post(complete_sign_in))
        .route("/course/sign-out", post(sign_out))
        .route(
            "/course/assets/course.css",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../assets/course.css"),
                )
            }),
        )
        .route(
            "/course/assets/place.js",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../assets/place.js"),
                )
            }),
        )
        .route(
            "/course/assets/count.js",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../../../site/count.js"),
                )
            }),
        )
        .route("/progress/", get(progress))
        .route("/progress/{action}", post(change_place))
        .route(
            "/course/webhooks/polar",
            post(webhook).layer(DefaultBodyLimit::max(polar::MAX_WEBHOOK_BYTES)),
        )
        .merge(crate::journal_http::routes())
        .merge(crate::account::routes())
        .fallback(missing_route)
        .layer(DefaultBodyLimit::max(8 * 1024))
        .layer(middleware::from_fn(protect))
        .with_state(Arc::new(app))
}

async fn protect(request: Request, next: Next) -> Response {
    let head = request.method() == Method::HEAD;
    let mut response = next.run(request).await;
    response.headers_mut().extend([
        (header::CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        (header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")),
        (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
        (header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(
            "default-src 'none'; script-src 'self'; style-src 'self'; media-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        )),
    ]);
    if head {
        *response.body_mut() = Body::empty();
    }
    response
}

#[derive(Debug, PartialEq, Eq)]
pub enum LessonRead {
    SignIn,
    Forbidden,
    Missing,
    Allowed { number: LessonNo, video: bool },
}

pub(crate) fn lesson_number(value: &str) -> Option<LessonNo> {
    if value.starts_with('0') || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().map(LessonNo)
}

pub fn authorize_lesson_read(path: &str, access: Access, released: &[LessonNo]) -> LessonRead {
    let place = match access {
        Access::Available(place) => place,
        Access::SignedOut => return LessonRead::SignIn,
        Access::Lapsed | Access::Retry => return LessonRead::Forbidden,
    };
    let Some((number, file)) = path
        .strip_prefix("/course/lessons/")
        .and_then(|path| path.split_once('/'))
    else {
        return LessonRead::Missing;
    };
    let Some(number) = lesson_number(number) else {
        return LessonRead::Missing;
    };
    if !matches!(file, "" | "video.mp4") || !released.contains(&number) {
        return LessonRead::Missing;
    }
    if place.current.is_none_or(|current| number > current.number) {
        return LessonRead::Forbidden;
    }
    LessonRead::Allowed {
        number,
        video: file == "video.mp4",
    }
}

pub(crate) fn cookie_value<'a>(headers: &'a HeaderMap, key: &str) -> Option<&'a str> {
    let mut values = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .filter_map(|(name, value)| (name == key).then_some(value));
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

fn one_header<'a>(headers: &'a HeaderMap, name: &'static str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(value)
}

pub(crate) fn form_write<'a>(
    headers: &'a HeaderMap,
    cookie: &str,
    token: &'a str,
) -> Option<Write<'a>> {
    let origin = match one_header(headers, "origin") {
        // A form navigation under no-referrer can carry an opaque Origin.
        // Fetch Metadata identifies the same-origin browser submission, and
        // the caller still verifies the cookie-bound form token.
        Some("null") if one_header(headers, "sec-fetch-site") == Some("same-origin") => None,
        Some("null") => return None,
        None if headers.contains_key(header::ORIGIN) => return None,
        origin => origin,
    };
    Some(Write {
        handle: cookie_value(headers, cookie)?,
        form_token: token,
        origin,
    })
}

pub(crate) fn signed_out() -> Response {
    Redirect::to(SIGN_IN).into_response()
}

pub(crate) fn error(status: StatusCode, title: &str, message: &str, help: &str) -> Response {
    (status, Html(reader::document(title, message, help))).into_response()
}

fn unavailable(help: &str) -> Response {
    error(
        StatusCode::SERVICE_UNAVAILABLE,
        "Course unavailable",
        "Try again later. Your place is saved.",
        help,
    )
}

fn unavailable_after_failure(help: &str, operation: &'static str) -> Response {
    tracing::warn!(operation, "course request failed");
    unavailable(help)
}

fn denied(help: &str) -> Response {
    error(
        StatusCode::FORBIDDEN,
        "Lesson unavailable",
        "This reading is not available to your current session. <a href=\"/journal/\">Open your journal</a>.",
        help,
    )
}

pub(crate) fn missing(help: &str) -> Response {
    error(
        StatusCode::NOT_FOUND,
        "Page not found",
        "Return to your place to find the lessons available to you.",
        help,
    )
}

async fn missing_route<P, S, C>(State(app): State<Arc<App<P, S, C>>>) -> Response {
    missing(&app.help)
}

impl<P, S, C: Clock + Send + Sync> App<P, S, C> {
    pub(crate) async fn session(
        &self,
        headers: &HeaderMap,
        renew: bool,
    ) -> Result<Option<Session>, StoreError> {
        let Some(handle) = cookie_value(headers, session::COOKIE_NAME) else {
            return Ok(None);
        };
        self.security
            .read(&self.pool, handle, &self.clock, renew)
            .await
    }

    async fn access(&self, headers: &HeaderMap, renew: bool) -> Result<Access, StoreError> {
        match self.session(headers, renew).await? {
            Some(session) => store::read_access(&self.pool, &session, &self.clock).await,
            None => Ok(Access::SignedOut),
        }
    }

    async fn bundle(&self) -> Result<Option<Bundle>, StoreError> {
        let Some(digest) = store::active_digest(&self.pool).await? else {
            return Ok(None);
        };
        let root = self.editions.clone();
        let verified = tokio::task::spawn_blocking(move || Bundle::active(&root, &digest)).await;
        match verified {
            Ok(Ok(bundle)) => Ok(Some(bundle)),
            _ => {
                tracing::error!("active course edition is unavailable");
                Ok(None)
            }
        }
    }
}

pub(crate) fn foreground(request: &Request) -> bool {
    request.method() == Method::GET
        && !request.headers().contains_key("purpose")
        && !request.headers().contains_key("sec-purpose")
}

async fn home<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    request: Request,
) -> Response {
    show_progress(&app, request, true).await
}

async fn progress<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    request: Request,
) -> Response {
    show_progress(&app, request, false).await
}

async fn show_progress<P, S, C: Clock + Send + Sync>(
    app: &App<P, S, C>,
    request: Request,
    full: bool,
) -> Response {
    let place = match app
        .access(request.headers(), full && foreground(&request))
        .await
    {
        Ok(Access::Available(place)) => place,
        Ok(Access::SignedOut) => return signed_out(),
        Ok(Access::Lapsed) => return denied(&app.help),
        Ok(Access::Retry) => return unavailable(&app.help),
        Err(_) => return unavailable_after_failure(&app.help, "read progress access"),
    };
    let token = cookie_value(request.headers(), session::COOKIE_NAME)
        .and_then(|handle| app.security.form_token(handle))
        .unwrap_or_default();
    let Ok(bundle) = app.bundle().await else {
        return unavailable_after_failure(&app.help, "look up active edition for progress");
    };
    let numbers = bundle.as_ref().map(Bundle::numbers).unwrap_or_default();
    let controls = reader::controls(place, numbers, &token, app.clock.now(), &app.help);
    Html(if full {
        reader::index(&controls, place, &token, &app.help)
    } else {
        controls
    })
    .into_response()
}

async fn lesson<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    request: Request,
) -> Response {
    let path = request.uri().path();
    let renew = path.ends_with('/') && foreground(&request);
    let place = match app.access(request.headers(), renew).await {
        Ok(Access::SignedOut) => return signed_out(),
        Ok(Access::Lapsed) => return denied(&app.help),
        Ok(Access::Retry) => return unavailable(&app.help),
        Err(_) => return unavailable_after_failure(&app.help, "read lesson access"),
        Ok(Access::Available(place)) => place,
    };
    let bundle = match app.bundle().await {
        Ok(Some(bundle)) => bundle,
        Ok(None) => return unavailable(&app.help),
        Err(_) => return unavailable_after_failure(&app.help, "look up active edition for lesson"),
    };
    let (number, video) =
        match authorize_lesson_read(path, Access::Available(place), bundle.numbers()) {
            LessonRead::Allowed { number, video } => (number, video),
            LessonRead::Forbidden => return denied(&app.help),
            _ => return missing(&app.help),
        };
    let head = request.method() == Method::HEAD;
    let file = match bundle.lesson_file(number, video) {
        Ok(Some(file)) => file,
        Ok(None) => return missing(&app.help),
        Err(_) => return unavailable_after_failure(&app.help, "open lesson file"),
    };
    if video {
        return media::video(file, request.headers(), head)
            .await
            .unwrap_or_else(|_| unavailable_after_failure(&app.help, "prepare lesson video"));
    }
    let token = cookie_value(request.headers(), session::COOKIE_NAME)
        .and_then(|handle| app.security.form_token(handle))
        .unwrap_or_default();
    let completion = reader::lesson_completion(place, number, &token);
    let html = tokio::task::spawn_blocking(move || {
        let mut body = String::new();
        file.take(4 * 1024 * 1024 + 1).read_to_string(&mut body)?;
        if body.len() > 4 * 1024 * 1024 {
            return Err(std::io::Error::other("lesson is too large"));
        }
        Ok(reader::reading_document(number, &body, &completion))
    })
    .await;
    match html {
        Ok(Ok(html)) => Html(html).into_response(),
        _ => unavailable_after_failure(&app.help, "read lesson text"),
    }
}

#[derive(Deserialize)]
struct Change {
    token: String,
    number: String,
    revision: i64,
    zone: Option<String>,
}

async fn change_place<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    axum::extract::Path(action): axum::extract::Path<String>,
    headers: HeaderMap,
    Form(form): Form<Change>,
) -> Response {
    let Some(write) = form_write(&headers, session::COOKIE_NAME, &form.token) else {
        return denied(&app.help);
    };
    if app.security.browser_write(write, b"session").is_none() {
        return denied(&app.help);
    }
    let command = match (action.as_str(), form.zone.as_deref()) {
        ("begin", Some(zone)) => match zone.parse() {
            Ok(zone) => Action::Begin(zone),
            Err(_) => {
                return error(
                    StatusCode::BAD_REQUEST,
                    "Invalid time zone",
                    "Choose a named time zone before beginning.",
                    &app.help,
                );
            }
        },
        ("complete", None) => Action::Complete,
        ("next", None) => Action::OpenNext,
        _ => return missing(&app.help),
    };
    let Some(number) = lesson_number(&form.number) else {
        return error(
            StatusCode::BAD_REQUEST,
            "Invalid lesson",
            "Return to your place and try again.",
            &app.help,
        );
    };
    let session = match app.session(&headers, true).await {
        Ok(Some(session)) => session,
        Ok(None) => return signed_out(),
        Err(_) => return unavailable_after_failure(&app.help, "read session for progress change"),
    };
    let Ok(bundle) = app.bundle().await else {
        return unavailable_after_failure(&app.help, "look up active edition for progress change");
    };
    let release = bundle.as_ref().map(Bundle::release);
    let action = Command {
        revision: form.revision,
        number,
        action: command,
    };
    match store::apply(&app.pool, &session, action, release.as_ref(), &app.clock).await {
        Ok(store::Outcome::Denied) => denied(&app.help),
        Ok(_) => Redirect::to("/course/").into_response(),
        Err(_) => unavailable_after_failure(&app.help, "change progress"),
    }
}

async fn sign_in<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
) -> Response {
    if let Some(token) = cookie_value(&headers, CHALLENGE)
        .and_then(|handle| app.security.challenge_form_token(handle))
    {
        return Html(reader::sign_in(&token, "", &app.help)).into_response();
    }
    let Ok(challenge) = app.security.challenge() else {
        return unavailable_after_failure(&app.help, "create sign-in challenge");
    };
    let cookie = format!(
        "{CHALLENGE}={}; Path=/; Secure; HttpOnly; SameSite=Lax",
        challenge.handle
    );
    (
        [(header::SET_COOKIE, cookie)],
        Html(reader::sign_in(&challenge.form_token, "", &app.help)),
    )
        .into_response()
}

#[derive(Deserialize)]
struct RequestCode {
    token: String,
    mailbox: String,
}

async fn request_code<P: Purchases, S: Sender, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
    Form(form): Form<RequestCode>,
) -> Response {
    if let Some(write) = form_write(&headers, CHALLENGE, &form.token) {
        if app
            .security
            .browser_write(Write { ..write }, b"challenge")
            .is_none()
        {
            return denied(&app.help);
        }
        app.login
            .request(
                write,
                &form.mailbox,
                b"course",
                &app.purchases,
                &app.sender,
                &app.clock,
            )
            .await;
    } else {
        return denied(&app.help);
    }
    Html(reader::sign_in(&form.token, Requested::MESSAGE, &app.help)).into_response()
}

#[derive(Deserialize)]
struct Code {
    token: String,
    code: String,
}

async fn complete_sign_in<P: Purchases, S: Sender, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
    Form(form): Form<Code>,
) -> Response {
    let Some(write) = form_write(&headers, CHALLENGE, &form.token) else {
        return denied(&app.help);
    };
    match app
        .login
        .complete(write, &form.code, &app.purchases, &app.clock)
        .await
    {
        Ok(Some(browser)) => {
            let mut response = Redirect::to("/course/").into_response();
            let cookie = session::cookie(&browser.handle).expect("valid session handle");
            response.headers_mut().append(
                header::SET_COOKIE,
                cookie.parse().expect("valid session cookie"),
            );
            response.headers_mut().append(
                header::SET_COOKIE,
                HeaderValue::from_static(
                    "__Host-course-challenge=; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=0",
                ),
            );
            response
        }
        Ok(None) => (
            StatusCode::FORBIDDEN,
            Html(reader::sign_in(
                &form.token,
                "This code could not be used. Request a new code and try again.",
                &app.help,
            )),
        )
            .into_response(),
        Err(_) => unavailable_after_failure(&app.help, "complete sign-in"),
    }
}

#[derive(Deserialize)]
struct Logout {
    token: String,
}

async fn sign_out<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
    Form(form): Form<Logout>,
) -> Response {
    let Some(write) = form_write(&headers, session::COOKIE_NAME, &form.token) else {
        return denied(&app.help);
    };
    match app.security.logout(&app.pool, write, &app.clock).await {
        Ok(true) => (
            [(header::SET_COOKIE, session::clear_cookie())],
            Redirect::to(SIGN_IN),
        )
            .into_response(),
        Ok(false) => denied(&app.help),
        Err(_) => unavailable_after_failure(&app.help, "sign out"),
    }
}

async fn webhook<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some((queue, verifier)) = &app.webhook else {
        return missing(&app.help);
    };
    let Some(id) = one_header(&headers, "webhook-id") else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let signed = polar::Headers {
        id,
        timestamp: one_header(&headers, "webhook-timestamp").unwrap_or_default(),
        signature: one_header(&headers, "webhook-signature").unwrap_or_default(),
        api_version: one_header(&headers, "polar-api-version").unwrap_or_default(),
    };
    let status = queue
        .receive_notice(verifier, signed, &body, app.clock.now())
        .await;
    StatusCode::from_u16(status)
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms_with_a_null_origin_require_same_origin_fetch_metadata() {
        let mut headers = HeaderMap::new();
        headers.insert(header::COOKIE, HeaderValue::from_static("form=example"));
        headers.insert(header::ORIGIN, HeaderValue::from_static("null"));
        assert!(form_write(&headers, "form", "token").is_none());

        headers.insert("sec-fetch-site", HeaderValue::from_static("cross-site"));
        assert!(form_write(&headers, "form", "token").is_none());

        headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
        let write = form_write(&headers, "form", "token").expect("same-origin form");
        assert_eq!(write.origin, None);
        assert_eq!(write.handle, "example");
        assert_eq!(write.form_token, "token");

        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://other.example.org"),
        );
        let write = form_write(&headers, "form", "token")
            .expect("explicit origin is passed for validation");
        assert_eq!(write.origin, Some("https://other.example.org"));
    }
}
