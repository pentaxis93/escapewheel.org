mod common;

use common::standin::{Answer, Standin};
use serde_json::json;
use song_release::{
    authorize::{Terminal, authorize},
    google::Grant,
    settings::Places,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs,
    io::{BufRead, Read, Write},
    net::{TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    sync::mpsc,
    thread,
    time::Duration,
};

fn fixture(text: &str) -> &str {
    text.split_once('\n').unwrap().1
}

struct Setup {
    _home: tempfile::TempDir,
    places: Places,
    server: Standin,
}

impl Setup {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let server = Standin::start();
        let mut places = Places::read(home.path()).unwrap();
        places.auth = format!("{}/auth", server.address());
        places.token = format!("{}/token", server.address());
        places.api = format!("{}/api", server.address());
        fs::create_dir_all(&places.config).unwrap();
        fs::write(
            places.config.join("client_secret_made-up.json"),
            fixture(include_str!("fixtures/google/client_secret_made-up.json")),
        )
        .unwrap();
        Self {
            _home: home,
            places,
            server,
        }
    }

    fn token(&self, scopes: Option<&str>) {
        let mut value = json!({
            "access_token": "ya29.MADE-UP-ACCESS", "token_type": "Bearer",
            "refresh_token": "1//MADE-UP-REFRESH",
        });
        if let Some(scopes) = scopes {
            value["scope"] = json!(scopes);
        }
        self.server
            .answer("POST", "/token", Answer::json(200, &value.to_string()));
    }

    fn channel(&self, empty: bool) {
        self.server.answer(
            "GET",
            "/api/channels?part=snippet%2CcontentDetails&mine=true",
            Answer::json(
                200,
                if empty {
                    "{\"items\":[]}"
                } else {
                    fixture(include_str!("fixtures/google/channels.json"))
                },
            ),
        );
    }
}

const SCOPES: &str = "https://www.googleapis.com/auth/youtube.upload https://www.googleapis.com/auth/youtube.readonly";

struct Printed {
    bytes: Vec<u8>,
    address: Option<mpsc::Sender<String>>,
}

impl Write for Printed {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        if self.bytes.ends_with(b"\n")
            && let Some(address) = String::from_utf8_lossy(&self.bytes)
                .split_whitespace()
                .find(|word| word.starts_with("http://") && word.contains("/auth?"))
            && let Some(send) = self.address.take()
        {
            let _ = send.send(address.into());
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn callback(redirect: &str, path: &str) -> String {
    let uri: ureq::http::Uri = redirect.parse().unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", uri.port_u16().unwrap())).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

enum Redirect {
    Code,
    WrongState,
    Error,
    ConflictingResults,
}

struct Flow {
    result: Result<(), String>,
    printed: String,
    echo: Vec<bool>,
    url: BTreeMap<String, String>,
    browser: String,
}

fn flow(places: &Places, input: &str, redirect: Redirect) -> Flow {
    let (send, receive) = mpsc::channel::<String>();
    let browser = thread::spawn(move || {
        let address = receive.recv_timeout(Duration::from_secs(5)).unwrap();
        let address = url::Url::parse(&address).unwrap();
        let url: BTreeMap<String, String> = address.query_pairs().into_owned().collect();
        let state = &url["state"];
        if matches!(redirect, Redirect::Code) {
            for other in ["/favicon.ico", "/other?code=made-up"] {
                assert!(callback(&url["redirect_uri"], other).starts_with("HTTP/1.1 404"));
            }
        }
        let path = match redirect {
            Redirect::ConflictingResults => {
                format!("/?code=MADEUPPRIVATECODE&error=MADEUPPRIVATECODE&state={state}")
            }
            Redirect::WrongState => "/?code=4%2FMADE-UP-CODE&state=made-up-wrong-state".into(),
            Redirect::Error => format!("/?error=access_denied&state={state}"),
            Redirect::Code => {
                format!("/?code=4%2FMADE-UP-CODE&state={state}")
            }
        };
        let response = callback(&url["redirect_uri"], &path);
        (url, response)
    });
    let mut output = Printed {
        bytes: Vec::new(),
        address: Some(send),
    };
    let mut input = std::io::Cursor::new(input.as_bytes());
    let echo = RefCell::new(Vec::new());
    let result = authorize(
        places,
        0,
        &mut Terminal {
            input: &mut input,
            output: &mut output,
            echo: &|on| echo.borrow_mut().push(on),
        },
    );
    drop(output.address.take());
    let (url, response) = browser.join().unwrap();
    Flow {
        result,
        printed: String::from_utf8(output.bytes).unwrap(),
        echo: echo.into_inner(),
        url,
        browser: response,
    }
}

#[test]
fn the_loopback_grant_keeps_both_scopes_and_the_confirmed_channel() {
    let setup = Setup::new();
    setup.token(Some(SCOPES));
    setup.channel(false);
    let done = flow(&setup.places, "yes\n", Redirect::Code);
    done.result.as_ref().unwrap();
    assert!(done.echo.is_empty());
    assert!(done.browser.starts_with("HTTP/1.1 200"));
    assert!(!setup.places.config.join("config.toml").exists());
    for (name, value) in [
        ("access_type", "offline"),
        ("prompt", "consent"),
        ("response_type", "code"),
        ("code_challenge_method", "S256"),
        ("scope", SCOPES),
    ] {
        assert_eq!(done.url[name], value);
    }
    assert!(!done.url["code_challenge"].is_empty());

    let requests = setup.server.requests();
    let form: BTreeMap<_, _> = url::form_urlencoded::parse(&requests[0].body)
        .into_owned()
        .collect();
    for (name, value) in [
        ("code", "4/MADE-UP-CODE"),
        ("redirect_uri", &done.url["redirect_uri"]),
        ("grant_type", "authorization_code"),
        ("client_id", "made-up.apps.googleusercontent.com"),
        ("client_secret", "GOCSPX-MADE-UP-SECRET"),
    ] {
        assert_eq!(form[name], value);
    }
    assert!(!form["code_verifier"].is_empty());
    assert_eq!(
        requests[1].headers["authorization"],
        "Bearer ya29.MADE-UP-ACCESS"
    );
    let file = setup.places.grant_file();
    let grant = Grant::read(&file).unwrap();
    assert_eq!(grant.scopes, SCOPES.split_whitespace().collect::<Vec<_>>());
    assert_eq!(grant.channel.id, "UCmadeup");
    assert_eq!(grant.channel.uploads, "UUmadeup");
    assert_eq!(grant.refresh_token, "1//MADE-UP-REFRESH");
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(&setup.places.config)
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert!(
        !fs::read_to_string(file)
            .unwrap()
            .contains("ya29.MADE-UP-ACCESS")
    );
    assert_clean(&done, &[&form["code_verifier"]]);
    setup.server.finish();
}

fn assert_clean(flow: &Flow, extra: &[&str]) {
    let error = flow.result.as_ref().err().map_or("", String::as_str);
    let text = format!("{} {} {error}", flow.printed, flow.browser);
    for secret in [
        "GOCSPX-MADE-UP-SECRET",
        "4/MADE-UP-CODE",
        "ya29.MADE-UP-ACCESS",
        "1//MADE-UP-REFRESH",
        "MADEUPPRIVATECODE",
    ]
    .into_iter()
    .chain(extra.iter().copied())
    {
        assert!(
            !text.contains(secret),
            "authorization output disclosed a credential"
        );
    }
}

#[test]
fn a_refused_redirect_never_exchanges_a_code_or_replaces_the_grant() {
    for (redirect, reason) in [
        (Redirect::WrongState, "state"),
        (Redirect::Error, "Authorization was denied"),
        (Redirect::ConflictingResults, "code and an error"),
    ] {
        let setup = Setup::new();
        let grant = setup.places.grant_file();
        fs::write(&grant, "made-up-existing-grant").unwrap();
        let done = flow(&setup.places, "yes\n", redirect);
        assert!(done.result.as_ref().unwrap_err().contains(reason));
        assert!(done.browser.starts_with("HTTP/1.1 400"));
        assert_clean(&done, &[]);
        assert_eq!(fs::read_to_string(grant).unwrap(), "made-up-existing-grant");
        assert!(setup.server.requests().is_empty());
        setup.server.finish();
    }
}

#[test]
fn an_incomplete_scope_grant_is_refused() {
    let scopes: Vec<_> = SCOPES.split_whitespace().collect();
    for supplied in [None, Some(""), Some(scopes[0]), Some(scopes[1])] {
        let setup = Setup::new();
        setup.token(supplied);
        let done = flow(&setup.places, "yes\n", Redirect::Code);
        let reason = done.result.unwrap_err();
        for &omitted in scopes.iter().filter(|&&scope| Some(scope) != supplied) {
            assert!(reason.contains(omitted));
        }
        assert!(!setup.places.grant_file().exists());
        setup.server.finish();
    }
}

#[test]
fn a_channel_needs_explicit_confirmation_before_replacing_a_grant() {
    for (available, confirmation) in [(true, "no\n"), (true, "YES\n"), (false, "yes\n")] {
        let setup = Setup::new();
        setup.token(Some(SCOPES));
        setup.channel(!available);
        let grant = setup.places.grant_file();
        fs::write(&grant, "made-up-existing-grant").unwrap();
        let done = flow(&setup.places, confirmation, Redirect::Code);
        assert!(done.result.is_err());
        if available {
            assert!(done.printed.contains("Made-up channel (@made-up)"));
        }
        assert_eq!(fs::read_to_string(grant).unwrap(), "made-up-existing-grant");
        setup.server.finish();
    }
}

fn before_listener(
    places: &Places,
    port: u16,
    input: &mut dyn BufRead,
) -> (Result<(), String>, Vec<bool>, String) {
    let echo = RefCell::new(Vec::new());
    let mut output = Vec::new();
    let result = authorize(
        places,
        port,
        &mut Terminal {
            input,
            output: &mut output,
            echo: &|on| echo.borrow_mut().push(on),
        },
    );
    (
        result,
        echo.into_inner(),
        String::from_utf8(output).unwrap(),
    )
}

#[test]
fn two_client_files_are_refused() {
    let setup = Setup::new();
    let original = fs::read(setup.places.config.join("client_secret_made-up.json")).unwrap();
    fs::write(
        setup.places.config.join("client_secret_other.json"),
        &original,
    )
    .unwrap();
    let (result, echo, _) = before_listener(&setup.places, 0, &mut std::io::Cursor::new(b""));
    let error = result.unwrap_err();
    assert!(error.contains("More than one client file"));
    assert!(echo.is_empty());
    assert_eq!(
        fs::read(setup.places.config.join("client_secret_made-up.json")).unwrap(),
        original
    );
    setup.server.finish();
}

#[test]
fn without_googles_file_the_client_is_asked_for_with_the_echo_off() {
    let setup = Setup::new();
    fs::remove_dir_all(&setup.places.config).unwrap();
    setup.token(Some(SCOPES));
    setup.channel(false);
    let done = flow(
        &setup.places,
        "made-up.apps.googleusercontent.com\nGOCSPX-MADE-UP-SECRET\nyes\n",
        Redirect::Code,
    );
    assert!(done.result.is_ok());
    assert_eq!(done.echo, [false, true, false, true]);
    assert!(done.printed.contains("id"));
    assert!(done.printed.contains("secret"));
    for input in ["", "made-up.apps.googleusercontent.com\n"] {
        let (result, echo, _) = before_listener(&setup.places, 0, &mut std::io::Cursor::new(input));
        assert!(result.is_err());
        assert_eq!(echo.last(), Some(&true));
    }
    setup.server.finish();
}

#[test]
fn a_port_that_is_taken_is_said() {
    let setup = Setup::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (result, _, printed) = before_listener(&setup.places, port, &mut std::io::Cursor::new(b""));
    let error = result.unwrap_err();
    assert!(error.contains(&port.to_string()));
    assert!(error.contains("port") || error.contains("listen"));
    assert!(!printed.contains("/auth?"));
    assert!(!setup.places.grant_file().exists());
    setup.server.finish();
}

#[test]
fn a_client_read_error_restores_echo_and_does_not_repeat_the_error_text() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("MADE-UP-PRIVATE-ERROR"))
        }
    }
    impl BufRead for Broken {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            Err(std::io::Error::other("MADE-UP-PRIVATE-ERROR"))
        }
        fn consume(&mut self, _: usize) {}
    }
    let setup = Setup::new();
    fs::remove_dir_all(&setup.places.config).unwrap();
    let (result, echo, output) = before_listener(&setup.places, 0, &mut Broken);
    let error = result.unwrap_err();
    assert_eq!(echo, [false, true]);
    assert!(!error.contains("MADE-UP-PRIVATE-ERROR"));
    assert!(!output.contains("MADE-UP-PRIVATE-ERROR"));
    assert!(!setup.places.config.exists());
    setup.server.finish();
}

#[test]
fn invalid_client_files_are_refused_without_copying_their_values() {
    for bytes in [
        r#"{"installed":{"client_id":"MADE-UP-PRIVATE","client_secret":""}}"#,
        r#"{"web":{"client_id":"MADE-UP-PRIVATE","client_secret":"MADE-UP-PRIVATE"}}"#,
        r#"{"installed":{"client_id":"MADE-UP-PRIVATE""#,
    ] {
        let setup = Setup::new();
        fs::write(
            setup.places.config.join("client_secret_made-up.json"),
            bytes,
        )
        .unwrap();
        let (result, echo, output) =
            before_listener(&setup.places, 0, &mut std::io::Cursor::new(b""));
        assert!(!result.unwrap_err().contains("MADE-UP-PRIVATE"));
        assert!(!output.contains("MADE-UP-PRIVATE"));
        assert!(echo.is_empty());
        assert!(!setup.places.grant_file().exists());
        setup.server.finish();
    }
}

#[test]
fn an_unanswered_or_invalid_token_answer_preserves_the_old_grant() {
    for answer in [
        Answer::Close,
        Answer::json(200, "MADE-UP-PRIVATE-ANSWER"),
        Answer::json(200, r#"{"access_token":"made-up","token_type":"Bearer"}"#),
        Answer::json(400, "{\"error\":\"invalid_grant\"}"),
    ] {
        let setup = Setup::new();
        setup.server.answer("POST", "/token", answer);
        fs::write(setup.places.grant_file(), "made-up-existing-grant").unwrap();
        let done = flow(&setup.places, "yes\n", Redirect::Code);
        assert!(!done.result.unwrap_err().contains("MADE-UP-PRIVATE-ANSWER"));
        assert_eq!(
            fs::read_to_string(setup.places.grant_file()).unwrap(),
            "made-up-existing-grant"
        );
        setup.server.finish();
    }
}

#[test]
fn remote_channel_text_cannot_echo_credentials_to_the_terminal() {
    let setup = Setup::new();
    setup.token(Some(SCOPES));
    let value = json!({"items":[{"id":"UCmadeup", "snippet":{"title":"GOCSPX-MADE-UP-SECRET 4/MADE-UP-CODE", "customUrl":"ya29.MADE-UP-ACCESS 1//MADE-UP-REFRESH"}, "contentDetails":{"relatedPlaylists":{"uploads":"UUmadeup"}}}]});
    setup.server.answer(
        "GET",
        "/api/channels?part=snippet%2CcontentDetails&mine=true",
        Answer::json(200, &value.to_string()),
    );
    let done = flow(&setup.places, "no\n", Redirect::Code);
    assert!(done.result.is_err());
    for secret in [
        "GOCSPX-MADE-UP-SECRET",
        "4/MADE-UP-CODE",
        "ya29.MADE-UP-ACCESS",
        "1//MADE-UP-REFRESH",
    ] {
        assert!(
            !done.printed.contains(secret),
            "remote channel text disclosed a credential"
        );
    }
    assert!(!setup.places.grant_file().exists());
    setup.server.finish();
}
