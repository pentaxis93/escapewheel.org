use crate::google::{Grant, GrantChannel, agent, endpoint, reason};
use crate::settings::Places;
use crate::time::Moment;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

const SCOPES: [&str; 2] = [
    "https://www.googleapis.com/auth/youtube.upload",
    "https://www.googleapis.com/auth/youtube.readonly",
];

pub struct Terminal<'a> {
    pub input: &'a mut dyn BufRead,
    pub output: &'a mut dyn Write,
    pub echo: &'a dyn Fn(bool),
}

/// Give a grant using the installed-app flow, keeping it only after the
/// operator confirms the channel. The port may be zero to use an available port.
pub fn authorize(places: &Places, port: u16, terminal: &mut Terminal<'_>) -> Result<(), String> {
    let (client_id, client_secret) = client(places, terminal)?;
    for address in [&places.auth, &places.token, &places.api] {
        endpoint(address).map_err(|_| "Invalid authorization endpoint.".to_string())?;
    }
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|_| {
        format!("Cannot listen on port {port} at 127.0.0.1; the port may be taken.")
    })?;
    let port = listener
        .local_addr()
        .map_err(|_| "Cannot read the listener's port.".to_string())?
        .port();
    let redirect = format!("http://127.0.0.1:{port}/");
    let verifier = random()?;
    let challenge = base64url(&Sha256::digest(verifier.as_bytes()));
    let state = random()?;
    let mut address = places.auth.clone();
    address.push(if address.contains('?') { '&' } else { '?' });
    address.push_str(&form(&[
        ("client_id", &client_id),
        ("redirect_uri", &redirect),
        ("response_type", "code"),
        ("scope", &SCOPES.join(" ")),
        ("access_type", "offline"),
        ("prompt", "consent"),
        ("code_challenge_method", "S256"),
        ("code_challenge", &challenge),
        ("state", &state),
    ]));
    writeln!(
        terminal.output,
        "Open this address in your browser:\n{address}"
    )
    .and_then(|_| terminal.output.flush())
    .map_err(|_| "Cannot print the address to open.".to_string())?;
    let code = wait_code(listener, &state, &[&client_secret, &verifier])?;
    let mut secrets = vec![client_secret.as_str(), verifier.as_str(), code.as_str()];
    let agent = agent();
    let mut answer = agent
        .post(&places.token)
        .send_form([
            ("code", code.as_str()),
            ("code_verifier", verifier.as_str()),
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("redirect_uri", redirect.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .map_err(|_| "The token endpoint did not answer.".to_string())?;
    let token = read_answer(&mut answer, "token endpoint", &secrets)?;
    let access = field(&token, "/access_token", "access token")?;
    let refresh = field(&token, "/refresh_token", "refresh token")?;
    secrets.extend([access.as_str(), refresh.as_str()]);
    let scopes = token.get("scope").and_then(Value::as_str).unwrap_or("");
    let scopes: Vec<String> = scopes.split_whitespace().map(str::to_string).collect();
    let missing: Vec<_> = SCOPES
        .into_iter()
        .filter(|needed| !scopes.iter().any(|scope| scope.as_str() == *needed))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "The permissions {} were left unticked. Grant both permissions.",
            missing.join(", ")
        ));
    }
    let mut answer = agent
        .get(format!("{}/channels", places.api.trim_end_matches('/')))
        .query("part", "snippet,contentDetails")
        .query("mine", "true")
        .header("Authorization", format!("Bearer {access}"))
        .call()
        .map_err(|_| "The channel endpoint did not answer.".to_string())?;
    let channels = read_answer(&mut answer, "channel endpoint", &secrets)?;
    let items = channels
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| "The channel answer is incomplete.".to_string())?;
    let item = items
        .first()
        .ok_or_else(|| "This account has no YouTube channel.".to_string())?;
    let channel = GrantChannel {
        id: field(item, "/id", "channel id")?,
        title: field(item, "/snippet/title", "channel title")?,
        handle: field(item, "/snippet/customUrl", "channel handle")?,
        uploads: field(
            item,
            "/contentDetails/relatedPlaylists/uploads",
            "uploads playlist",
        )?,
    };
    writeln!(
        terminal.output,
        "Channel: {} ({})\nIs this the channel? Type yes to keep the grant.",
        clean(&channel.title, &secrets),
        clean(&channel.handle, &secrets)
    )
    .and_then(|_| terminal.output.flush())
    .map_err(|_| "Cannot show the channel.".to_string())?;
    let mut confirmation = String::new();
    terminal
        .input
        .read_line(&mut confirmation)
        .map_err(|_| "Cannot read the channel confirmation.".to_string())?;
    if confirmation.trim_end_matches(['\r', '\n']) != "yes" {
        return Err("The channel was not confirmed; the grant was not written.".into());
    }
    let grant = Grant {
        client_id,
        client_secret,
        refresh_token: refresh,
        scopes,
        channel,
        granted: Moment::now(),
    };
    grant
        .write(&places.grant_file())
        .map_err(|_| "Cannot keep the grant.".to_string())?;
    writeln!(
        terminal.output,
        "The grant is kept at {}.",
        places.grant_file().display()
    )
    .and_then(|_| terminal.output.flush())
    .map_err(|_| "The grant is kept, but its location could not be printed.".to_string())
}

fn client(places: &Places, terminal: &mut Terminal<'_>) -> Result<(String, String), String> {
    let entries = match fs::read_dir(&places.config) {
        Ok(entries) => Some(entries),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return Err("Cannot read the settings folder for the client file.".into()),
    };
    let mut files = Vec::new();
    if let Some(entries) = entries {
        for entry in entries {
            let entry = entry.map_err(|_| "Cannot read the settings folder.".to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("client_secret_") && name.ends_with(".json") {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    match files.as_slice() {
        [] => Ok((
            hidden(terminal, "Client id")?,
            hidden(terminal, "Client secret")?,
        )),
        [path] => {
            let bytes =
                fs::read(path).map_err(|_| "Cannot read the installed client file.".to_string())?;
            let value: Value = serde_json::from_slice(&bytes)
                .map_err(|_| "The installed client file is not valid JSON.".to_string())?;
            Ok((
                field(&value, "/installed/client_id", "installed client id")?,
                field(
                    &value,
                    "/installed/client_secret",
                    "installed client secret",
                )?,
            ))
        }
        _ => Err(format!(
            "More than one client file: {}. Leave just one.",
            files
                .iter()
                .map(|path| path.file_name().unwrap().to_string_lossy())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn hidden(terminal: &mut Terminal<'_>, name: &str) -> Result<String, String> {
    struct Echo<'a>(&'a dyn Fn(bool));
    impl Drop for Echo<'_> {
        fn drop(&mut self) {
            (self.0)(true);
        }
    }
    write!(terminal.output, "{name}: ")
        .and_then(|_| terminal.output.flush())
        .map_err(|_| "Cannot print the client prompt.".to_string())?;
    let mut value = String::new();
    let count = {
        let restore = Echo(terminal.echo);
        (restore.0)(false);
        terminal.input.read_line(&mut value)
    }
    .map_err(|_| format!("Cannot read the {}.", name.to_lowercase()))?;
    writeln!(terminal.output).map_err(|_| "Cannot finish the client prompt.".to_string())?;
    if count == 0 || value.trim().is_empty() {
        return Err(format!("No {} was given.", name.to_lowercase()));
    }
    Ok(value.trim().into())
}

fn random() -> Result<String, String> {
    let mut bytes = [0; 32];
    File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|_| "Cannot read random bytes for authorization.".to_string())?;
    Ok(base64url(&bytes))
}

fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let word = ((chunk[0] as u32) << 16)
            | ((chunk.get(1).copied().unwrap_or(0) as u32) << 8)
            | chunk.get(2).copied().unwrap_or(0) as u32;
        for index in 0..chunk.len() + 1 {
            out.push(ALPHABET[((word >> (18 - index * 6)) & 63) as usize] as char);
        }
    }
    out
}

fn form(values: &[(&str, &str)]) -> String {
    fn encode(value: &str) -> String {
        let mut out = String::new();
        for byte in value.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                out.push(byte as char);
            } else {
                use std::fmt::Write;
                write!(out, "%{byte:02X}").unwrap();
            }
        }
        out
    }
    values
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn field(value: &Value, pointer: &str, name: &str) -> Result<String, String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("The answer has no {name}."))
}

fn clean(value: &str, secrets: &[&str]) -> String {
    let mut value = value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>();
    for secret in secrets.iter().filter(|secret| !secret.is_empty()) {
        value = value.replace(secret, "[redacted]");
    }
    value
}

fn read_answer(
    answer: &mut ureq::http::Response<ureq::Body>,
    name: &str,
    secrets: &[&str],
) -> Result<Value, String> {
    let status = answer.status().as_u16();
    let text = answer
        .body_mut()
        .read_to_string()
        .map_err(|_| format!("Cannot read the {name} answer."))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|_| format!("The {name} answer is invalid."))?;
    if status != 200 {
        let error = value
            .pointer("/error")
            .and_then(Value::as_str)
            .or_else(|| {
                value
                    .pointer("/error/errors/0/reason")
                    .and_then(Value::as_str)
            })
            .unwrap_or("unspecified");
        return Err(format!(
            "The {name} refused authorization: {} (HTTP {status}).",
            reason(error, secrets)
        ));
    }
    Ok(value)
}

struct Pending {
    stream: TcpStream,
    bytes: Vec<u8>,
    since: Instant,
}

fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn wait_code(listener: TcpListener, state: &str, secrets: &[&str]) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|_| "Cannot listen for the redirect.".to_string())?;
    let deadline = Instant::now() + Duration::from_secs(600);
    // Browsers may connect speculatively without sending headers. Poll each
    // connection separately so one cannot hold up the actual redirect.
    let mut pending = Vec::<Pending>::new();
    while Instant::now() < deadline {
        for _ in 0..32 {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    if pending.len() >= 64 {
                        respond(
                            &mut stream,
                            "503 Service Unavailable",
                            "Try the redirect again.\n",
                        );
                    } else if stream.set_nonblocking(true).is_ok() {
                        pending.push(Pending {
                            stream,
                            bytes: Vec::new(),
                            since: Instant::now(),
                        });
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => return Err("The redirect listener failed.".into()),
            }
        }
        let mut index = 0;
        while index < pending.len() && Instant::now() < deadline {
            let connection = &mut pending[index];
            let mut buffer = [0; 2048];
            let mut remove = false;
            match connection.stream.read(&mut buffer) {
                Ok(0) => remove = true,
                Ok(n) => connection.bytes.extend_from_slice(&buffer[..n]),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => remove = true,
            }
            if connection.bytes.len() > 8192 {
                respond(
                    &mut connection.stream,
                    "431 Request Header Fields Too Large",
                    "The request is too large.\n",
                );
                remove = true;
            } else if connection
                .bytes
                .windows(4)
                .any(|bytes| bytes == b"\r\n\r\n")
            {
                if let Some(result) = redirect_request(connection, state, secrets) {
                    return result;
                }
                remove = true;
            }
            if remove || connection.since.elapsed() >= Duration::from_secs(10) {
                pending.swap_remove(index);
            } else {
                index += 1;
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err("No authorization redirect arrived within ten minutes.".into())
}

fn redirect_request(
    connection: &mut Pending,
    state: &str,
    secrets: &[&str],
) -> Option<Result<String, String>> {
    let request = std::str::from_utf8(&connection.bytes)
        .ok()
        .and_then(|text| text.lines().next());
    let words: Vec<_> = request.unwrap_or("").split_whitespace().collect();
    if words.len() != 3 || words[0] != "GET" {
        respond(
            &mut connection.stream,
            "400 Bad Request",
            "Expected a browser GET.\n",
        );
        return None;
    }
    let (path, query) = words[1].split_once('?').unwrap_or((words[1], ""));
    if path != "/" {
        respond(&mut connection.stream, "404 Not Found", "Not found.\n");
        return None;
    }
    let Some(values) = parse_query(query) else {
        respond(
            &mut connection.stream,
            "400 Bad Request",
            "Invalid redirect.\n",
        );
        return None;
    };
    if !values.contains_key("code") && !values.contains_key("error") {
        respond(
            &mut connection.stream,
            "400 Bad Request",
            "No authorization result.\n",
        );
        return None;
    }
    if values.get("state").map(String::as_str) != Some(state) {
        respond(
            &mut connection.stream,
            "400 Bad Request",
            "The authorization state does not match.\n",
        );
        return Some(Err(
            "The authorization state does not match this run.".into()
        ));
    }
    if values.contains_key("code") && values.contains_key("error") {
        respond(
            &mut connection.stream,
            "400 Bad Request",
            "The authorization result is ambiguous.\n",
        );
        return Some(Err(
            "Google returned conflicting authorization results.".into()
        ));
    }
    if let Some(error) = values.get("error") {
        respond(
            &mut connection.stream,
            "400 Bad Request",
            "Authorization was refused; the terminal has the rest.\n",
        );
        return Some(Err(format!(
            "Google refused authorization: {}.",
            reason(error, secrets)
        )));
    }
    if let Some(code) = values.get("code").filter(|code| !code.is_empty()) {
        respond(
            &mut connection.stream,
            "200 OK",
            "The grant is received; the terminal has the rest.\n",
        );
        return Some(Ok(code.clone()));
    }
    respond(
        &mut connection.stream,
        "400 Bad Request",
        "No authorization code.\n",
    );
    Some(Err("Google returned no authorization code.".into()))
}

fn parse_query(query: &str) -> Option<std::collections::BTreeMap<String, String>> {
    fn decode(value: &str) -> Option<String> {
        let mut bytes = value.bytes();
        let mut out = Vec::new();
        while let Some(byte) = bytes.next() {
            out.push(match byte {
                b'+' => b' ',
                b'%' => {
                    let digits = [bytes.next()?, bytes.next()?];
                    u8::from_str_radix(std::str::from_utf8(&digits).ok()?, 16).ok()?
                }
                byte => byte,
            });
        }
        String::from_utf8(out).ok()
    }
    let mut out = std::collections::BTreeMap::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=')?;
        if out.insert(decode(key)?, decode(value)?).is_some() {
            return None;
        }
    }
    Some(out)
}
