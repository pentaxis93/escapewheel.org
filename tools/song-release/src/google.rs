use crate::ports::{Channel, Google, Video};
use crate::settings::Places;
use crate::time::Moment;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::File;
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
        let bytes = std::fs::read(path).map_err(|_| Google::Refused)?;
        serde_json::from_slice(&bytes).map_err(|_| Google::Refused)
    }

    pub fn write(&self, path: &Path) -> Result<(), Google> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            crate::ledger::state_folder(parent).map_err(|_| Google::Refused)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| Google::Refused)?;
        crate::ledger::write_whole(path, &bytes).map_err(|_| Google::Refused)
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
}

impl Api {
    pub fn new(places: &Places, grant: &Path) -> Result<Self, Google> {
        for address in [&places.token, &places.api, &places.upload] {
            endpoint(address)?;
        }
        Ok(Self {
            agent: agent(),
            token: places.token.clone(),
            api: places.api.trim_end_matches('/').into(),
            upload: places.upload.clone(),
            upload_origin: endpoint(&places.upload)?,
            grant_path: grant.into(),
            grant: Grant::read(grant)?,
            access: None,
        })
    }

    fn ready(&self) -> Result<(), Google> {
        self.access.as_ref().map(|_| ()).ok_or(Google::Refused)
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
            return Err(Google::Rejected);
        }
        Ok(())
    }

    fn call(
        &mut self,
        renewed: &mut bool,
        mut send: impl FnMut(&ureq::Agent, &str) -> Result<Response<ureq::Body>, Google>,
    ) -> Result<Response<ureq::Body>, Google> {
        for _ in 0..2 {
            let token = self.access.as_deref().ok_or(Google::Refused)?;
            let answer = send(&self.agent, token)?;
            if answer.status().as_u16() != 401 {
                return Ok(answer);
            }
            drop(answer);
            self.access = None;
            if *renewed {
                return Err(Google::Refused);
            }
            *renewed = true;
            self.renew()?;
        }
        unreachable!()
    }

    fn failure(answer: &mut Response<ureq::Body>) -> Google {
        let status = answer.status().as_u16();
        let body = json(answer).unwrap_or(Value::Null);
        let reason = body
            .pointer("/error/errors/0/reason")
            .and_then(Value::as_str);
        match (status, reason) {
            (401, _) | (403, Some("insufficientPermissions")) => Google::Refused,
            (403, Some("quotaExceeded")) => Google::Quota,
            (400 | 403, Some("uploadLimitExceeded")) => Google::UploadLimit,
            (403, _) => Google::Forbidden,
            (400..=499, _) if !matches!(status, 408 | 429) => Google::Rejected,
            _ => Google::Unanswered,
        }
    }
}

pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .proxy(None)
        // No pooled connection can trigger a stale-connection replay.
        .max_idle_connections(0)
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(120)))
        .timeout_per_write(Some(Duration::from_secs(120)))
        .build()
        .into()
}

pub(crate) fn endpoint(address: &str) -> Result<Uri, Google> {
    let uri: Uri = address.parse().map_err(|_| Google::Rejected)?;
    if uri.authority().is_none_or(|a| a.as_str().contains('@'))
        || uri.host().is_none_or(str::is_empty)
        || !(uri.scheme_str() == Some("https")
            || (uri.scheme_str() == Some("http") && uri.host() == Some("127.0.0.1")))
    {
        return Err(Google::Rejected);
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
    Google::Unanswered
}

pub(crate) fn json(answer: &mut Response<ureq::Body>) -> Result<Value, Google> {
    let text = answer
        .body_mut()
        .read_to_string()
        .map_err(|_| Google::Unanswered)?;
    serde_json::from_str(&text).map_err(|_| Google::Unanswered)
}

fn video(value: &Value, listing: bool) -> Result<Video, Google> {
    let field = |pointer| {
        value
            .pointer(pointer)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(Google::Unanswered)
    };
    Ok(Video {
        id: {
            let id = field(if listing {
                "/snippet/resourceId/videoId"
            } else {
                "/id"
            })?;
            if id.is_empty()
                || id.len() > 64
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            {
                return Err(Google::Unanswered);
            }
            id
        },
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
            .map_err(|_| Google::Unreachable)?;
        let status = answer.status().as_u16();
        if status != 200 {
            return Err(
                if (400..=499).contains(&status) && !matches!(status, 408 | 429) {
                    Google::Refused
                } else {
                    Google::Unreachable
                },
            );
        }
        #[derive(Deserialize)]
        struct Renewed {
            access_token: String,
            refresh_token: Option<String>,
        }
        let value = json(&mut answer).map_err(|_| Google::Unreachable)?;
        let renewed: Renewed = serde_json::from_value(value).map_err(|_| Google::Unreachable)?;
        if renewed.access_token.is_empty() || renewed.refresh_token.as_deref() == Some("") {
            return Err(Google::Unreachable);
        }
        if let Some(refresh) = renewed.refresh_token {
            self.grant.refresh_token = refresh;
            self.grant.write(&self.grant_path)?;
        }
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
                return Err(Self::failure(&mut answer));
            }
            let value = json(&mut answer)?;
            let items = value
                .get("items")
                .and_then(Value::as_array)
                .ok_or(Google::Unanswered)?;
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
                return Err(Google::Unanswered);
            }
        }
    }

    fn open(&mut self, package: &str, size: u64) -> Result<String, Google> {
        if size == 0 {
            return Err(Google::Rejected);
        }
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
            return Err(Self::failure(&mut answer));
        }
        let session = answer
            .headers()
            .get("Location")
            .and_then(|v| v.to_str().ok())
            .ok_or(Google::Unanswered)?
            .to_string();
        self.session(&session)?;
        Ok(session)
    }

    fn send(&mut self, session: &str, video_path: &Path, size: u64) -> Result<Video, Google> {
        self.session(session)?;
        let file = File::open(video_path).map_err(|_| Google::Rejected)?;
        if size == 0 || !file.metadata().is_ok_and(|metadata| metadata.len() == size) {
            return Err(Google::Rejected);
        }
        // Once media may have been accepted, the next request is a listing.
        let token = self.access.as_deref().unwrap();
        let mut answer = self
            .agent
            .put(session)
            .header("Authorization", format!("Bearer {token}"))
            .header("Content-Type", "video/mp4")
            .header("Content-Length", size.to_string())
            .send(file)
            .map_err(no_answer)?;
        if !matches!(answer.status().as_u16(), 200 | 201) {
            return Err(Self::failure(&mut answer));
        }
        video(&json(&mut answer)?, false)
    }
}

impl std::fmt::Display for Google {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Refused => "YouTube refused the grant",
            Self::Quota => "YouTube's quota is exhausted",
            Self::UploadLimit => "The channel reached its upload limit",
            Self::Rejected => "YouTube rejected the request",
            Self::Forbidden => "YouTube forbids access to the channel",
            Self::Unanswered => "YouTube did not give a usable answer",
            Self::Unreachable => "The grant endpoint could not be reached",
        })
    }
}
