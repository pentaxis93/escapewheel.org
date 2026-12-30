use crate::google::{Grant, GrantChannel, agent, endpoint, json};
use crate::settings::Places;
use crate::time::Moment;
use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge,
    RedirectUrl, Scope, TokenResponse, TokenUrl, basic::BasicClient,
};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, Write};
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
    let server = tiny_http::Server::http(("127.0.0.1", port)).map_err(|_| {
        format!("Cannot listen on port {port} at 127.0.0.1; the port may be taken.")
    })?;
    let redirect = format!("http://{}/", server.server_addr());
    let client = BasicClient::new(ClientId::new(client_id.clone()))
        .set_client_secret(ClientSecret::new(client_secret.clone()))
        .set_auth_type(AuthType::RequestBody)
        .set_auth_uri(
            AuthUrl::new(places.auth.clone()).map_err(|_| "Invalid authorization endpoint.")?,
        )
        .set_token_uri(TokenUrl::new(places.token.clone()).map_err(|_| "Invalid token endpoint.")?)
        .set_redirect_uri(RedirectUrl::new(redirect).map_err(|_| "Invalid loopback address.")?);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (address, state) = client
        .authorize_url(|| CsrfToken::new_random_len(32))
        .add_scopes(SCOPES.map(|scope| Scope::new(scope.into())))
        .add_extra_param("access_type", "offline")
        .add_extra_param("prompt", "consent")
        .set_pkce_challenge(challenge)
        .url();
    writeln!(
        terminal.output,
        "Open this address in your browser:\n{address}"
    )
    .and_then(|_| terminal.output.flush())
    .map_err(|_| "Cannot print the address to open.")?;
    let code = wait_code(&server, &state)?;
    let agent = agent();
    let verifier_secret = verifier.secret().clone();
    let code_secret = code.secret().clone();
    let mut secrets = vec![
        client_id.as_str(),
        client_secret.as_str(),
        &verifier_secret,
        &code_secret,
    ];
    let token = client
        .exchange_code(code)
        .set_pkce_verifier(verifier)
        .request(
            &|request: oauth2::HttpRequest| -> Result<oauth2::HttpResponse, ureq::Error> {
                let mut response = agent.run(request)?;
                let body = response.body_mut().read_to_vec()?;
                Ok(response.map(|_| body))
            },
        )
        .map_err(|_| "The token endpoint could not grant authorization.")?;
    let access = token.access_token().secret();
    let refresh = token
        .refresh_token()
        .map(|token| token.secret())
        .filter(|text| !text.is_empty())
        .ok_or("The answer has no refresh token.")?;
    if access.is_empty() {
        return Err("The answer has no access token.".into());
    }
    secrets.extend([access.as_str(), refresh.as_str()]);
    let scopes: Vec<String> = token
        .scopes()
        .into_iter()
        .flatten()
        .map(|scope| scope.as_ref().to_owned())
        .collect();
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
    if answer.status().as_u16() != 200 {
        return Err("The channel endpoint refused authorization.".into());
    }
    let channels = json(&mut answer).map_err(|_| "The channel answer could not be read.")?;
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
        refresh_token: refresh.clone(),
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
        _ => Err("More than one client file. Leave just one.".into()),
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

fn wait_code(server: &tiny_http::Server, state: &CsrfToken) -> Result<AuthorizationCode, String> {
    let deadline = Instant::now() + Duration::from_secs(600);
    while let Some(request) = server
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| "The redirect listener failed.")?
    {
        let query = request.url().strip_prefix("/?");
        if request.method() != &tiny_http::Method::Get || query.is_none() {
            let _ = request
                .respond(tiny_http::Response::from_string("Not found.").with_status_code(404));
            if Instant::now() >= deadline {
                break;
            }
            continue;
        }
        let query = url::form_urlencoded::parse(query.unwrap().as_bytes());
        let exactly_one = |name| {
            let mut values = query.filter(|(key, _)| key == name).map(|(_, value)| value);
            let first = values.next()?;
            (values.next().is_none() && !first.is_empty()).then_some(first)
        };
        let result = if exactly_one("state").as_deref() != Some(state.secret().as_str()) {
            Err("The redirect state did not match.")
        } else if query.map(|(key, _)| key).any(|key| key == "error") {
            if exactly_one("code").is_some() {
                Err("The redirect held both a code and an error.")
            } else {
                Err("Authorization was denied.")
            }
        } else {
            exactly_one("code")
                .map(|code| AuthorizationCode::new(code.into_owned()))
                .ok_or("The redirect did not have one authorization code.")
        };
        let (status, message) = if result.is_ok() {
            (200, "The grant was received. Return to the terminal.")
        } else {
            (400, "The redirect was refused. Return to the terminal.")
        };
        let _ = request.respond(tiny_http::Response::from_string(message).with_status_code(status));
        return result.map_err(str::to_owned);
    }
    Err("The browser did not return authorization in ten minutes.".into())
}
