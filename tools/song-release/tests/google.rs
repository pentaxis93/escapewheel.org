mod common;

use common::standin::{Answer, Standin};
use serde_json::json;
use song_release::google::Api;
use song_release::google::Grant;
use song_release::ports::{Channel, Google};
use song_release::settings::Places;
use std::fs;
use std::os::unix::fs::PermissionsExt;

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
        write_grant(&places);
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

fn write_grant(places: &Places) {
    fs::create_dir_all(&places.config).unwrap();
    fs::write(places.grant_file(), serde_json::to_vec(&json!({
        "client_id":"made-up.apps.googleusercontent.com",
        "client_secret":"GOCSPX-MADE-UP-SECRET",
        "refresh_token":"1//MADE-UP-REFRESH",
        "scopes":["https://www.googleapis.com/auth/youtube.upload","https://www.googleapis.com/auth/youtube.readonly"],
        "channel":{"id":"UCmadeup","title":"Made-up channel","handle":"@made-up","uploads":"UUmadeup"},
        "granted":"2026-12-06T00:00:00Z"
    })).unwrap()).unwrap();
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
    for (status, name, _reason) in [
        (400, "invalid-grant", "invalid_grant"),
        (401, "invalid-client", "invalid_client"),
    ] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        server.answer("POST", "/token", Answer::json(status, &fixture(name)));
        assert!(matches!(setup.api().renew(), Err(Google::Refused)));
        server.finish();
    }
}

#[test]
fn no_grants_file_is_a_refused_grant() {
    let home = tempfile::tempdir().unwrap();
    assert!(matches!(
        Grant::read(&home.path().join("absent.json")),
        Err(Google::Refused)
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
        assert!(matches!(setup.api().renew(), Err(Google::Unreachable)));
        server.finish();
    }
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
fn a_missing_playlist_cannot_be_mistaken_for_an_empty_one() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    server.answer(
        "GET",
        LIST,
        Answer::json(404, &fixture("playlist-not-found")),
    );
    assert!(matches!(api.uploads(), Err(Google::Rejected)));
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
            .send(&format!("{}/session", server.address()), &setup.video(), 10)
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
        assert!(matches!(
            api.send(&session, &setup.video(), 10),
            Err(Google::Rejected)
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
        https_api.send(&format!("{}/session", server.address()), &setup.video(), 10),
        Err(Google::Rejected)
    ));
    assert_eq!(server.requests().len(), 2);
    assert!(other.requests().is_empty());
    server.finish();
    other.finish();
}

#[test]
fn an_uncertain_media_send_does_not_repeat_the_request_or_report_the_body() {
    for status in [308, 401, 503] {
        let server = Standin::start();
        let setup = Setup::new(&server);
        let mut api = setup.renewed(&server);
        let session = format!("{}/session?upload_id=MADE-UP-SESSION", server.address());
        server.answer(
            "PUT",
            "/session?upload_id=MADE-UP-SESSION",
            error(status, "GOCSPX-MADE-UP-SECRET"),
        );
        let answer = api.send(&session, &setup.video(), 10);
        let error = answer
            .err()
            .expect("the response must not settle the upload");
        assert!(!format!("{error} {error:?}").contains("MADE-UP"));
        assert_eq!(server.requests().len(), 2);
        server.finish();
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
            api.send(&format!("{}/session", server.address()), &setup.video(), 10),
            Err(Google::Unanswered)
        ));
        server.finish();
    }
}

#[test]
fn a_grant_is_replaced_whole_at_mode_0600_and_a_failed_write_leaves_the_previous_one() {
    let home = tempfile::tempdir().unwrap();
    let places = Places::read(home.path()).unwrap();
    write_grant(&places);
    let path = places.grant_file();
    let grant = Grant::read(&path).unwrap_or_else(|_| panic!("read grant"));
    assert!(grant.write(&path).is_ok());
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let before = fs::read(&path).unwrap();
    let blocked = places.config.join("blocked");
    fs::create_dir(&blocked).unwrap();
    assert!(grant.write(&blocked).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(&places.config).unwrap().count(), 2);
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
    assert!(matches!(api.uploads(), Err(Google::Refused)));
    assert_eq!(server.requests().len(), 5);
}

#[test]
fn opening_distinguishes_channel_wide_refusals_from_a_package_rejection() {
    let server = Standin::start();
    let setup = Setup::new(&server);
    let mut api = setup.renewed(&server);
    for (status, reason, expected) in [
        (403, "accessNotConfigured", Google::Forbidden),
        (403, "insufficientPermissions", Google::Refused),
        (403, "quotaExceeded", Google::Quota),
        (403, "uploadLimitExceeded", Google::UploadLimit),
        (400, "invalidTitle", Google::Rejected),
    ] {
        server.answer(
            "POST",
            "/upload?uploadType=resumable&part=snippet%2Cstatus",
            error(status, reason),
        );
        assert_eq!(api.open("{}", 10), Err(expected));
    }
    server.finish();
}
