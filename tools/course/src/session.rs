use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::clock::Clock;
use crate::store::{Session, StoreError};

pub const COOKIE_NAME: &str = "__Host-course";
const COOKIE_ATTRIBUTES: &str = "; Path=/; Secure; HttpOnly; SameSite=Lax";
const IDLE: TimeDelta = TimeDelta::minutes(30);
const ABSOLUTE: TimeDelta = TimeDelta::hours(12);

#[derive(Clone)]
pub struct Security {
    key: [u8; 32],
    origin: String,
}

pub struct Browser {
    pub handle: String,
    pub form_token: String,
}

pub struct Write<'a> {
    pub handle: &'a str,
    pub form_token: &'a str,
    pub origin: Option<&'a str>,
}

impl Security {
    pub fn new(key: [u8; 32], origin: &str) -> Option<Self> {
        let uri: ureq::http::Uri = origin.parse().ok()?;
        let authority = uri.authority()?;
        (uri.scheme_str() == Some("https")
            && uri.query().is_none()
            && uri.path() == "/"
            && !authority.as_str().contains('@')
            && origin == format!("https://{authority}"))
        .then(|| Self {
            key,
            origin: origin.to_owned(),
        })
    }

    #[cfg(feature = "fixtures")]
    pub fn fixture(key: [u8; 32], origin: &str) -> Option<Self> {
        let address: std::net::SocketAddr = origin.strip_prefix("http://")?.parse().ok()?;
        (address.ip().is_loopback() && address.port() != 0).then(|| Self {
            key,
            origin: origin.to_owned(),
        })
    }

    pub fn challenge(&self) -> Result<Browser, StoreError> {
        self.browser(b"challenge")
    }

    fn browser(&self, scope: &[u8]) -> Result<Browser, StoreError> {
        let raw = random::<32>()?;
        Ok(Browser {
            handle: URL_SAFE_NO_PAD.encode(raw),
            form_token: URL_SAFE_NO_PAD.encode(self.tag(b"form", &[scope, &raw])),
        })
    }

    pub(crate) fn challenge_form_token(&self, handle: &str) -> Option<String> {
        let raw = decode(handle)?;
        Some(URL_SAFE_NO_PAD.encode(self.tag(b"form", &[b"challenge", &raw])))
    }

    pub fn form_token(&self, handle: &str) -> Option<String> {
        let raw = decode(handle)?;
        Some(URL_SAFE_NO_PAD.encode(self.tag(b"form", &[b"session", &raw])))
    }

    pub(crate) fn browser_write(&self, write: Write<'_>, scope: &[u8]) -> Option<[u8; 32]> {
        if write.origin.is_some_and(|origin| origin != self.origin) {
            return None;
        }
        let raw = decode(write.handle)?;
        let token = decode(write.form_token)?;
        if !self.matches(b"form", &[scope, &raw], &token) {
            return None;
        }
        Some(self.tag(scope, &[&raw]))
    }

    pub(crate) fn tag(&self, label: &[u8], parts: &[&[u8]]) -> [u8; 32] {
        self.mac(label, parts).finalize().into_bytes().into()
    }

    pub(crate) fn matches(&self, label: &[u8], parts: &[&[u8]], expected: &[u8]) -> bool {
        self.mac(label, parts).verify_slice(expected).is_ok()
    }

    fn mac(&self, label: &[u8], parts: &[&[u8]]) -> Hmac<Sha256> {
        let mut mac = Hmac::new_from_slice(&self.key).expect("HMAC accepts a 32-byte key");
        for part in std::iter::once(label).chain(parts.iter().copied()) {
            mac.update(&(part.len() as u64).to_be_bytes());
            mac.update(part);
        }
        mac
    }

    pub(crate) async fn issue(
        &self,
        db: &mut PgConnection,
        member_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Browser, StoreError> {
        let browser = self.browser(b"session")?;
        let digest = self.tag(
            b"session",
            &[&decode(&browser.handle).expect("encoded random handle")],
        );
        sqlx::query("INSERT INTO sessions (digest, member_id, idle_until, expires_at) VALUES ($1, $2, $3, $4)")
            .bind(&digest[..]).bind(member_id).bind(now + IDLE).bind(now + ABSOLUTE)
            .execute(db).await?;
        Ok(browser)
    }

    pub async fn read(
        &self,
        pool: &PgPool,
        handle: &str,
        clock: &impl Clock,
        renew_idle: bool,
    ) -> Result<Option<Session>, StoreError> {
        let Some(raw) = decode(handle) else {
            return Ok(None);
        };
        let digest = self.tag(b"session", &[&raw]);
        let now = clock.now();
        let member_id = if renew_idle {
            sqlx::query_scalar(
                "UPDATE sessions SET idle_until = GREATEST(idle_until, LEAST(expires_at, $3))
                 WHERE digest = $1 AND revoked_at IS NULL AND idle_until > $2 AND expires_at > $2
                 AND EXISTS (SELECT 1 FROM members WHERE id = sessions.member_id
                   AND COALESCE(course_retention_deadline(confirmed_lapse) > $2, true))
                 RETURNING member_id",
            )
            .bind(&digest[..])
            .bind(now)
            .bind(now + IDLE)
            .fetch_optional(pool)
            .await?
        } else {
            let mut connection = pool.acquire().await?;
            active_member(&mut connection, &digest, now).await?
        };
        Ok(member_id.map(|member_id| Session { member_id, digest }))
    }

    pub async fn logout(
        &self,
        pool: &PgPool,
        write: Write<'_>,
        clock: &impl Clock,
    ) -> Result<bool, StoreError> {
        let Some(digest) = self.browser_write(write, b"session") else {
            return Ok(false);
        };
        let now = clock.now();
        let updated = sqlx::query(
            "UPDATE sessions SET revoked_at = $2 WHERE digest = $1 AND revoked_at IS NULL
             AND idle_until > $2 AND expires_at > $2",
        )
        .bind(&digest[..])
        .bind(now)
        .execute(pool)
        .await?;
        Ok(updated.rows_affected() == 1)
    }
}

pub fn cookie(handle: &str) -> Option<String> {
    decode(handle)?;
    Some(format!("{COOKIE_NAME}={handle}{COOKIE_ATTRIBUTES}"))
}

pub fn clear_cookie() -> String {
    format!("{COOKIE_NAME}={COOKIE_ATTRIBUTES}; Max-Age=0")
}

pub(crate) fn random<const N: usize>() -> Result<[u8; N], StoreError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| StoreError::RandomUnavailable)?;
    Ok(bytes)
}

fn decode(encoded: &str) -> Option<[u8; 32]> {
    if encoded.len() != 43 {
        return None;
    }
    let mut raw = [0; 32];
    (URL_SAFE_NO_PAD.decode_slice(encoded, &mut raw).ok()? == raw.len()).then_some(raw)
}

pub(crate) async fn active_member(
    db: &mut PgConnection,
    digest: &[u8; 32],
    now: DateTime<Utc>,
) -> Result<Option<Uuid>, StoreError> {
    Ok(sqlx::query_scalar(
        "SELECT member_id FROM sessions WHERE digest = $1 AND revoked_at IS NULL
         AND idle_until > $2 AND expires_at > $2
         AND EXISTS (SELECT 1 FROM members WHERE id = sessions.member_id
           AND COALESCE(course_retention_deadline(confirmed_lapse) > $2, true))",
    )
    .bind(&digest[..])
    .bind(now)
    .fetch_optional(db)
    .await?)
}
