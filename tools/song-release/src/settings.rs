use crate::google::endpoint;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Places {
    pub feed: String,
    pub origin: String,
    pub token: String,
    pub auth: String,
    pub api: String,
    pub upload: String,
    pub workings: String,
    pub store: PathBuf,
    pub config: PathBuf,
    pub state: PathBuf,
}

#[derive(Debug)]
pub struct Settings {
    pub places: Places,
    pub liaison: String,
    pub mayor: String,
    pub city: String,
    pub from: String,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    fill: Option<String>,
    liaison: Option<String>,
    mayor: Option<String>,
    city: Option<String>,
    from: Option<String>,
    endpoints: Endpoints,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Endpoints {
    feed: String,
    origin: String,
    token: String,
    auth: String,
    api: String,
    upload: String,
    workings: String,
    store: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            feed: "https://escapewheel.org/feed.xml".into(),
            origin: "https://escapewheel.org/".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            auth: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            api: "https://www.googleapis.com/youtube/v3".into(),
            upload: "https://www.googleapis.com/upload/youtube/v3/videos".into(),
            workings: "https://github.com/pentaxis93/sigil-workings.git".into(),
            store: "~/.local/share/sigil-songs".into(),
        }
    }
}

impl Places {
    pub fn read(home: &Path) -> Result<Self, String> {
        Self::new(home, Config::read(home, false)?.endpoints)
    }

    fn new(home: &Path, endpoints: Endpoints) -> Result<Self, String> {
        for (name, value) in [
            ("feed", &endpoints.feed),
            ("origin", &endpoints.origin),
            ("token", &endpoints.token),
            ("auth", &endpoints.auth),
            ("api", &endpoints.api),
            ("upload", &endpoints.upload),
        ] {
            endpoint(value)
                .map_err(|_| format!("endpoints.{name} must be HTTPS or HTTP on 127.0.0.1."))?;
        }
        let workings = &endpoints.workings;
        if !(workings.starts_with("https://") && endpoint(workings).is_ok()
            || workings
                .strip_prefix("file://")
                .is_some_and(|path| !path.is_empty() && !path.chars().any(char::is_control)))
        {
            return Err("endpoints.workings must be HTTPS or file.".into());
        }
        let store = match endpoints.store.strip_prefix("~/") {
            Some(relative) => home.join(relative),
            None => PathBuf::from(endpoints.store),
        };
        Ok(Self {
            feed: endpoints.feed,
            origin: endpoints.origin,
            token: endpoints.token,
            auth: endpoints.auth,
            api: endpoints.api,
            upload: endpoints.upload,
            workings: endpoints.workings,
            store,
            config: home.join(".config/song-release"),
            state: home.join(".local/state/song-release"),
        })
    }

    pub fn grant_file(&self) -> PathBuf {
        self.config.join("grant.json")
    }
    pub fn ledger(&self) -> PathBuf {
        self.state.join("ledger.json")
    }
    pub fn lock(&self) -> PathBuf {
        self.state.join("lock")
    }
    pub fn take(&self) -> PathBuf {
        self.state.join("take")
    }
}

impl Settings {
    pub fn read(home: &Path) -> Result<Self, String> {
        let config = Config::read(home, true)?;
        if config.fill.as_deref().is_some_and(|fill| fill != "black") {
            return Err("fill must be black.".into());
        }
        let required = |value: Option<String>, key| {
            value
                .filter(|text| !text.is_empty())
                .ok_or_else(|| format!("{}: missing key {key}", config_file(home).display()))
        };
        Ok(Self {
            places: Places::new(home, config.endpoints)?,
            liaison: required(config.liaison, "liaison")?,
            mayor: required(config.mayor, "mayor")?,
            city: required(config.city, "city")?,
            from: required(config.from, "from")?,
        })
    }
}

fn config_file(home: &Path) -> PathBuf {
    home.join(".config/song-release/config.toml")
}

impl Config {
    fn read(home: &Path, required: bool) -> Result<Self, String> {
        let path = config_file(home);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if !required && error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        toml::from_str(&text).map_err(|_| format!("{}: invalid settings", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn deployed_mail_settings_work_without_an_endpoint_table_or_fill() {
        let home = tempfile::tempdir().unwrap();
        let path = config_file(home.path());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "liaison='liaison'\nmayor='mayor'\ncity='/made-up/city'\nfrom='controller'\n",
        )
        .unwrap();
        let settings = Settings::read(home.path()).unwrap();
        assert_eq!(settings.places.feed, "https://escapewheel.org/feed.xml");
        assert_eq!(
            settings.places.store,
            home.path().join(".local/share/sigil-songs")
        );
        assert_eq!(settings.liaison, "liaison");
    }

    #[test]
    fn settings_cannot_leak_values_or_open_a_cleartext_connection_off_loopback() {
        let home = tempfile::tempdir().unwrap();
        let path = config_file(home.path());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for config in [
            "fill = ['MADE-UP-PRIVATE'",
            "[endpoints]\ntoken = 'http://127.0.0.1@MADE-UP-PRIVATE.invalid/'",
            "[endpoints]\ntoken = 'http://127.0.0.1.MADE-UP-PRIVATE.invalid/'",
        ] {
            fs::write(&path, config).unwrap();
            let error = Places::read(home.path()).unwrap_err();
            assert!(!error.contains("MADE-UP-PRIVATE"));
        }
    }
}
