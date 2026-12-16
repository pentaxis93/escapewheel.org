use std::error::Error;
use std::fs::{File, symlink_metadata};
use std::io::{self, Read};
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use course::auth::{Login, Purchases, SenderBudget};
use course::clock::UtcClock;
use course::http::App;
use course::inventory;
use course::jobs::{Cadence, CallBudget, Queue};
use course::mail::{CodeMail, DeliveryFailure, Sender};
use course::merchant::{Environment, Snapshot};
use course::polar::{self, LookupError, Polar, SecretFormat, WebhookVerifier};
use course::session::Security;
use course::store;
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use uuid::Uuid;

type RunError = Box<dyn Error + Send + Sync>;

const USAGE: &str =
    "usage: course serve CONFIG | migrate CONFIG | worker CONFIG | activate CONFIG BUNDLE APPROVAL";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Database {
    socket: PathBuf,
    database: String,
    password_file: Option<PathBuf>,
}

impl Database {
    async fn connect(&self, role: &str) -> Result<PgPool, RunError> {
        if !self.socket.is_absolute() || self.database.is_empty() {
            return Err(invalid("invalid local database configuration"));
        }
        let mut options = PgConnectOptions::new_without_pgpass()
            .socket(&self.socket)
            .database(&self.database)
            .username(role)
            .ssl_mode(PgSslMode::Disable);
        if let Some(path) = &self.password_file {
            options = options.password(&secret(path)?);
        }
        let pool = PgPoolOptions::new()
            .max_connections(12)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await
            .map_err(|_| invalid("course database connection failed"))?;
        let actual: String = sqlx::query_scalar("SELECT current_user")
            .fetch_one(&pool)
            .await?;
        if actual != role {
            return Err(invalid("incorrect course database role"));
        }
        Ok(pool)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Merchant {
    environment: String,
    seller: Uuid,
    monthly: Uuid,
    annual: Uuid,
    benefit: Uuid,
    grace_seconds: Option<i64>,
    token_file: PathBuf,
    interval_seconds: i64,
    retry_min_seconds: i64,
    retry_max_seconds: i64,
    budget_seconds: i64,
    budget_calls: u32,
    budget_reserve: u32,
}

impl Merchant {
    fn services(&self, expected: &str) -> Result<(Environment, Polar, Cadence), RunError> {
        let environment = match self.environment.as_str() {
            "sandbox" if expected == "sandbox" => Environment::Sandbox,
            "production" if expected == "production" => Environment::Production,
            _ => return Err(invalid("mixed or invalid course environments")),
        };
        let duration = |seconds| {
            TimeDelta::try_seconds(seconds).ok_or_else(|| invalid("invalid merchant duration"))
        };
        let grace = self.grace_seconds.map(duration).transpose()?;
        let config = polar::Config::new(
            environment,
            self.seller,
            self.monthly,
            self.annual,
            self.benefit,
            grace,
        )
        .ok_or_else(|| invalid("invalid merchant settings"))?;
        let polar = Polar::new(config, &secret(&self.token_file)?)
            .ok_or_else(|| invalid("invalid merchant credential"))?;
        let budget = CallBudget::new(
            duration(self.budget_seconds)?,
            self.budget_calls,
            self.budget_reserve,
        )
        .ok_or_else(|| invalid("invalid merchant call budget"))?;
        let cadence = Cadence::new(
            duration(self.interval_seconds)?,
            duration(self.retry_min_seconds)?,
            duration(self.retry_max_seconds)?,
            budget,
        )
        .ok_or_else(|| invalid("invalid merchant polling settings"))?;
        Ok((environment, polar, cadence))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Worker {
    db: Database,
    environment: String,
    merchant: Merchant,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Web {
    db: Database,
    environment: String,
    merchant: Merchant,
    listen: SocketAddr,
    origin: String,
    help: String,
    editions: PathBuf,
    session_key_file: PathBuf,
    webhook_secret_file: PathBuf,
    webhook_secret_format: String,
    sender: RelayConfig,
    #[serde(default)]
    sender_budget: SenderBudget,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RelayConfig {
    environment: String,
    url: String,
    token_file: PathBuf,
    from: String,
}

struct Relay {
    config: RelayConfig,
    token: String,
    agent: ureq::Agent,
}

impl Relay {
    fn new(config: RelayConfig, expected: &str) -> Result<Self, RunError> {
        if config.environment != expected
            || !https_url(&config.url, false)
            || !config.from.contains('@')
            || config.from.bytes().any(|byte| !byte.is_ascii_graphic())
        {
            return Err(invalid("invalid mail relay configuration"));
        }
        let token = secret(&config.token_file)?;
        if token.bytes().any(|byte| !byte.is_ascii_graphic()) {
            return Err(invalid("invalid mail relay credential"));
        }
        let agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .proxy(None)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(8)))
            .build()
            .into();
        Ok(Self {
            config,
            token,
            agent,
        })
    }
}

impl Sender for Relay {
    async fn send(&self, mail: &CodeMail<'_>) -> Result<(), DeliveryFailure> {
        let agent = self.agent.clone();
        let url = self.config.url.clone();
        let auth = format!("Bearer {}", self.token);
        let idempotency = mail.delivery_id.to_string();
        let message = json!({
            "from": self.config.from,
            "to": [mail.mailbox],
            "subject": "Guided Practice sign-in code",
            "text": format!("Your sign-in code is {}. It expires at {}.", mail.code, mail.expires_at.to_rfc3339()),
        });
        tokio::task::spawn_blocking(move || {
            let payload = serde_json::to_vec(&message).map_err(|_| DeliveryFailure::Unavailable)?;
            let response = agent
                .post(url)
                .header("Content-Type", "application/json")
                .header("Authorization", auth)
                .header("Idempotency-Key", idempotency)
                .send(payload.as_slice())
                .map_err(|_| DeliveryFailure::Retryable)?;
            match response.status().as_u16() {
                200..=299 => Ok(()),
                408 | 429 | 500..=599 => Err(DeliveryFailure::Retryable),
                422 => Err(DeliveryFailure::Bounced),
                _ => Err(DeliveryFailure::Unavailable),
            }
        })
        .await
        .unwrap_or(Err(DeliveryFailure::Unavailable))
    }

    fn failed(&self, _: Uuid, failure: DeliveryFailure) {
        tracing::warn!(?failure, "course sign-in delivery failed");
    }
}

struct Registration {
    queue: Queue,
    polar: Polar,
}

impl Purchases for Registration {
    async fn exact(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, LookupError> {
        self.queue
            .registration(&self.polar)
            .exact(mailbox, now)
            .await
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Activation {
    db: Database,
    editions: PathBuf,
}

#[derive(Debug)]
struct StartupError(&'static str);

impl std::fmt::Display for StartupError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.0)
    }
}

impl Error for StartupError {}

fn invalid(message: &'static str) -> RunError {
    StartupError(message).into()
}

fn protected_file(path: &Path) -> Result<File, RunError> {
    let bad = || invalid("protected course file is unavailable");
    let metadata = symlink_metadata(path).map_err(|_| bad())?;
    if !path.is_absolute()
        || !metadata.is_file()
        || metadata.permissions().mode() & 0o037 != 0
        || metadata.len() > 64 * 1024
    {
        return Err(bad());
    }
    File::open(path).map_err(|_| bad())
}

fn config<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, RunError> {
    serde_json::from_reader(protected_file(path)?.take(64 * 1024))
        .map_err(|_| invalid("invalid protected course configuration"))
}

fn secret(path: &Path) -> Result<String, RunError> {
    let mut value = String::new();
    protected_file(path)?
        .take(64 * 1024)
        .read_to_string(&mut value)
        .map_err(|_| invalid("invalid protected course credential"))?;
    let value = value.trim_end_matches(['\r', '\n']);
    if value.is_empty() || value.contains(['\r', '\n', '\0']) {
        return Err(invalid("invalid protected course credential"));
    }
    Ok(value.to_owned())
}

fn protected_editions(path: &Path) -> Result<PathBuf, RunError> {
    let metadata =
        symlink_metadata(path).map_err(|_| invalid("course edition directory is unavailable"))?;
    if !path.is_absolute() || !metadata.is_dir() || metadata.permissions().mode() & 0o027 != 0 {
        return Err(invalid("course editions require a protected directory"));
    }
    Ok(path.to_owned())
}

fn https_url(value: &str, allow_query: bool) -> bool {
    value.parse::<ureq::http::Uri>().ok().is_some_and(|uri| {
        uri.scheme_str() == Some("https")
            && (allow_query || uri.query().is_none())
            && uri
                .authority()
                .is_some_and(|host| !host.as_str().contains('@'))
            && !value.contains('#')
    })
}

async fn require_schema(pool: &PgPool) -> Result<(), RunError> {
    if !matches!(store::check_schema(pool).await, Ok(true)) {
        return Err(invalid(
            "course database migrations are incomplete or differ from this binary",
        ));
    }
    Ok(())
}

async fn serve(config: Web) -> Result<(), RunError> {
    if !config.listen.ip().is_loopback() || !https_url(&config.help, true) {
        return Err(invalid("invalid course listener or help URL"));
    }
    let editions = protected_editions(&config.editions)?;
    let bytes = STANDARD
        .decode(secret(&config.session_key_file)?)
        .map_err(|_| invalid("invalid course session key"))?;
    let key = bytes
        .try_into()
        .map_err(|_| invalid("invalid course session key"))?;
    let security =
        Security::new(key, &config.origin).ok_or_else(|| invalid("invalid course origin"))?;
    let (environment, polar, cadence) = config.merchant.services(&config.environment)?;
    let sender = Relay::new(config.sender, &config.environment)?;
    let format = match config.webhook_secret_format.as_str() {
        "standard" => SecretFormat::Standard,
        "original-polar" => SecretFormat::OriginalPolar,
        _ => return Err(invalid("invalid merchant webhook setting")),
    };
    let verifier = WebhookVerifier::new(
        environment,
        config.merchant.seller,
        &secret(&config.webhook_secret_file)?,
        format,
    )
    .ok_or_else(|| invalid("invalid merchant webhook credential"))?;
    let pool = config.db.connect("course_web").await?;
    require_schema(&pool).await?;
    if !course::journal::check_role(&pool).await? {
        return Err(invalid("the course web role cannot isolate journal rows"));
    }
    let login = Login::new(
        pool.clone(),
        security.clone(),
        config.merchant.seller,
        environment,
    )
    .await?
    .with_sender_budget(config.sender_budget);
    let queue = Queue::initialize(pool.clone(), environment, cadence).await?;
    let purchases = Registration {
        queue: queue.clone(),
        polar,
    };
    let app = App {
        pool,
        security,
        login,
        purchases,
        sender,
        clock: UtcClock,
        editions,
        help: config.help,
        webhook: Some((queue, verifier)),
    };
    let listener = tokio::net::TcpListener::bind(config.listen)
        .await
        .map_err(|_| invalid("course listener could not start"))?;
    axum::serve(listener, course::http::router(app)).await?;
    Ok(())
}

async fn worker(config: Worker) -> Result<(), RunError> {
    let (environment, polar, cadence) = config.merchant.services(&config.environment)?;
    let pool = config.db.connect("course_jobs").await?;
    require_schema(&pool).await?;
    let queue = Queue::initialize(pool, environment, cadence).await?;
    loop {
        match queue.run_once(&polar, &UtcClock).await {
            Ok(true) => continue,
            Ok(false) => {}
            Err(_) => tracing::warn!("course worker could not reconcile grants"),
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn run(action: &str, settings: &Path, extra: &[std::ffi::OsString]) -> Result<(), RunError> {
    match action {
        "serve" => serve(config(settings)?).await,
        "worker" => worker(config(settings)?).await,
        "migrate" => {
            let db: Database = config(settings)?;
            store::migrate(&db.connect("course_owner").await?).await?;
            Ok(())
        }
        "activate" => {
            let cfg: Activation = config(settings)?;
            let pool = cfg.db.connect("course_owner").await?;
            require_schema(&pool).await?;
            let root = protected_editions(&cfg.editions)?;
            inventory::activate(
                &pool,
                Path::new(&extra[0]),
                &root,
                &secret(Path::new(&extra[1]))?,
            )
            .await
            .map_err(|_| invalid("course edition activation was refused"))
        }
        _ => unreachable!("checked command"),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [action, settings, extra @ ..] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let action = action.to_str().unwrap_or_default();
    if !matches!(
        (action, extra.len()),
        ("serve" | "worker" | "migrate", 0) | ("activate", 2)
    ) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_writer(io::stderr)
        .init();
    let result = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|_| invalid("course runtime could not start"))
        .and_then(|runtime| runtime.block_on(run(action, Path::new(settings), extra)));
    if let Err(error) = result {
        // Errors crossing service boundaries can contain private paths or credentials.
        if let Some(reason) = error.downcast_ref::<StartupError>() {
            eprintln!("{reason}");
        } else {
            eprintln!("course {action} failed");
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
