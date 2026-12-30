use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

struct Authorizing(Child);

impl Drop for Authorizing {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn parameters(query: &str) -> BTreeMap<String, String> {
    query
        .split('&')
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap();
            (decode(key), decode(value))
        })
        .collect()
}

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

    fn token(&self, refresh: bool, scopes: &str) {
        let mut value =
            json!({"access_token":"ya29.MADE-UP-ACCESS", "token_type":"Bearer", "scope":scopes});
        if refresh {
            value["refresh_token"] = json!("1//MADE-UP-REFRESH");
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
    SilentAndFavicon,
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
        let uri: ureq::http::Uri = address.parse().unwrap();
        let url = parameters(uri.query().unwrap());
        let state = &url["state"];
        let mut silent = None;
        if matches!(redirect, Redirect::SilentAndFavicon) {
            let uri: ureq::http::Uri = url["redirect_uri"].parse().unwrap();
            silent = Some(TcpStream::connect(("127.0.0.1", uri.port_u16().unwrap())).unwrap());
            assert!(callback(&url["redirect_uri"], "/favicon.ico").starts_with("HTTP/1.1 404"));
            assert!(
                callback(&url["redirect_uri"], "/other?code=made-up").starts_with("HTTP/1.1 404")
            );
        }
        let path = match redirect {
            Redirect::ConflictingResults => {
                format!("/?code=MADEUPPRIVATECODE&error=MADEUPPRIVATECODE&state={state}")
            }
            Redirect::WrongState => "/?code=4%2FMADE-UP-CODE&state=made-up-wrong-state".into(),
            Redirect::Error => format!("/?error=access_denied&state={state}"),
            Redirect::Code | Redirect::SilentAndFavicon => {
                format!("/?code=4%2FMADE-UP-CODE&state={state}")
            }
        };
        let response = callback(&url["redirect_uri"], &path);
        drop(silent);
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

fn base64url_bytes(text: &str) -> Vec<u8> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut buffer = 0u32;
    let mut bits = 0;
    let mut bytes = Vec::new();
    for symbol in text.bytes() {
        let value = alphabet.iter().position(|byte| *byte == symbol).unwrap();
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
        }
    }
    bytes
}

#[test]
fn the_verifier_sent_is_43_characters_and_its_sha_256_is_the_challenge() {
    let setup = Setup::new();
    setup.token(true, SCOPES);
    setup.channel(false);
    let done = flow(&setup.places, "yes\n", Redirect::Code);
    assert!(done.result.is_ok());
    let requests = setup.server.requests();
    let request = &requests[0];
    let form = parameters(std::str::from_utf8(&request.body).unwrap());
    let verifier = &form["code_verifier"];
    assert_eq!(verifier.len(), 43);
    assert_eq!(base64url_bytes(verifier).len(), 32);
    assert_eq!(base64url_bytes(&done.url["state"]).len(), 32);
    assert_ne!(*verifier, done.url["state"]);
    assert_eq!(
        base64url_bytes(&done.url["code_challenge"]),
        Sha256::digest(verifier.as_bytes()).to_vec()
    );
    assert_eq!(form["code"], "4/MADE-UP-CODE");
    assert_eq!(form["redirect_uri"], done.url["redirect_uri"]);
    assert_eq!(form["grant_type"], "authorization_code");
    assert_eq!(form["client_id"], "made-up.apps.googleusercontent.com");
    assert!(form["client_secret"] == "GOCSPX-MADE-UP-SECRET");
    assert!(requests[1].headers["authorization"] == "Bearer ya29.MADE-UP-ACCESS");
    setup.server.finish();
}

#[test]
fn a_state_that_is_not_ours_is_refused_and_nothing_is_written() {
    let setup = Setup::new();
    fs::write(setup.places.grant_file(), "made-up-existing-grant").unwrap();
    let done = flow(&setup.places, "yes\n", Redirect::WrongState);
    assert!(done.result.unwrap_err().contains("state"));
    assert!(done.browser.starts_with("HTTP/1.1 400"));
    assert_eq!(
        fs::read_to_string(setup.places.grant_file()).unwrap(),
        "made-up-existing-grant"
    );
    assert!(setup.server.requests().is_empty());
    setup.server.finish();
}

#[test]
fn an_error_at_the_redirect_is_shown_and_nothing_is_written() {
    let setup = Setup::new();
    let done = flow(&setup.places, "yes\n", Redirect::Error);
    assert!(
        done.result
            .unwrap_err()
            .contains("Authorization was denied")
    );
    assert!(!setup.places.grant_file().exists());
    assert!(setup.server.requests().is_empty());
    setup.server.finish();
}

#[test]
fn a_silent_connection_and_a_favicon_do_not_end_the_wait() {
    let setup = Setup::new();
    setup.token(true, SCOPES);
    setup.channel(false);
    let done = flow(&setup.places, "yes\n", Redirect::SilentAndFavicon);
    assert!(done.result.is_ok());
    assert!(done.browser.starts_with("HTTP/1.1 200"));
    assert!(done.browser.contains("terminal"));
    assert!(setup.places.grant_file().exists());
    setup.server.finish();
}

#[test]
fn a_scope_left_unticked_is_refused_and_named() {
    for scope in SCOPES.split_whitespace() {
        let setup = Setup::new();
        let other = SCOPES
            .split_whitespace()
            .find(|candidate| *candidate != scope)
            .unwrap();
        setup.token(true, other);
        let done = flow(&setup.places, "yes\n", Redirect::Code);
        assert!(done.result.unwrap_err().contains(scope));
        assert!(!setup.places.grant_file().exists());
        setup.server.finish();
    }
}

#[test]
fn an_answer_without_a_refresh_token_is_refused() {
    let setup = Setup::new();
    setup.token(false, SCOPES);
    let done = flow(&setup.places, "yes\n", Redirect::Code);
    assert!(done.result.unwrap_err().contains("refresh"));
    assert!(!setup.places.grant_file().exists());
    setup.server.finish();
}

#[test]
fn the_channel_is_shown_and_anything_but_yes_writes_nothing() {
    for answer in ["no\n", "YES\n", "y\n", "\n", ""] {
        let setup = Setup::new();
        setup.token(true, SCOPES);
        setup.channel(false);
        fs::write(setup.places.grant_file(), "made-up-existing-grant").unwrap();
        let done = flow(&setup.places, answer, Redirect::Code);
        assert!(done.printed.contains("Made-up channel"));
        assert!(done.printed.contains("@made-up"));
        assert_eq!(
            fs::read_to_string(setup.places.grant_file()).unwrap(),
            "made-up-existing-grant"
        );
        setup.server.finish();
    }
}

#[test]
fn an_account_with_no_channel_is_refused() {
    let setup = Setup::new();
    setup.token(true, SCOPES);
    setup.channel(true);
    let done = flow(&setup.places, "yes\n", Redirect::Code);
    assert!(done.result.unwrap_err().contains("channel"));
    assert!(!setup.places.grant_file().exists());
    setup.server.finish();
}

#[test]
fn the_grant_is_written_whole_at_mode_0600_in_a_folder_of_0700() {
    let setup = Setup::new();
    setup.token(true, SCOPES);
    setup.channel(false);
    let done = flow(&setup.places, "yes\n", Redirect::Code);
    assert!(done.result.is_ok());
    let grant = Grant::read(&setup.places.grant_file()).unwrap();
    assert!(grant.client_id == "made-up.apps.googleusercontent.com");
    assert!(grant.client_secret == "GOCSPX-MADE-UP-SECRET");
    assert!(grant.refresh_token == "1//MADE-UP-REFRESH");
    assert_eq!(grant.scopes, SCOPES.split_whitespace().collect::<Vec<_>>());
    assert_eq!(grant.channel.id, "UCmadeup");
    assert_eq!(grant.channel.title, "Made-up channel");
    assert_eq!(grant.channel.handle, "@made-up");
    assert_eq!(grant.channel.uploads, "UUmadeup");
    assert!(grant.granted.0 > 0);
    for (path, mode) in [
        (setup.places.grant_file(), 0o600),
        (setup.places.config.clone(), 0o700),
    ] {
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            mode
        );
    }
    assert!(
        done.printed
            .contains(setup.places.grant_file().to_str().unwrap())
    );
    let bytes = fs::read(setup.places.grant_file()).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("ya29.MADE-UP-ACCESS"));
    assert_eq!(fs::read_dir(&setup.places.config).unwrap().count(), 2);
    setup.server.finish();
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
fn the_client_is_read_from_googles_file_and_two_files_are_refused() {
    let setup = Setup::new();
    setup.token(true, SCOPES);
    setup.channel(false);
    let done = flow(&setup.places, "yes\n", Redirect::Code);
    assert!(done.result.is_ok());
    assert!(done.echo.is_empty());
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
    setup.token(true, SCOPES);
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
fn authorize_runs_with_no_settings_file() {
    let setup = Setup::new();
    assert!(!setup.places.config.join("config.toml").exists());
    setup.token(true, SCOPES);
    setup.channel(false);
    assert!(flow(&setup.places, "yes\n", Redirect::Code).result.is_ok());
    assert!(!setup.places.config.join("config.toml").exists());
    setup.server.finish();
}

#[test]
fn nothing_printed_holds_the_secret_the_code_the_verifier_or_a_token() {
    for redirect in [Redirect::Code, Redirect::WrongState, Redirect::Error] {
        let setup = Setup::new();
        if matches!(redirect, Redirect::Code) {
            setup.token(true, SCOPES);
            setup.channel(false);
        }
        let done = flow(&setup.places, "yes\n", redirect);
        let text = format!(
            "{} {} {}",
            done.printed,
            done.result.err().unwrap_or_default(),
            done.browser
        );
        let requests: Vec<Request> = setup.server.requests();
        let verifier = requests.first().map(|request| {
            parameters(std::str::from_utf8(&request.body).unwrap())["code_verifier"].clone()
        });
        for secret in [
            Some("GOCSPX-MADE-UP-SECRET"),
            Some("4/MADE-UP-CODE"),
            Some("ya29.MADE-UP-ACCESS"),
            Some("1//MADE-UP-REFRESH"),
            verifier.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                !text.contains(secret),
                "authorization output disclosed a credential"
            );
        }
        setup.server.finish();
    }
}

#[test]
fn a_conflicting_callback_does_not_print_the_code_as_an_error() {
    let setup = Setup::new();
    let done = flow(&setup.places, "yes\n", Redirect::ConflictingResults);
    let error = done.result.unwrap_err();
    assert!(
        !error.contains("MADEUPPRIVATECODE"),
        "callback code disclosed as an error"
    );
    assert!(!done.printed.contains("MADEUPPRIVATECODE"));
    assert!(!done.browser.contains("MADEUPPRIVATECODE"));
    assert!(!setup.places.grant_file().exists());
    assert!(setup.server.requests().is_empty());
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
        Answer::json(200, "{}"),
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
    setup.token(true, SCOPES);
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

#[test]
fn a_missing_or_empty_scope_names_both_permissions_left_unticked() {
    for scope in [None, Some("")] {
        let setup = Setup::new();
        let mut token = json!({"access_token":"ya29.MADE-UP-ACCESS", "token_type":"Bearer", "refresh_token":"1//MADE-UP-REFRESH"});
        if let Some(scope) = scope {
            token["scope"] = json!(scope);
        }
        setup
            .server
            .answer("POST", "/token", Answer::json(200, &token.to_string()));
        let done = flow(&setup.places, "yes\n", Redirect::Code);
        let error = done.result.unwrap_err();
        for needed in SCOPES.split_whitespace() {
            assert!(
                error.contains(needed),
                "the missing permission was not named"
            );
        }
        assert!(!setup.places.grant_file().exists());
        setup.server.finish();
    }
}

fn decode(value: &str) -> String {
    let mut bytes = value.bytes();
    let mut decoded = Vec::new();
    while let Some(byte) = bytes.next() {
        decoded.push(match byte {
            b'+' => b' ',
            b'%' => {
                let hex = [bytes.next().unwrap(), bytes.next().unwrap()];
                u8::from_str_radix(std::str::from_utf8(&hex).unwrap(), 16).unwrap()
            }
            byte => byte,
        });
    }
    String::from_utf8(decoded).unwrap()
}

#[test]
fn the_address_asks_for_both_scopes_offline_with_consent_and_pkce() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".config/song-release");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("client_secret_made-up.json"),
        r#"{"installed":{"client_id":"made-up.apps.googleusercontent.com","client_secret":"GOCSPX-MADE-UP-SECRET"}}"#,
    )
    .unwrap();
    fs::write(
        config.join("config.toml"),
        "[endpoints]\nauth = 'http://127.0.0.1:9/auth'\ntoken = 'http://127.0.0.1:9/token'\napi = 'http://127.0.0.1:9/api'\n",
    )
    .unwrap();

    let mut child = Authorizing(
        Command::new(env!("CARGO_BIN_EXE_song-release"))
            .arg("authorize")
            .env("HOME", home.path())
            .current_dir(home.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let stdout = child.0.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if let Some(address) = line
                .split_whitespace()
                .find(|word| word.starts_with("http://127.0.0.1:9/auth?"))
            {
                let _ = send.send(address.to_string());
                break;
            }
        }
    });
    let address = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("authorize must print the address to open before waiting for its redirect");
    let uri: ureq::http::Uri = address.parse().unwrap();
    let mut parameters = BTreeMap::new();
    for pair in uri.query().unwrap().split('&') {
        let (key, value) = pair.split_once('=').unwrap();
        assert!(
            parameters.insert(decode(key), decode(value)).is_none(),
            "authorization parameters must occur once"
        );
    }
    assert_eq!(
        parameters["client_id"],
        "made-up.apps.googleusercontent.com"
    );
    assert_eq!(parameters["redirect_uri"], "http://127.0.0.1:8765/");
    assert_eq!(parameters["response_type"], "code");
    assert_eq!(parameters["access_type"], "offline");
    assert_eq!(parameters["prompt"], "consent");
    assert_eq!(parameters["code_challenge_method"], "S256");
    assert_eq!(
        parameters["scope"]
            .split_whitespace()
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "https://www.googleapis.com/auth/youtube.upload",
            "https://www.googleapis.com/auth/youtube.readonly",
        ])
    );
    for key in ["code_challenge", "state"] {
        let value = &parameters[key];
        assert_eq!(value.len(), 43, "{key} must have 43 characters");
        assert!(
            value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')),
            "{key} must be base64url without padding"
        );
    }
    assert!(
        !config.join("grant.json").exists(),
        "printing the address must not write a grant"
    );
}
mod common;

use common::standin::{Answer, Request, Standin};
use serde_json::json;
use sha2::{Digest, Sha256};
use song_release::authorize::{Terminal, authorize};
use song_release::google::Grant;
use song_release::settings::Places;
use std::cell::RefCell;
