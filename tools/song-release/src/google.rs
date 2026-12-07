use crate::ports::{Asked, Channel, Google, Video};
use crate::settings::Places;
use crate::time::Moment;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::http::{Response, Uri};

/// The kept grant. It intentionally has no credential-revealing Debug.
#[derive(Serialize, Deserialize)]
pub struct Grant {
    pub client_id: String,
    pub client_secret: String,
    pub refresh_token: String,
    pub scopes: Vec<String>,
    pub channel: GrantChannel,
    pub granted: Moment,
}

#[derive(Serialize, Deserialize)]
pub struct GrantChannel {
    pub id: String,
    pub title: String,
    pub handle: String,
    pub uploads: String,
}

impl Grant {
    pub fn read(path: &Path) -> Result<Self, Google> {
        let bytes = std::fs::read(path).map_err(|_| Google::Refused("no readable grant".into()))?;
        serde_json::from_slice(&bytes).map_err(|_| Google::Refused("invalid grant file".into()))
    }

    pub fn write(&self, path: &Path) -> Result<(), Google> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            crate::ledger::state_folder(parent)
                .map_err(|_| Google::Refused("cannot keep the grant".into()))?;
        }
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|_| Google::Refused("cannot encode the grant".into()))?;
        crate::ledger::write_whole(path, &bytes)
            .map_err(|_| Google::Refused("cannot keep the grant".into()))
    }
}

/// Google's wire adapter. Credentials and request/response text never become
/// diagnostics. A request is replayed only for one explicit 401 renewal.
pub struct Api {
    agent: ureq::Agent,
    token: String,
    api: String,
    upload: String,
    upload_origin: Uri,
    grant_path: PathBuf,
    grant: Grant,
    access: Option<String>,
    // A later refusal may echo an older token after the active one is cleared.
    redactions: Vec<String>,
}

impl Api {
    pub fn new(places: &Places, grant: &Path) -> Result<Self, Google> {
        for address in [&places.token, &places.api, &places.upload] {
            endpoint(address)?;
        }
        Ok(Self {
            agent: ureq::Agent::config_builder()
                .max_redirects(0)
                .http_status_as_error(false)
                .proxy(None)
                // No pooled connection can trigger a stale-connection replay.
                .max_idle_connections(0)
                .timeout_connect(Some(Duration::from_secs(30)))
                .timeout_per_read(Some(Duration::from_secs(120)))
                .timeout_per_write(Some(Duration::from_secs(120)))
                .timeout_global(None)
                .timeout_per_call(None)
                .build()
                .into(),
            token: places.token.clone(),
            api: places.api.trim_end_matches('/').into(),
            upload: places.upload.clone(),
            upload_origin: endpoint(&places.upload)?,
            grant_path: grant.into(),
            grant: Grant::read(grant)?,
            access: None,
            redactions: Vec::new(),
        })
    }

    fn ready(&self) -> Result<(), Google> {
        self.access
            .as_ref()
            .map(|_| ())
            .ok_or_else(|| Google::Refused("the run did not renew".into()))
    }

    fn session(&self, address: &str) -> Result<(), Google> {
        self.ready()?;
        let candidate = endpoint(address)?;
        let origin = &self.upload_origin;
        if candidate.scheme_str() != origin.scheme_str()
            || !candidate
                .host()
                .unwrap()
                .eq_ignore_ascii_case(origin.host().unwrap())
            || port(&candidate) != port(origin)
        {
            return Err(Google::Rejected("upload session has another origin".into()));
        }
        Ok(())
    }

    fn call(
        &mut self,
        renewed: &mut bool,
        mut send: impl FnMut(&ureq::Agent, &str) -> Result<Response<ureq::Body>, Google>,
    ) -> Result<Response<ureq::Body>, Google> {
        for _ in 0..2 {
            let token = self
                .access
                .as_deref()
                .ok_or_else(|| Google::Refused("the run did not renew".into()))?;
            let answer = send(&self.agent, token)?;
            if answer.status().as_u16() != 401 {
                return Ok(answer);
            }
            drop(answer);
            self.access = None;
            if *renewed {
                return Err(Google::Refused("401 after renewal".into()));
            }
            *renewed = true;
            self.renew()?;
        }
        unreachable!()
    }

    fn reason(&self, value: &Value, pointer: &str) -> String {
        let Some(reason) = value.pointer(pointer).and_then(Value::as_str) else {
            return "unspecified".into();
        };
        // Google's reasons are short identifiers, never prose. In particular,
        // reject URLs, headers, raw JSON, and echoes of any kept credential.
        let credentials = [
            self.grant.client_id.as_str(),
            self.grant.client_secret.as_str(),
            self.grant.refresh_token.as_str(),
            self.access.as_deref().unwrap_or(""),
        ];
        if reason.is_empty()
            || reason.len() > 64
            || !reason
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || credentials
                .iter()
                .any(|secret| !secret.is_empty() && reason.contains(secret))
            || self
                .redactions
                .iter()
                .any(|secret| !secret.is_empty() && reason.contains(secret))
        {
            "unspecified".into()
        } else {
            reason.into()
        }
    }

    fn failure(&self, answer: &mut Response<ureq::Body>, sending: bool) -> Google {
        let status = answer.status().as_u16();
        if matches!(status, 408 | 429 | 500..=599) || (sending && matches!(status, 404 | 410)) {
            return Google::Unanswered(format!("HTTP {status}"));
        }
        let value = json(answer).unwrap_or(Value::Null);
        let reason = self.reason(&value, "/error/errors/0/reason");
        match (status, reason.as_str()) {
            (403, "insufficientPermissions") => Google::Refused(reason),
            (403, "quotaExceeded") => Google::Quota,
            (400 | 403, "uploadLimitExceeded") => Google::UploadLimit,
            (403, _) => Google::Forbidden(reason),
            (400..=499, _) => Google::Rejected(reason),
            _ => Google::Unanswered(format!("unexpected HTTP {status}")),
        }
    }
}

fn endpoint(address: &str) -> Result<Uri, Google> {
    let bad = || Google::Rejected("invalid HTTP endpoint".into());
    let uri: Uri = address.parse().map_err(|_| bad())?;
    if uri.authority().is_none_or(|a| a.as_str().contains('@'))
        || uri.host().is_none_or(str::is_empty)
        || !(uri.scheme_str() == Some("https")
            || (uri.scheme_str() == Some("http") && uri.host() == Some("127.0.0.1")))
    {
        return Err(bad());
    }
    Ok(uri)
}

fn port(uri: &Uri) -> u16 {
    uri.port_u16()
        .unwrap_or(if uri.scheme_str() == Some("https") {
            443
        } else {
            80
        })
}

fn no_answer(_: ureq::Error) -> Google {
    Google::Unanswered("Google did not answer".into())
}

fn json(answer: &mut Response<ureq::Body>) -> Result<Value, Google> {
    let text = answer
        .body_mut()
        .read_to_string()
        .map_err(|_| Google::Unanswered("unreadable Google answer".into()))?;
    serde_json::from_str(&text).map_err(|_| Google::Unanswered("invalid Google answer".into()))
}

fn video(value: &Value, listing: bool) -> Result<Video, Google> {
    let field = |pointer| {
        value
            .pointer(pointer)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| Google::Unanswered("incomplete video answer".into()))
    };
    Ok(Video {
        id: field(if listing {
            "/snippet/resourceId/videoId"
        } else {
            "/id"
        })?,
        title: field("/snippet/title")?,
        description: field("/snippet/description")?,
        privacy: value
            .pointer("/status/privacyStatus")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

impl Channel for Api {
    fn renew(&mut self) -> Result<(), Google> {
        self.access = None;
        let mut answer = self
            .agent
            .post(&self.token)
            .send_form([
                ("client_id", self.grant.client_id.as_str()),
                ("client_secret", self.grant.client_secret.as_str()),
                ("refresh_token", self.grant.refresh_token.as_str()),
                ("grant_type", "refresh_token"),
            ])
            .map_err(|_| Google::Unreachable("token endpoint did not answer".into()))?;
        let status = answer.status().as_u16();
        if status != 200 {
            if matches!(status, 429 | 500..=599) || !(400..=499).contains(&status) {
                return Err(Google::Unreachable(format!("token endpoint HTTP {status}")));
            }
            let value = json(&mut answer).unwrap_or(Value::Null);
            return Err(Google::Refused(self.reason(&value, "/error")));
        }
        #[derive(Deserialize)]
        struct Renewed {
            access_token: String,
            refresh_token: Option<String>,
        }
        let value =
            json(&mut answer).map_err(|_| Google::Unreachable("unreadable token answer".into()))?;
        let renewed: Renewed = serde_json::from_value(value)
            .map_err(|_| Google::Unreachable("invalid token answer".into()))?;
        if renewed.access_token.is_empty() || renewed.refresh_token.as_deref() == Some("") {
            return Err(Google::Unreachable("incomplete token answer".into()));
        }
        if let Some(refresh) = renewed.refresh_token {
            self.redactions.push(self.grant.refresh_token.clone());
            self.grant.refresh_token = refresh;
            self.grant.write(&self.grant_path)?;
        }
        self.redactions.push(renewed.access_token.clone());
        self.access = Some(renewed.access_token);
        Ok(())
    }

    fn uploads(&mut self) -> Result<Vec<Video>, Google> {
        let address = format!("{}/playlistItems", self.api);
        let playlist = self.grant.channel.uploads.clone();
        let mut page: Option<String> = None;
        let mut seen = std::collections::BTreeSet::new();
        let mut videos = Vec::new();
        let mut renewed = false;
        loop {
            let mut answer = self.call(&mut renewed, |agent, token| {
                let mut request = agent
                    .get(&address)
                    .query("part", "snippet,status")
                    .query("playlistId", &playlist)
                    .query("maxResults", "50")
                    .header("Authorization", format!("Bearer {token}"));
                if let Some(page) = &page {
                    request = request.query("pageToken", page);
                }
                request.call().map_err(no_answer)
            })?;
            if answer.status().as_u16() != 200 {
                let failure = self.failure(&mut answer, false);
                if page.is_none()
                    && answer.status().as_u16() == 404
                    && matches!(&failure, Google::Rejected(r) if r == "playlistNotFound")
                {
                    return Ok(Vec::new());
                }
                return Err(failure);
            }
            let value = json(&mut answer)?;
            let items = value
                .get("items")
                .and_then(Value::as_array)
                .ok_or_else(|| Google::Unanswered("incomplete listing answer".into()))?;
            for item in items {
                videos.push(video(item, true)?);
            }
            page = value
                .get("nextPageToken")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let Some(next) = &page else {
                return Ok(videos);
            };
            if !seen.insert(next.clone()) {
                return Err(Google::Unanswered("repeated listing page".into()));
            }
        }
    }

    fn open(&mut self, package: &str, size: u64) -> Result<String, Google> {
        let address = self.upload.clone();
        let mut answer = self.call(&mut false, |agent, token| {
            agent
                .post(&address)
                .query("uploadType", "resumable")
                .query("part", "snippet,status")
                .header("Authorization", format!("Bearer {token}"))
                .header("Content-Type", "application/json; charset=UTF-8")
                .header("X-Upload-Content-Type", "video/mp4")
                .header("X-Upload-Content-Length", size.to_string())
                .send(package)
                .map_err(no_answer)
        })?;
        if answer.status().as_u16() != 200 {
            return Err(self.failure(&mut answer, false));
        }
        let session = answer
            .headers()
            .get("Location")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| Google::Unanswered("no upload session in answer".into()))?
            .to_string();
        self.session(&session)?;
        Ok(session)
    }

    fn send(
        &mut self,
        session: &str,
        video_path: &Path,
        from: u64,
        size: u64,
    ) -> Result<Video, Google> {
        self.session(session)?;
        if from >= size {
            return Err(Google::Rejected(
                "upload offset is at or past the end".into(),
            ));
        }
        let mut answer = self.call(&mut false, |agent, token| {
            let mut file = File::open(video_path)
                .map_err(|_| Google::Rejected("cannot read the video".into()))?;
            if file
                .metadata()
                .map_err(|_| Google::Rejected("cannot read the video size".into()))?
                .len()
                != size
            {
                return Err(Google::Rejected("video size changed".into()));
            }
            file.seek(SeekFrom::Start(from))
                .map_err(|_| Google::Rejected("cannot seek the video".into()))?;
            let mut request = agent
                .put(session)
                .header("Authorization", format!("Bearer {token}"))
                .header("Content-Type", "video/mp4")
                .header("Content-Length", (size - from).to_string());
            if from > 0 {
                request =
                    request.header("Content-Range", format!("bytes {from}-{}/{size}", size - 1));
            }
            let mut remaining = file.take(size - from);
            request
                .send(ureq::SendBody::from_reader(&mut remaining))
                .map_err(no_answer)
        })?;
        if !matches!(answer.status().as_u16(), 200 | 201) {
            return Err(self.failure(&mut answer, true));
        }
        video(&json(&mut answer)?, false)
    }

    fn ask(&mut self, session: &str, size: u64) -> Result<Asked, Google> {
        self.session(session)?;
        let mut answer = self.call(&mut false, |agent, token| {
            agent
                .put(session)
                .header("Authorization", format!("Bearer {token}"))
                .header("Content-Range", format!("bytes */{size}"))
                .send_empty()
                .map_err(no_answer)
        })?;
        match answer.status().as_u16() {
            200 | 201 => Ok(Asked::Whole(video(&json(&mut answer)?, false)?)),
            404 | 410 => Ok(Asked::Gone),
            308 => {
                let Some(range) = answer.headers().get("Range") else {
                    return Ok(Asked::Holds(0));
                };
                let held = range
                    .to_str()
                    .ok()
                    .and_then(|v| v.strip_prefix("bytes=0-"))
                    .and_then(|v| v.parse::<u64>().ok())
                    .and_then(|last| last.checked_add(1))
                    .ok_or_else(|| Google::Unanswered("invalid upload range".into()))?;
                Ok(Asked::Holds(held))
            }
            _ => Err(self.failure(&mut answer, false)),
        }
    }
}

impl std::fmt::Display for Google {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(reason) => write!(f, "grant refused: {reason}"),
            Self::Quota => f.write_str("YouTube quota exceeded"),
            Self::UploadLimit => f.write_str("YouTube upload limit exceeded"),
            Self::Rejected(reason) => write!(f, "request rejected: {reason}"),
            Self::Forbidden(reason) => write!(f, "channel forbidden: {reason}"),
            Self::Unanswered(reason) => write!(f, "Google unanswered: {reason}"),
            Self::Unreachable(reason) => write!(f, "grant endpoint unreachable: {reason}"),
        }
    }
}

impl std::fmt::Debug for Google {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for Google {}
