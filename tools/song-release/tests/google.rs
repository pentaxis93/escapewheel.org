mod common;

use common::standin::{Answer, Standin};
use serde_json::json;
use song_release::google::Api;
use song_release::google::Grant;
use song_release::ports::{Asked, Channel, Google};
use song_release::settings::Places;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_renewal_posts_the_refresh_token_and_keeps_the_access_token_off_the_disk() {
    let server = Standin::start();
    let (_, body) = include_str!("fixtures/google/renew.txt")
        .split_once('\n')
        .unwrap();
    server.answer("POST", "/token", Answer::json(200, body));
    let home = tempfile::tempdir().unwrap();
    let mut places = Places::read(home.path()).unwrap();
    places.token = format!("{}/token", server.address());
    places.api = format!("{}/api", server.address());
    places.upload = format!("{}/upload", server.address());
    fs::create_dir_all(&places.config).unwrap();
    let grant = json!({
        "client_id": "made-up.apps.googleusercontent.com",
        "client_secret": "GOCSPX-MADE-UP-SECRET",
        "refresh_token": "1//MADE-UP-REFRESH",
        "scopes": ["https://www.googleapis.com/auth/youtube.upload", "https://www.googleapis.com/auth/youtube.readonly"],
        "channel": { "id": "UCmadeup", "title": "Made-up channel", "handle": "@made-up", "uploads": "UUmadeup" },
        "granted": "2026-12-06T00:00:00Z"
    });
    let grant_path = places.grant_file();
    fs::write(&grant_path, serde_json::to_vec_pretty(&grant).unwrap()).unwrap();
    let mut api =
        Api::new(&places, &grant_path).unwrap_or_else(|_| panic!("read the made-up grant"));
    assert!(api.renew().is_ok(), "renew with the scripted token answer");

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/token");
    assert!(request.headers["content-type"].starts_with("application/x-www-form-urlencoded"));
    assert!(!request.headers.contains_key("authorization"));
    let form = std::str::from_utf8(&request.body)
        .unwrap()
        .split('&')
        .map(|pair| pair.split_once('=').unwrap())
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        form,
        BTreeMap::from([
            ("client_id", "made-up.apps.googleusercontent.com"),
            ("client_secret", "GOCSPX-MADE-UP-SECRET"),
            ("refresh_token", "1%2F%2FMADE-UP-REFRESH"),
            ("grant_type", "refresh_token"),
        ])
    );

    let disk = fs::read(&grant_path).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&disk).unwrap(),
        grant
    );
    for file in fs::read_dir(&places.config).unwrap() {
        let file = file.unwrap();
        assert_eq!(file.path(), grant_path, "only the grant is kept");
        assert!(
            !String::from_utf8_lossy(&fs::read(file.path()).unwrap())
                .contains("ya29.MADE-UP-ACCESS")
        );
    }
    assert!(!places.state.exists(), "renewal makes no state or log");
    server.finish();
}

fn fixture(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/google")
        .join(format!("{name}.txt"));
    fs::read_to_string(path)
        .unwrap()
        .split_once('\n')
        .unwrap()
        .1
        .to_string()
}

struct Setup {
    home: tempfile::TempDir,
    places: Places,
}

impl Setup {
    fn new(server: &Standin) -> Self {
        let home = tempfile::tempdir().unwrap();
        let mut places = Places::read(home.path()).unwrap();
        places.token = format!("{}/token", server.address());
        places.api = format!("{}/api", server.address());
        places.upload = format!("{}/upload", server.address());
        fs::create_dir_all(&places.config).unwrap();
        fs::write(places.grant_file(), serde_json::to_vec(&json!({
            "client_id":"made-up.apps.googleusercontent.com",
            "client_secret":"GOCSPX-MADE-UP-SECRET",
            "refresh_token":"1//MADE-UP-REFRESH",
            "scopes":["https://www.googleapis.com/auth/youtube.upload","https://www.googleapis.com/auth/youtube.readonly"],
            "channel":{"id":"UCmadeup","title":"Made-up channel","handle":"@made-up","uploads":"UUmadeup"},
            "granted":"2026-12-06T00:00:00Z"
        })).unwrap()).unwrap();
        Self { home, places }
    }

    fn api(&self) -> Api {
        Api::new(&self.places, &self.places.grant_file())
            .unwrap_or_else(|_| panic!("read the made-up grant"))
    }

    fn renewed(&self, server: &Standin) -> Api {
        server.answer("POST", "/token", Answer::json(200, &fixture("renew")));
        let mut api = self.api();
        assert!(api.renew().is_ok());
        api
    }

    fn video(&self) -> std::path::PathBuf {
        let path = self.home.path().join("made-up.mp4");
        fs::write(&path, b"0123456789").unwrap();
        path
    }
}

fn response(status: u16, headers: &[(&str, &str)], body: &str) -> Answer {
    Answer::Response {
        status,
        headers: headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        body: body.as_bytes().to_vec(),
    }
}

fn error(status: u16, reason: &str) -> Answer {
    let mut value: serde_json::Value = serde_json::from_str(&fixture("api-error")).unwrap();
    value["error"]["code"] = status.into();
    value["error"]["errors"][0]["reason"] = reason.into();
    Answer::json(status, &value.to_string())
}

const LIST: &str = "/api/playlistItems?part=snippet%2Cstatus&playlistId=UUmadeup&maxResults=50";

#[test]
fn a_rotated_refresh_token_is_on_disk_before_the_next_call() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    server.answer(
        "POST",
        "/token",
        Answer::json(200, &fixture("renew-rotated")),
    );
    let path = setup.places.grant_file();
    server.on("GET", LIST, move |request| {
        let disk: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(disk["refresh_token"], "1//MADE-UP-REFRESH-ROTATED");
        assert!(!disk.to_string().contains("ya29.MADE-UP-ACCESS"));
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            request.headers["authorization"],
            "Bearer ya29.MADE-UP-ACCESS-ROTATED"
        );
        Answer::json(200, "{\"items\":[]}")
    });
    let mut api = setup.api();
    assert!(api.renew().is_ok());
    assert!(matches!(api.uploads(), Ok(v) if v.is_empty()));
    server.finish();
}

#[test]
fn invalid_grant_and_invalid_client_are_a_refused_grant() {
    for (status, name, reason) in [
        (400, "invalid-grant", "invalid_grant"),
        (401, "invalid-client", "invalid_client"),
    ] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        server.answer("POST", "/token", Answer::json(status, &fixture(name)));
        assert!(matches!(setup.api().renew(), Err(Google::Refused(r)) if r.contains(reason)));
        server.finish();
    }
}

#[test]
fn no_grants_file_is_a_refused_grant() {
    let home = tempfile::tempdir().unwrap();
    assert!(matches!(
        Grant::read(&home.path().join("absent.json")),
        Err(Google::Refused(_))
    ));
}

#[test]
fn the_token_endpoint_down_or_busy_is_unreachable() {
    for answer in [
        Answer::Close,
        error(429, "rateLimitExceeded"),
        error(500, "backendError"),
    ] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        server.answer("POST", "/token", answer);
        assert!(matches!(setup.api().renew(), Err(Google::Unreachable(_))));
        server.finish();
    }
}

#[test]
fn a_call_before_any_renewal_is_refused_and_sends_nothing() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.api();
    let session = format!("{}/session", server.address());
    let video = setup.video();
    assert!(matches!(api.uploads(),Err(Google::Refused(s)) if s.contains("did not renew")));
    assert!(matches!(api.open("{}", 10), Err(Google::Refused(_))));
    assert!(matches!(
        api.send(&session, &video, 0, 10),
        Err(Google::Refused(_))
    ));
    assert!(matches!(api.ask(&session, 10), Err(Google::Refused(_))));
    assert!(server.requests().is_empty());
    server.finish();
}

#[test]
fn the_uploads_are_listed_fifty_to_a_call_to_the_last_page_with_each_videos_privacy() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer("GET", LIST, Answer::json(200, &fixture("uploads-1")));
    server.answer(
        "GET",
        &format!("{LIST}&pageToken=MADE-UP-NEXT"),
        Answer::json(200, &fixture("uploads-2")),
    );
    let videos = api.uploads().unwrap_or_else(|_| panic!("read both pages"));
    assert_eq!(videos.len(), 2);
    for (i, privacy) in ["public", "private"].iter().enumerate() {
        assert_eq!(videos[i].id, format!("made-up-video-{}", i + 1));
        assert_eq!(videos[i].title, format!("Made-up song {}", i + 1));
        assert_eq!(videos[i].description, "Made-up description");
        assert_eq!(videos[i].privacy.as_deref(), Some(*privacy));
    }
    for request in server.requests().iter().skip(1) {
        assert_eq!(
            request.headers["authorization"],
            "Bearer ya29.MADE-UP-ACCESS"
        );
    }
    server.finish();
}

#[test]
fn a_channel_whose_playlist_is_not_found_lists_nothing() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer(
        "GET",
        LIST,
        Answer::json(404, &fixture("playlist-not-found")),
    );
    assert!(matches!(api.uploads(),Ok(v) if v.is_empty()));
    server.finish();
}

#[test]
fn a_session_is_opened_with_the_package_as_written() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    let session = format!("{}/session?upload_id=MADE-UP-SESSION", server.address());
    server.answer(
        "POST",
        "/upload?uploadType=resumable&part=snippet%2Cstatus",
        response(200, &[("Location", &session)], ""),
    );
    let package = "{\n  \"snippet\": {\"title\": \"Made-up song\"}, \"status\": {\"privacyStatus\": \"public\"}\n}\n";
    assert!(matches!(api.open(package,10),Ok(s) if s==session));
    let requests = server.requests();
    let sent = &requests[1];
    assert_eq!(sent.headers["authorization"], "Bearer ya29.MADE-UP-ACCESS");
    assert_eq!(sent.body, package.as_bytes());
    assert_eq!(
        sent.headers["content-type"],
        "application/json; charset=UTF-8"
    );
    assert_eq!(sent.headers["x-upload-content-type"], "video/mp4");
    assert_eq!(sent.headers["x-upload-content-length"], "10");
    server.finish();
}

#[test]
fn a_video_is_sent_whole_and_its_id_title_and_privacy_are_read() {
    for status in [200, 201] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer(
            "PUT",
            "/session",
            Answer::json(status, &fixture("video-public")),
        );
        let video = api
            .send(
                &format!("{}/session", server.address()),
                &setup.video(),
                0,
                10,
            )
            .unwrap_or_else(|_| panic!("send the video"));
        assert_eq!(video.id, "made-up-video-public");
        assert_eq!(video.title, "Made-up song public");
        assert_eq!(video.description, "Made-up description");
        assert_eq!(video.privacy.as_deref(), Some("public"));
        let requests = server.requests();
        assert_eq!(
            requests[1].headers["authorization"],
            "Bearer ya29.MADE-UP-ACCESS"
        );
        assert_eq!(requests[1].body, b"0123456789");
        assert_eq!(requests[1].headers["content-type"], "video/mp4");
        assert_eq!(requests[1].headers["content-length"], "10");
        server.finish();
    }
}

#[test]
fn a_session_asked_is_whole_holds_some_holds_none_or_is_gone() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    let session = format!("{}/session", server.address());
    for status in [200, 201] {
        server.answer(
            "PUT",
            "/session",
            Answer::json(status, &fixture("video-private")),
        );
        assert!(
            matches!(api.ask(&session,1000),Ok(Asked::Whole(v)) if v.id=="made-up-video-private" && v.privacy.as_deref()==Some("private"))
        );
    }
    server.answer(
        "PUT",
        "/session",
        response(308, &[("Range", "bytes=0-99")], ""),
    );
    assert!(matches!(api.ask(&session, 1000), Ok(Asked::Holds(100))));
    server.answer("PUT", "/session", response(308, &[], ""));
    assert!(matches!(api.ask(&session, 1000), Ok(Asked::Holds(0))));
    for status in [404, 410] {
        server.answer("PUT", "/session", response(status, &[], ""));
        assert!(matches!(api.ask(&session, 1000), Ok(Asked::Gone)));
    }
    for request in server.requests().iter().skip(1) {
        assert_eq!(
            request.headers["authorization"],
            "Bearer ya29.MADE-UP-ACCESS"
        );
        assert_eq!(request.headers["content-range"], "bytes */1000");
        assert!(request.body.is_empty());
    }
    server.finish();
}

#[test]
fn a_308_is_read_as_an_answer_and_nothing_is_followed() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer(
        "PUT",
        "/session",
        response(
            308,
            &[
                ("Range", "bytes=0-99"),
                ("Location", &format!("{}/must-not-follow", server.address())),
            ],
            "",
        ),
    );
    assert!(matches!(
        api.ask(&format!("{}/session", server.address()), 1000),
        Ok(Asked::Holds(100))
    ));
    assert_eq!(server.requests().len(), 2);
    server.finish();
}

#[test]
fn a_video_is_resumed_from_where_the_session_holds_it() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer(
        "PUT",
        "/session",
        Answer::json(200, &fixture("video-public")),
    );
    assert!(
        api.send(
            &format!("{}/session", server.address()),
            &setup.video(),
            4,
            10
        )
        .is_ok()
    );
    let requests = server.requests();
    assert_eq!(requests[1].headers["content-range"], "bytes 4-9/10");
    assert_eq!(requests[1].headers["content-length"], "6");
    assert_eq!(requests[1].body, b"456789");
    server.finish();
}

#[test]
fn a_send_from_the_files_end_or_past_it_is_refused() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    for from in [10, 11, u64::MAX] {
        assert!(matches!(
            api.send(
                &format!("{}/session", server.address()),
                &setup.video(),
                from,
                10
            ),
            Err(Google::Rejected(_))
        ));
    }
    assert_eq!(server.requests().len(), 1);
    server.finish();
}

#[test]
fn a_401_renews_once_and_tries_again_and_a_second_is_a_refused_grant() {
    for succeeds in [true, false] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer("PUT", "/session", error(401, "authError"));
        server.answer(
            "POST",
            "/token",
            Answer::json(200, &fixture("renew-rotated")),
        );
        server.answer(
            "PUT",
            "/session",
            if succeeds {
                Answer::json(201, &fixture("video-public"))
            } else {
                error(401, "authError")
            },
        );
        let result = api.send(
            &format!("{}/session", server.address()),
            &setup.video(),
            4,
            10,
        );
        if succeeds {
            assert!(result.is_ok());
        } else {
            assert!(matches!(result, Err(Google::Refused(_))));
        }
        let requests = server.requests();
        assert_eq!(requests.len(), 4);
        assert_eq!(requests[1].body, b"456789");
        assert_eq!(requests[3].body, b"456789");
        assert_eq!(
            requests[3].headers["authorization"],
            "Bearer ya29.MADE-UP-ACCESS-ROTATED"
        );
        server.finish();
    }
}

fn kind(error: Google) -> &'static str {
    match error {
        Google::Refused(_) => "refused",
        Google::Quota => "quota",
        Google::UploadLimit => "limit",
        Google::Forbidden(_) => "forbidden",
        Google::Rejected(_) => "rejected",
        Google::Unanswered(_) => "unanswered",
        Google::Unreachable(_) => "unreachable",
    }
}

#[test]
fn googles_answers_are_told_apart() {
    for (status, reason) in [(404, "notFound"), (410, "gone")] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer(
            "POST",
            "/upload?uploadType=resumable&part=snippet%2Cstatus",
            error(status, reason),
        );
        assert!(
            matches!(api.open("{}", 10), Err(Google::Rejected(r)) if r == reason),
            "open: status {status} reason {reason}"
        );
        server.finish();
    }
    for (status, reason) in [(404, "notFound"), (410, "gone"), (400, "invalidParameter")] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer("GET", LIST, Answer::json(200, &fixture("uploads-1")));
        server.answer(
            "GET",
            &format!("{LIST}&pageToken=MADE-UP-NEXT"),
            error(status, reason),
        );
        assert!(
            matches!(api.uploads(), Err(Google::Rejected(r)) if r == reason),
            "listing after the first page: status {status} reason {reason}"
        );
        server.finish();
    }
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.api();
    server.answer(
        "POST",
        "/token",
        Answer::json(403, r#"{"error":"access_denied"}"#),
    );
    assert!(matches!(api.renew(), Err(Google::Refused(r)) if r.contains("access_denied")));
    server.finish();

    for (status, reason, expected) in [
        (403, "insufficientPermissions", "refused"),
        (403, "quotaExceeded", "quota"),
        (400, "uploadLimitExceeded", "limit"),
        (403, "uploadLimitExceeded", "limit"),
        (403, "madeUpForbidden", "forbidden"),
        (408, "timeout", "unanswered"),
        (429, "rateLimitExceeded", "unanswered"),
        (500, "backendError", "unanswered"),
        (503, "backendError", "unanswered"),
        (400, "invalidTitle", "rejected"),
        (404, "notFound", "unanswered"),
        (410, "gone", "unanswered"),
    ] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer("PUT", "/session", error(status, reason));
        let result = api.send(
            &format!("{}/session", server.address()),
            &setup.video(),
            0,
            10,
        );
        assert_eq!(
            kind(result.err().expect("an API error")),
            expected,
            "status {status} reason {reason}"
        );
        server.finish();
    }
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer("PUT", "/session", Answer::Close);
    assert!(matches!(
        api.send(
            &format!("{}/session", server.address()),
            &setup.video(),
            0,
            10
        ),
        Err(Google::Unanswered(_))
    ));
    server.finish();
}

#[test]
fn a_session_at_another_host_another_port_or_in_the_clear_is_never_sent_to() {
    let server = Standin::start();
    let other = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    let port = server.address().rsplit(':').next().unwrap().to_string();
    for session in [
        format!("{}/session", other.address()),
        format!("http://localhost:{port}/session"),
        format!("https://127.0.0.1:{port}/session"),
        format!("http://made-up@127.0.0.1:{port}/session"),
        "not an address".into(),
    ] {
        assert!(matches!(api.ask(&session, 10), Err(Google::Rejected(_))));
        assert!(matches!(
            api.send(&session, &setup.video(), 0, 10),
            Err(Google::Rejected(_))
        ));
    }
    // HTTPS upload endpoints must also reject the same host's cleartext session.
    let mut https_places = Places::read(setup.home.path()).unwrap();
    https_places.token = setup.places.token.clone();
    https_places.upload = format!("https://127.0.0.1:{port}/upload");
    let mut https_api = Api::new(&https_places, &setup.places.grant_file())
        .unwrap_or_else(|_| panic!("read grant"));
    server.answer("POST", "/token", Answer::json(200, &fixture("renew")));
    assert!(https_api.renew().is_ok());
    assert!(matches!(
        https_api.ask(&format!("{}/session", server.address()), 10),
        Err(Google::Rejected(_))
    ));
    assert_eq!(server.requests().len(), 2);
    assert!(other.requests().is_empty());
    server.finish();
    other.finish();
}

fn assert_redacted(error: &Google, forbidden: &[&str]) {
    let text = format!("{error:?}\n{error}");
    for secret in forbidden {
        assert!(
            !text.contains(secret),
            "an error disclosed a sensitive value"
        );
    }
    let held = match error {
        Google::Refused(s)
        | Google::Rejected(s)
        | Google::Forbidden(s)
        | Google::Unanswered(s)
        | Google::Unreachable(s) => s.as_str(),
        Google::Quota | Google::UploadLimit => "",
    };
    for secret in forbidden {
        assert!(!held.contains(secret), "a Google value held sensitive text");
    }
}

#[test]
fn no_error_and_no_line_holds_a_token_a_secret_a_session_or_a_request() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    let session = format!("{}/session?upload_id=MADE-UP-SESSION", server.address());
    let secrets = [
        "ya29.MADE-UP-ACCESS",
        "1//MADE-UP-REFRESH",
        "GOCSPX-MADE-UP-SECRET",
        "made-up.apps.googleusercontent.com",
        session.as_str(),
        "Authorization",
        "Made-up raw text never copied",
    ];
    for (status, reason) in [
        (400, "invalidTitle"),
        (403, "insufficientPermissions"),
        (403, "quotaExceeded"),
        (403, "uploadLimitExceeded"),
        (403, "madeUpForbidden"),
        (404, "notFound"),
        (410, "gone"),
        (408, "timeout"),
        (429, "rateLimitExceeded"),
        (500, "backendError"),
        (403, secrets[0]),
        (403, secrets[1]),
        (400, secrets[2]),
        (403, secrets[3]),
        (403, session.as_str()),
        (403, "Authorization: Bearer ya29.MADE-UP-ACCESS"),
    ] {
        server.answer(
            "PUT",
            "/session?upload_id=MADE-UP-SESSION",
            error(status, reason),
        );
        let error = api
            .send(&session, &setup.video(), 0, 10)
            .err()
            .expect("scripted failure");
        assert_redacted(&error, &secrets);
    }
    server.answer("PUT", "/session?upload_id=MADE-UP-SESSION", Answer::Close);
    assert_redacted(
        &api.ask(&session, 10).err().expect("closed connection"),
        &secrets,
    );
    for (status, reason) in [
        (400, "invalid_grant"),
        (401, "invalid_client"),
        (403, "access_denied"),
        (429, "busy"),
        (500, "down"),
        (400, secrets[0]),
        (400, secrets[2]),
    ] {
        server.answer(
            "POST",
            "/token",
            Answer::json(
                status,
                &json!({"error":reason,"error_description":secrets.join(" ")}).to_string(),
            ),
        );
        assert_redacted(&api.renew().expect_err("refused renewal"), &secrets);
    }
    let path = setup.home.path().join("absent.json");
    assert_redacted(&Grant::read(&path).err().expect("missing grant"), &secrets);
    server.finish();
}

#[test]
fn a_401_retries_listing_opening_and_asking_once_each() {
    for call in ["list", "open", "ask"] {
        for succeeds in [true, false] {
            let server = Standin::start();
            let setup = Setup::new(&server);
            let mut api = setup.renewed(&server);
            let (method, path) = match call {
                "list" => ("GET", LIST),
                "open" => ("POST", "/upload?uploadType=resumable&part=snippet%2Cstatus"),
                _ => ("PUT", "/session"),
            };
            server.answer(method, path, error(401, "authError"));
            server.answer("POST", "/token", Answer::json(200, &fixture("renew")));
            let session = format!("{}/session", server.address());
            server.answer(
                method,
                path,
                if !succeeds {
                    error(401, "authError")
                } else {
                    match call {
                        "list" => Answer::json(200, "{\"items\":[]}"),
                        "open" => response(200, &[("Location", &session)], ""),
                        _ => response(308, &[], ""),
                    }
                },
            );
            let result = match call {
                "list" => api.uploads().map(|_| ()),
                "open" => api.open("{}", 10).map(|_| ()),
                _ => api.ask(&session, 10).map(|_| ()),
            };
            if succeeds {
                assert!(result.is_ok());
            } else {
                assert!(matches!(result, Err(Google::Refused(_))));
            }
            assert_eq!(server.requests().len(), 4);
            server.finish();
        }
    }
}

#[test]
fn an_unreadable_or_malformed_answer_never_becomes_a_video() {
    for body in ["not JSON", "{}", "{\"id\":\"made-up\"}"] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer("PUT", "/session", Answer::json(200, body));
        assert!(matches!(
            api.ask(&format!("{}/session", server.address()), 10),
            Err(Google::Unanswered(_))
        ));
        server.finish();
    }
}

#[test]
fn an_invalid_range_is_unanswered_instead_of_an_offset() {
    for range in ["bytes=1-9", "bytes=0-wrong", "bytes=0-18446744073709551615"] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        server.answer("PUT", "/session", response(308, &[("Range", range)], ""));
        assert!(matches!(
            api.ask(&format!("{}/session", server.address()), 10),
            Err(Google::Unanswered(_))
        ));
        server.finish();
    }
}

#[test]
fn a_grant_is_replaced_whole_at_mode_0600_and_a_failed_write_leaves_the_previous_one() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let path = setup.places.grant_file();
    let grant = Grant::read(&path).unwrap_or_else(|_| panic!("read grant"));
    assert!(grant.write(&path).is_ok());
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let before = fs::read(&path).unwrap();
    let blocked = setup.places.config.join("blocked");
    fs::create_dir(&blocked).unwrap();
    assert!(grant.write(&blocked).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(&setup.places.config).unwrap().count(), 2);
    server.finish();
}

#[test]
fn a_refused_renewal_cannot_echo_the_previous_access_token() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.api();
    server.answer(
        "POST",
        "/token",
        Answer::json(200, "{\"access_token\":\"MADEUPALPHANUMERICACCESS\"}"),
    );
    assert!(api.renew().is_ok());
    server.answer(
        "POST",
        "/token",
        Answer::json(400, "{\"error\":\"MADEUPALPHANUMERICACCESS\"}"),
    );
    let error = api.renew().expect_err("refused renewal");
    assert_redacted(&error, &["MADEUPALPHANUMERICACCESS"]);
    server.finish();
}

#[test]
fn a_listing_renews_only_once_across_all_of_its_pages() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer("GET", LIST, error(401, "authError"));
    server.answer("POST", "/token", Answer::json(200, &fixture("renew")));
    server.answer("GET", LIST, Answer::json(200, &fixture("uploads-1")));
    let next = format!("{LIST}&pageToken=MADE-UP-NEXT");
    server.answer("GET", &next, error(401, "authError"));
    // Leave a detectable answer for an unwanted second renewal, rather than
    // letting an unscripted request obscure the behavioral failure.
    server.answer("POST", "/token", Answer::json(200, &fixture("renew")));
    server.answer("GET", &next, Answer::json(200, &fixture("uploads-2")));
    assert!(matches!(api.uploads(), Err(Google::Refused(_))));
    assert_eq!(server.requests().len(), 5);
}

#[test]
fn a_call_without_renewal_refuses_even_an_invalid_session_or_offset() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.api();
    assert!(
        matches!(api.ask("invalid session",10), Err(Google::Refused(s)) if s.contains("did not renew"))
    );
    assert!(
        matches!(api.send("invalid session", &setup.video(),10,10), Err(Google::Refused(s)) if s.contains("did not renew"))
    );
    assert!(server.requests().is_empty());
    server.finish();
}

#[test]
fn a_session_reports_its_inclusive_range_for_the_caller_to_reconcile() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer(
        "PUT",
        "/session",
        response(308, &[("Range", "bytes=0-10")], ""),
    );
    assert!(matches!(
        api.ask(&format!("{}/session", server.address()), 10),
        Ok(Asked::Holds(11))
    ));
    server.finish();
}
