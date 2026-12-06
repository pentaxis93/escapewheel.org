use std::path::{Path, PathBuf};

/// Where the job reaches and what it keeps where.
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

/// The places, and the five keys.
#[derive(Debug)]
pub struct Settings {
    pub places: Places,
    pub fill: String,
    pub liaison: String,
    pub mayor: String,
    pub city: String,
    pub from: String,
}

impl Places {
    pub fn read(home: &Path) -> Result<Self, String> {
        Self::from_table(home, &read_file(home, false)?)
    }

    fn from_table(home: &Path, table: &toml::Table) -> Result<Self, String> {
        let endpoints = table
            .get("endpoints")
            .map(|value| {
                value
                    .as_table()
                    .ok_or_else(|| "endpoints must be a table".to_string())
            })
            .transpose()?;
        let endpoint = |key: &str, default: &str| -> Result<String, String> {
            match endpoints.and_then(|table| table.get(key)) {
                Some(value) => value
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| format!("endpoints.{key} must be a string")),
                None => Ok(default.to_string()),
            }
        };
        let places = Self {
            feed: endpoint("feed", "https://escapewheel.org/feed.xml")?,
            origin: endpoint("origin", "https://escapewheel.org/")?,
            token: endpoint("token", "https://oauth2.googleapis.com/token")?,
            auth: endpoint("auth", "https://accounts.google.com/o/oauth2/v2/auth")?,
            api: endpoint("api", "https://www.googleapis.com/youtube/v3")?,
            upload: endpoint(
                "upload",
                "https://www.googleapis.com/upload/youtube/v3/videos",
            )?,
            workings: endpoint(
                "workings",
                "https://github.com/pentaxis93/sigil-workings.git",
            )?,
            store: {
                let store = endpoint("store", "~/.local/share/sigil-songs")?;
                match store.strip_prefix("~/") {
                    Some(relative) => home.join(relative),
                    None => PathBuf::from(store),
                }
            },
            config: home.join(".config/song-release"),
            state: home.join(".local/state/song-release"),
        };
        for (key, address) in [
            ("feed", &places.feed),
            ("origin", &places.origin),
            ("token", &places.token),
            ("auth", &places.auth),
            ("api", &places.api),
            ("upload", &places.upload),
        ] {
            if !web_address(address, true) {
                return Err(format!(
                    "endpoints.{key} must be https or http on 127.0.0.1"
                ));
            }
        }
        if !web_address(&places.workings, false)
            && !places
                .workings
                .strip_prefix("file://")
                .is_some_and(|path| !path.is_empty() && !path.chars().any(char::is_control))
        {
            return Err("endpoints.workings must be https or file".into());
        }
        Ok(places)
    }
    pub fn settings_file(&self) -> PathBuf {
        self.config.join("config.toml")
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
    pub fn videos(&self) -> PathBuf {
        self.state.join("videos")
    }
    pub fn take(&self) -> PathBuf {
        self.state.join("take")
    }
}
impl Settings {
    pub fn read(home: &Path) -> Result<Self, String> {
        let table = read_file(home, true)?;
        let required = |key: &str| {
            table
                .get(key)
                .and_then(toml::Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| {
                    format!(
                        "{}: missing key {key}",
                        home.join(".config/song-release/config.toml").display()
                    )
                })
        };
        let fill = required("fill")?;
        if fill != "black" {
            return Err("fill must be black".into());
        }
        Ok(Self {
            places: Places::from_table(home, &table)?,
            fill,
            liaison: required("liaison")?,
            mayor: required("mayor")?,
            city: required("city")?,
            from: required("from")?,
        })
    }
}

// Parse the authority separately so a loopback-looking user name or host
// prefix cannot permit cleartext to another host. No configuration value is
// repeated in a diagnostic: endpoints may contain sensitive query parameters.
fn web_address(address: &str, loopback: bool) -> bool {
    if address
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return false;
    }
    let Some((scheme, rest)) = address.split_once("://") else {
        return false;
    };
    if scheme != "https" && !(loopback && scheme == "http") {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let (host, port) = if let Some(ipv6) = authority.strip_prefix('[') {
        let Some((host, tail)) = ipv6.split_once(']') else {
            return false;
        };
        if host.parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        let port = if tail.is_empty() {
            None
        } else {
            let Some(port) = tail.strip_prefix(':') else {
                return false;
            };
            Some(port)
        };
        (host, port)
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        if !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
        {
            return false;
        }
        (host, port)
    };
    !host.is_empty()
        && port.is_none_or(|p| {
            !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok()
        })
        && (scheme == "https" || host == "127.0.0.1")
}

fn read_file(home: &Path, required: bool) -> Result<toml::Table, String> {
    let path = home.join(".config/song-release/config.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if !required && error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(toml::Table::new());
        }
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let table: toml::Table =
        toml::from_str(&text).map_err(|_| format!("{}: invalid TOML", path.display()))?;
    for (key, value) in &table {
        match key.as_str() {
            "fill" | "liaison" | "mayor" | "city" | "from" => {
                if !value.is_str() {
                    return Err(format!("{key} must be a string"));
                }
            }
            "endpoints" => {
                let endpoints = value
                    .as_table()
                    .ok_or_else(|| "endpoints must be a table".to_string())?;
                for key in endpoints.keys() {
                    if ![
                        "feed", "origin", "token", "auth", "api", "upload", "workings", "store",
                    ]
                    .contains(&key.as_str())
                    {
                        return Err(format!("unknown key endpoints.{key}"));
                    }
                }
            }
            _ => return Err(format!("unknown key {key}")),
        }
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const WHOLE: &str = "fill = 'black'\nliaison = 'liaison'\nmayor = 'mayor'\ncity = '/made-up/city'\nfrom = 'song-release'\n";

    fn write(home: &Path, text: &str) {
        let folder = home.join(".config/song-release");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("config.toml"), text).unwrap();
    }

    #[test]
    fn the_settings_are_read_whole() {
        let home = tempfile::tempdir().unwrap();
        write(home.path(), WHOLE);
        let settings = Settings::read(home.path()).unwrap();
        assert_eq!(settings.fill, "black");
        assert_eq!(settings.liaison, "liaison");
        assert_eq!(settings.mayor, "mayor");
        assert_eq!(settings.city, "/made-up/city");
        assert_eq!(settings.from, "song-release");
        let places = settings.places;
        assert_eq!(places.config, home.path().join(".config/song-release"));
        assert_eq!(places.state, home.path().join(".local/state/song-release"));
        assert_eq!(places.settings_file(), places.config.join("config.toml"));
        assert_eq!(places.grant_file(), places.config.join("grant.json"));
        assert_eq!(places.ledger(), places.state.join("ledger.json"));
        assert_eq!(places.lock(), places.state.join("lock"));
        assert_eq!(places.videos(), places.state.join("videos"));
        assert_eq!(places.take(), places.state.join("take"));
    }

    #[test]
    fn a_missing_file_and_a_missing_key_are_named() {
        let home = tempfile::tempdir().unwrap();
        let error = Settings::read(home.path()).unwrap_err();
        assert!(error.contains("config.toml"), "{error}");
        for key in ["fill", "liaison", "mayor", "city", "from"] {
            let missing = WHOLE
                .lines()
                .filter(|line| !line.starts_with(key))
                .collect::<Vec<_>>()
                .join("\n");
            write(home.path(), &missing);
            let error = Settings::read(home.path()).unwrap_err();
            assert!(error.contains(key), "{error}");
        }
        write(home.path(), "[endpoints]\nfeed = 'http://127.0.0.1/feed'\n");
        assert!(Places::read(home.path()).is_ok());
        assert!(Settings::read(home.path()).is_err());
    }

    #[test]
    fn a_key_it_does_not_know_is_refused() {
        let home = tempfile::tempdir().unwrap();
        for (extra, key) in [
            ("mystery = 'value'\n", "mystery"),
            (
                "[endpoints]\nmystery = 'https://example.invalid'\n",
                "mystery",
            ),
        ] {
            write(home.path(), &format!("{WHOLE}{extra}"));
            for error in [
                Settings::read(home.path()).unwrap_err(),
                Places::read(home.path()).unwrap_err(),
            ] {
                assert!(error.contains(key), "{error}");
            }
        }
    }

    #[test]
    fn a_fill_other_than_black_is_refused() {
        let home = tempfile::tempdir().unwrap();
        write(home.path(), &WHOLE.replace("'black'", "'white'"));
        let error = Settings::read(home.path()).unwrap_err();
        assert!(error.contains("fill") && error.contains("black"), "{error}");
    }

    #[test]
    fn an_address_in_the_clear_is_refused_unless_on_loopback() {
        let home = tempfile::tempdir().unwrap();
        for key in ["feed", "origin", "token", "auth", "api", "upload"] {
            for address in [
                "http://example.invalid/",
                "http://localhost/",
                "http://127.0.0.1.evil.invalid/",
                "http://127.0.0.1@evil.invalid/",
                "file:///tmp/made-up",
                "https://",
                "https:///path",
                "https://bad host/path",
            ] {
                write(
                    home.path(),
                    &format!("{WHOLE}[endpoints]\n{key} = '{address}'\n"),
                );
                assert!(
                    Settings::read(home.path()).is_err(),
                    "accepted {key}: {address}"
                );
                assert!(
                    Places::read(home.path()).is_err(),
                    "accepted {key}: {address}"
                );
            }
            for address in [
                "http://127.0.0.1:12345/path",
                "https://example.invalid/path",
            ] {
                write(
                    home.path(),
                    &format!("{WHOLE}[endpoints]\n{key} = '{address}'\n"),
                );
                assert!(
                    Settings::read(home.path()).is_ok(),
                    "refused {key}: {address}"
                );
                assert!(
                    Places::read(home.path()).is_ok(),
                    "refused {key}: {address}"
                );
            }
        }
    }

    #[test]
    fn the_workings_may_be_a_file_address_and_the_store_is_a_path() {
        let home = tempfile::tempdir().unwrap();
        for (store, expected) in [
            ("~/kept", home.path().join("kept")),
            ("/made-up/store", PathBuf::from("/made-up/store")),
            ("relative", PathBuf::from("relative")),
        ] {
            write(
                home.path(),
                &format!(
                    "{WHOLE}[endpoints]\nworkings = 'file:///made-up/workings'\nstore = '{store}'\n"
                ),
            );
            let settings = Settings::read(home.path()).unwrap();
            assert_eq!(settings.places.workings, "file:///made-up/workings");
            assert_eq!(settings.places.store, expected);
        }
        write(
            home.path(),
            &format!("{WHOLE}[endpoints]\nworkings = 'http://127.0.0.1/workings'\n"),
        );
        assert!(Settings::read(home.path()).is_err());
    }

    #[test]
    fn an_absent_endpoint_is_its_default() {
        let home = tempfile::tempdir().unwrap();
        write(
            home.path(),
            &format!("{WHOLE}[endpoints]\nfeed = 'http://127.0.0.1/feed'\n"),
        );
        let places = Settings::read(home.path()).unwrap().places;
        assert_eq!(places.feed, "http://127.0.0.1/feed");
        assert_eq!(places.origin, "https://escapewheel.org/");
        assert_eq!(places.token, "https://oauth2.googleapis.com/token");
        assert_eq!(places.auth, "https://accounts.google.com/o/oauth2/v2/auth");
        assert_eq!(places.api, "https://www.googleapis.com/youtube/v3");
        assert_eq!(
            places.upload,
            "https://www.googleapis.com/upload/youtube/v3/videos"
        );
        assert_eq!(
            places.workings,
            "https://github.com/pentaxis93/sigil-workings.git"
        );
        assert_eq!(places.store, home.path().join(".local/share/sigil-songs"));
    }

    #[test]
    fn the_places_are_the_defaults_where_there_is_no_file_and_the_files_endpoints_where_there_is() {
        let home = tempfile::tempdir().unwrap();
        let defaults = Places::read(home.path()).unwrap();
        assert_eq!(defaults.feed, "https://escapewheel.org/feed.xml");
        assert!(!defaults.config.exists());
        assert!(!defaults.state.exists());
        write(
            home.path(),
            "[endpoints]\nfeed = 'http://127.0.0.1:4567/feed'\nstore = '~/made-up-store'\n",
        );
        let places = Places::read(home.path()).unwrap();
        assert_eq!(places.feed, "http://127.0.0.1:4567/feed");
        assert_eq!(places.origin, defaults.origin);
        assert_eq!(places.store, home.path().join("made-up-store"));
    }

    #[test]
    fn malformed_settings_are_refused_without_copying_values_into_errors() {
        let home = tempfile::tempdir().unwrap();
        for (text, value) in [
            ("fill = ['made-up-unclosed'", "made-up-unclosed"),
            ("fill = ['made-up-fill']", "made-up-fill"),
            ("endpoints = 'made-up-value'", "made-up-value"),
            ("[endpoints]\ntoken = ['made-up-token']", "made-up-token"),
            (
                "[endpoints]\ntoken = 'https://made-up-secret host/'",
                "https://made-up-secret host/",
            ),
        ] {
            write(home.path(), text);
            for error in [
                Settings::read(home.path()).unwrap_err(),
                Places::read(home.path()).unwrap_err(),
            ] {
                assert!(!error.contains(value), "error disclosed the fixture value");
            }
        }
    }
}
