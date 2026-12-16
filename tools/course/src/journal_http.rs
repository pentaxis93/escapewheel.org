use std::fmt::Write as _;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::FormRejection;
use axum::extract::{DefaultBodyLimit, Form, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::auth::Proof;
use crate::clock::Clock;
use crate::edition::LessonNo;
use crate::http::{self, App};
use crate::journal::{self, Editor, Read, Save, Version};
use crate::mail::Sender;
use crate::reader::{escape, fill};
use crate::session::{COOKIE_NAME, Write};

const DOCUMENT: &str = include_str!("../templates/journal.html");
const SCRIPT: &str = include_str!("../assets/journal.js");
const SAVE_FORM_BYTES: usize = journal::MAX_BODY_BYTES * 3 + 1024;

pub(crate) fn routes<
    P: Send + Sync + 'static,
    S: Sender + 'static,
    C: Clock + Send + Sync + 'static,
>() -> Router<Arc<App<P, S, C>>> {
    Router::new()
        .route("/journal/", get(index))
        .route("/journal/session/", get(session_status))
        .route(
            "/journal/journal.js",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    SCRIPT,
                )
            }),
        )
        .route(
            "/journal/{lesson}/",
            get(editor)
                .post(save)
                .layer(DefaultBodyLimit::max(SAVE_FORM_BYTES)),
        )
        .route("/journal/export/", get(proof).post(submit_proof))
        .route("/journal/erase/", get(proof).post(submit_proof))
        .route("/journal/{lesson}/erase/", get(proof).post(submit_proof))
}

fn token<P, S, C>(app: &App<P, S, C>, headers: &HeaderMap) -> String {
    http::cookie_value(headers, COOKIE_NAME)
        .and_then(|handle| app.security.form_token(handle))
        .unwrap_or_default()
}

fn page(
    title: &str,
    path: &str,
    token: &str,
    validity: std::ops::Range<DateTime<Utc>>,
    help: &str,
    status: &str,
    content: &str,
) -> Html<String> {
    let expires = validity.end;
    let remaining = (expires - validity.start).num_milliseconds().max(0);
    Html(fill(
        DOCUMENT,
        &[
            ("title", &escape(title)),
            ("page", &escape(path)),
            ("token", &escape(token)),
            ("expires", &expires.to_rfc3339()),
            ("expires_after", &remaining.to_string()),
            ("status", &escape(status)),
            ("content", content),
            ("help", &escape(help)),
        ],
    ))
}

fn expired(help: &str) -> Response {
    http::error(
        StatusCode::UNAUTHORIZED,
        "Sign in again",
        "This session has ended. <a href=\"/course/sign-in/\">Sign in</a> to see your saved writing.",
        help,
    )
}

fn unavailable(help: &str) -> Response {
    http::error(
        StatusCode::FORBIDDEN,
        "Writing is unavailable",
        "Writing requires current access and an opened lesson. You can still return to <a href=\"/journal/\">your saved journal</a>.",
        help,
    )
}

fn store_failure(help: &str) -> Response {
    tracing::warn!("course journal storage operation failed");
    http::error(
        StatusCode::SERVICE_UNAVAILABLE,
        "The journal is temporarily unavailable",
        "The service could not confirm this request. Check your saved journal before trying again.",
        help,
    )
}

fn invalid_text(help: &str) -> Response {
    http::error(
        StatusCode::PAYLOAD_TOO_LARGE,
        "The entry could not be saved",
        "Use plain text without null characters, up to 64 KiB per entry.",
        help,
    )
}

async fn session_status<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    headers: HeaderMap,
) -> Response {
    let verified = headers
        .get("x-course-form-token")
        .and_then(|value| value.to_str().ok())
        .and_then(|token| http::form_write(&headers, COOKIE_NAME, token))
        .and_then(|write| app.security.browser_write(write, b"session"))
        .is_some();
    if !verified {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match app.session(&headers, false).await {
        Ok(Some(_)) => StatusCode::NO_CONTENT.into_response(),
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

async fn index<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    request: Request,
) -> Response {
    let headers = request.headers();
    let session = match app.session(headers, http::foreground(&request)).await {
        Ok(Some(session)) => session,
        Ok(None) => return http::signed_out(),
        Err(_) => return store_failure(&app.help),
    };
    let index = match journal::index(&app.pool, &session, &app.clock).await {
        Ok(Some(index)) => index,
        Ok(None) => return http::signed_out(),
        Err(_) => return store_failure(&app.help),
    };
    let mut content = String::new();
    if index.lessons.is_empty() {
        content.push_str("<p>Your journal has no saved entries.</p>");
    } else {
        content.push_str("<ul>");
        for lesson in index.lessons {
            let _ = write!(
                content,
                "<li><a href=\"/journal/{lesson}/\">Lesson {lesson}</a></li>"
            );
        }
        content.push_str("</ul>");
    }
    content.push_str(
        "<p><a href=\"/journal/export/\">Download journal</a> · <a href=\"/journal/erase/\">Erase journal</a> · <a href=\"/account/\">Your account</a></p>",
    );
    page(
        "Your journal",
        "/journal/",
        &token(&app, headers),
        app.clock.now()..index.expires,
        &app.help,
        "",
        &content,
    )
    .into_response()
}

struct View<'a> {
    status: &'a str,
    submitted: Option<&'a str>,
    erased: bool,
}

impl<'a> View<'a> {
    fn normal(status: &'a str) -> Self {
        Self {
            status,
            submitted: None,
            erased: false,
        }
    }
}

fn editor_page(
    number: LessonNo,
    editor: Editor,
    token: &str,
    view: View<'_>,
    now: DateTime<Utc>,
    help: &str,
) -> Html<String> {
    let number = number.0;
    let path = format!("/journal/{number}/");
    let mut content = String::new();
    let saved = editor
        .entry
        .as_ref()
        .map(|entry| entry.body.as_str())
        .unwrap_or_default();
    if let Some(entry) = &editor.entry {
        let saved_at = entry.saved_at;
        let _ = write!(
            content,
            "<p>Saved <time datetime=\"{}\">{}</time>.</p>",
            saved_at.to_rfc3339(),
            saved_at.date_naive(),
        );
    }
    if view.submitted.is_some() {
        let _ = write!(
            content,
            "<h2>Currently saved</h2><pre>{}</pre>",
            escape(saved)
        );
    }
    if editor.writable && !view.erased {
        let label = if view.submitted.is_some() {
            "Words to reconcile"
        } else {
            "Your words"
        };
        let revision = editor.version.revision.unwrap_or(0);
        let _ = write!(
            content,
            "<form method=\"post\" action=\"{path}\" id=\"journal-save\">
               <input type=\"hidden\" name=\"token\" value=\"{}\">
               <input type=\"hidden\" name=\"generation\" value=\"{}\">
               <input type=\"hidden\" name=\"revision\" value=\"{revision}\">
               <p><label for=\"journal-body\">{label}</label></p>
               <textarea name=\"body\" id=\"journal-body\" rows=\"12\" autocomplete=\"off\">\n{}</textarea>
               <button>Save</button>
             </form>",
            escape(token),
            editor.version.generation,
            escape(view.submitted.unwrap_or(saved)),
        );
    } else if let Some(submitted) = view.submitted {
        let _ = write!(
            content,
            "<h2>Your submitted words</h2><pre>{}</pre><p><a href=\"{path}\">Open a fresh form</a></p>",
            escape(submitted),
        );
    } else {
        let _ = write!(content, "<pre>{}</pre>", escape(saved));
    }
    if editor.entry.is_some() {
        let _ = write!(
            content,
            "<p><a href=\"{path}erase/\">Erase this entry</a></p>"
        );
    }
    if editor.writable {
        let _ = write!(
            content,
            "<p><a href=\"/course/lessons/{number}/\">Return to lesson {number}</a></p>"
        );
    }
    page(
        &format!("Journal for lesson {number}"),
        &path,
        token,
        now..editor.expires,
        help,
        view.status,
        &content,
    )
}

async fn editor<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    request: Request,
) -> Response {
    let Some(number) = journal::path_lesson(request.uri().path()) else {
        return http::missing(&app.help);
    };
    let headers = request.headers();
    let session = match app.session(headers, http::foreground(&request)).await {
        Ok(Some(session)) => session,
        Ok(None) => return http::signed_out(),
        Err(_) => return store_failure(&app.help),
    };
    match journal::editor(&app.pool, &session, number, &app.clock).await {
        Ok(Read::Editor(editor)) => editor_page(
            number,
            editor,
            &token(&app, headers),
            View::normal(""),
            app.clock.now(),
            &app.help,
        )
        .into_response(),
        Ok(Read::SignedOut) => http::signed_out(),
        Ok(Read::Unavailable) => unavailable(&app.help),
        Err(_) => store_failure(&app.help),
    }
}

#[derive(Deserialize)]
struct Edit {
    token: String,
    generation: i64,
    revision: i64,
    body: String,
}

async fn save<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    form: Result<Form<Edit>, FormRejection>,
) -> Response {
    let Some(number) = journal::path_lesson(uri.path()) else {
        return http::missing(&app.help);
    };
    let Ok(Form(form)) = form else {
        return invalid_text(&app.help);
    };
    let Some(write) = http::form_write(&headers, COOKIE_NAME, &form.token) else {
        return expired(&app.help);
    };
    if app
        .security
        .browser_write(Write { ..write }, b"session")
        .is_none()
    {
        return expired(&app.help);
    }
    let session = match app.session(&headers, true).await {
        Ok(Some(session)) => session,
        Ok(None) => return expired(&app.help),
        Err(_) => return store_failure(&app.help),
    };
    let expected = Version {
        generation: form.generation,
        revision: (form.revision != 0).then_some(form.revision),
    };
    match journal::save(
        &app.pool, &session, number, expected, &form.body, &app.clock,
    )
    .await
    {
        Ok(Save::Saved(editor)) => editor_page(
            number,
            editor,
            &form.token,
            View::normal("Saved."),
            app.clock.now(),
            &app.help,
        )
        .into_response(),
        Ok(Save::Conflict { editor, erased }) => {
            let status = if erased {
                "An erasure changed this journal. These words were not saved."
            } else {
                "This entry changed before your save. Review both versions before saving again."
            };
            (
                StatusCode::CONFLICT,
                editor_page(
                    number,
                    editor,
                    &form.token,
                    View {
                        status,
                        submitted: Some(&form.body),
                        erased,
                    },
                    app.clock.now(),
                    &app.help,
                ),
            )
                .into_response()
        }
        Ok(Save::SignedOut) => expired(&app.help),
        Ok(Save::Unavailable) => unavailable(&app.help),
        Ok(Save::InvalidText) => invalid_text(&app.help),
        Err(_) => store_failure(&app.help),
    }
}

#[derive(Clone, Copy)]
enum Action {
    Export,
    Erase(Option<LessonNo>),
}

impl Action {
    fn from_path(path: &str) -> Option<Self> {
        match path {
            "/journal/export/" => Some(Self::Export),
            "/journal/erase/" => Some(Self::Erase(None)),
            _ => {
                let lesson_path = path.strip_suffix("erase/")?;
                Some(Self::Erase(Some(journal::path_lesson(lesson_path)?)))
            }
        }
    }

    fn path(self) -> String {
        match self {
            Self::Export => "/journal/export/".into(),
            Self::Erase(None) => "/journal/erase/".into(),
            Self::Erase(Some(number)) => format!("/journal/{}/erase/", number.0),
        }
    }

    fn proof(self) -> Proof {
        match self {
            Self::Export => Proof::Export,
            Self::Erase(_) => Proof::Delete,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Export => "Download journal",
            Self::Erase(None) => "Erase journal",
            Self::Erase(Some(_)) => "Erase entry",
        }
    }
}

fn proof_page(action: Action, token: &str, help: &str, message: &str) -> Html<String> {
    let title = action.title();
    let path = action.path();
    let token = escape(token);
    let confirmation = match action {
        Action::Export => "",
        Action::Erase(None) => {
            "<p>Erasing the journal removes all saved words. Your place in the course stays.</p><p><label><input type=\"checkbox\" required name=\"confirm\" value=\"erase\"> Erase all my journal entries</label></p>"
        }
        Action::Erase(Some(_)) => {
            "<p>Erasing the entry removes its saved words. Your place in the course stays.</p><p><label><input type=\"checkbox\" required name=\"confirm\" value=\"erase\"> Erase this entry</label></p>"
        }
    };
    Html(format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
         <title>{title} · Guided Practice</title><link rel=\"stylesheet\" href=\"/course/assets/course.css\">
         <main><h1>{title}</h1><p role=\"status\">{message}</p>
         <form method=\"post\" action=\"{path}\"><input type=\"hidden\" name=\"token\" value=\"{token}\">
         <button name=\"operation\" value=\"request\">Email me a code</button></form>
         <form method=\"post\" action=\"{path}\"><input type=\"hidden\" name=\"token\" value=\"{token}\">
         <p><label>Code from your email <input name=\"code\" inputmode=\"numeric\" required autocomplete=\"one-time-code\"></label></p>
         {confirmation}<button name=\"operation\" value=\"complete\">{title}</button></form>
         <p><a href=\"/journal/\">Your journal</a> · <a href=\"{}\">Help</a></p></main></html>",
        escape(help),
    ))
}

async fn proof<P, S, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    uri: axum::http::Uri,
    headers: HeaderMap,
) -> Response {
    let Some(action) = Action::from_path(uri.path()) else {
        return http::missing(&app.help);
    };
    match app.session(&headers, false).await {
        Ok(Some(_)) => proof_page(
            action,
            &token(&app, &headers),
            &app.help,
            "Confirm with a code from your email.",
        )
        .into_response(),
        Ok(None) => http::signed_out(),
        Err(_) => store_failure(&app.help),
    }
}

#[derive(Deserialize)]
struct ActionForm {
    token: String,
    operation: String,
    code: Option<String>,
    confirm: Option<String>,
}

async fn submit_proof<P, S: Sender, C: Clock + Send + Sync>(
    State(app): State<Arc<App<P, S, C>>>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    form: Result<Form<ActionForm>, FormRejection>,
) -> Response {
    let Some(action) = Action::from_path(uri.path()) else {
        return http::missing(&app.help);
    };
    let Ok(Form(form)) = form else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(write) = http::form_write(&headers, COOKIE_NAME, &form.token) else {
        return expired(&app.help);
    };
    if app
        .security
        .browser_write(Write { ..write }, b"session")
        .is_none()
    {
        return expired(&app.help);
    }
    let session = match app.session(&headers, false).await {
        Ok(Some(session)) => session,
        Ok(None) => return expired(&app.help),
        Err(_) => return store_failure(&app.help),
    };
    match form.operation.as_str() {
        "request" => {
            if app
                .login
                .request_proof(write, action.proof(), b"course", &app.sender, &app.clock)
                .await
                .is_err()
            {
                return store_failure(&app.help);
            }
            proof_page(
                action,
                &form.token,
                &app.help,
                "Check your email for a code.",
            )
            .into_response()
        }
        "complete" => {
            if matches!(action, Action::Erase(_)) && form.confirm.as_deref() != Some("erase") {
                return (
                    StatusCode::BAD_REQUEST,
                    proof_page(
                        action,
                        &form.token,
                        &app.help,
                        "Confirm the erasure to continue.",
                    ),
                )
                    .into_response();
            }
            complete_action(&app, &session, write, action, &form).await
        }
        _ => StatusCode::BAD_REQUEST.into_response(),
    }
}

async fn complete_action<P, S, C: Clock + Send + Sync>(
    app: &App<P, S, C>,
    session: &crate::store::Session,
    write: Write<'_>,
    action: Action,
    form: &ActionForm,
) -> Response {
    let (owner, mut tx) = match app
        .login
        .consume_proof(
            write,
            action.proof(),
            form.code.as_deref().unwrap_or_default(),
            &app.clock,
        )
        .await
    {
        Ok(Some((owner, tx))) if owner == session.member_id => (owner, tx),
        Ok(_) => {
            return (
                StatusCode::FORBIDDEN,
                proof_page(
                    action,
                    &form.token,
                    &app.help,
                    "This code could not be used. Request a new code and try again.",
                ),
            )
                .into_response();
        }
        Err(_) => return store_failure(&app.help),
    };
    let result = match action {
        Action::Export => journal::entries(&mut tx, owner).await.map(|entries| {
            (
                [
                    (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
                    (
                        header::CONTENT_DISPOSITION,
                        "attachment; filename=\"guided-practice-journal.txt\"",
                    ),
                ],
                crate::export::text(&entries),
            )
                .into_response()
        }),
        Action::Erase(lesson) => journal::erase(&mut tx, owner, lesson)
            .await
            .map(|()| Redirect::to("/journal/").into_response()),
    };
    let Ok(response) = result else {
        return store_failure(&app.help);
    };
    if tx.commit().await.is_err() {
        return store_failure(&app.help);
    }
    response
}
