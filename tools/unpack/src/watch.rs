//! The watch, as the sitting's log records it, and Android's choice among a
//! resource's configurations for that watch.

use crate::arsc::Resource;

/// What the kept face's manifest records of the watch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watch {
    pub model: String,
    pub build: String,
    pub screen: String,
    pub hour_format: String,
    pub locale: String,
    /// The watch's configuration as `am get-config` gives it, without its
    /// mobile country and network codes.
    pub config: String,
}

impl Watch {
    /// Reads the watch from the sitting's log. The log's times and the
    /// watch's time zone stay in the log: the manifest records neither.
    pub fn from_log(log: &str) -> Watch {
        let mut w = Watch::default();
        for line in log.lines() {
            let (_, text) = line.split_once(' ').unwrap_or(("", line));
            let field = |prefix: &str| text.strip_prefix(prefix).map(str::to_string);
            if let Some(v) = field("model: ") {
                w.model = v;
            } else if let Some(v) = field("build: ") {
                w.build = v;
            } else if let Some(v) = field("screen: ") {
                w.screen = v;
            } else if let Some(v) = field("12/24-hour setting: ") {
                w.hour_format = v;
            } else if let Some(v) = field("locale: ") {
                w.locale = v;
            } else if let Some(v) = field("config: ") {
                w.config = v;
            }
        }
        w
    }

    pub fn device(&self) -> Device {
        Device::from_config(&self.config)
    }
}

/// The parts of the watch's configuration that choose among resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub language: String,
    pub region: String,
    pub round: bool,
    pub night: bool,
    pub density: u16,
    pub sdk: u16,
    pub smallest_width_dp: u16,
    pub width_dp: u16,
    pub height_dp: u16,
    /// The rest of the watch's configuration, each 0 when the configuration
    /// does not say, in ResTable_config's own codes: orientation, layout
    /// direction (screenLayout & 0xc0), size class (screenLayout & 0x0f),
    /// length (screenLayout & 0x30), colour gamut (colorMode & 0x03) and
    /// dynamic range (colorMode & 0x0c).
    pub orientation: u8,
    pub direction: u8,
    pub size: u8,
    pub long: u8,
    pub gamut: u8,
    pub range: u8,
}

impl Default for Device {
    fn default() -> Self {
        Device {
            language: String::new(),
            region: String::new(),
            round: true,
            night: false,
            density: 320,
            sdk: 10_000,
            smallest_width_dp: 10_000,
            width_dp: 10_000,
            height_dp: 10_000,
            orientation: 0,
            direction: 0,
            size: 0,
            long: 0,
            gamut: 0,
            range: 0,
        }
    }
}

fn dp(token: &str, prefix: &str) -> Option<u16> {
    token.strip_prefix(prefix)?.strip_suffix("dp")?.parse().ok()
}

impl Device {
    /// Reads a qualifier string such as
    /// `en-rUS-ldltr-sw227dp-w227dp-h227dp-small-notlong-round-port-watch-notnight-xhdpi-v37`.
    pub fn from_config(config: &str) -> Device {
        let mut d = Device::default();
        let tokens: Vec<&str> = config.split('-').collect();
        if let Some(first) = tokens.first()
            && first.len() >= 2
            && first.len() <= 3
            && first.chars().all(|c| c.is_ascii_lowercase())
        {
            d.language = first.to_string();
        }
        for t in &tokens {
            if let Some(r) = t.strip_prefix('r')
                && r.len() == 2
                && r.chars().all(|c| c.is_ascii_uppercase())
            {
                d.region = r.to_string();
            }
            match *t {
                "port" => d.orientation = 1,
                "land" => d.orientation = 2,
                "square" => d.orientation = 3,
                "ldltr" => d.direction = 0x40,
                "ldrtl" => d.direction = 0x80,
                "small" => d.size = 1,
                "normal" => d.size = 2,
                "large" => d.size = 3,
                "xlarge" => d.size = 4,
                "notlong" => d.long = 0x10,
                "long" => d.long = 0x20,
                "nowidecg" => d.gamut = 1,
                "widecg" => d.gamut = 2,
                "lowdr" => d.range = 0x04,
                "highdr" => d.range = 0x08,
                "round" => d.round = true,
                "notround" => d.round = false,
                "night" => d.night = true,
                "notnight" => d.night = false,
                "ldpi" => d.density = 120,
                "mdpi" => d.density = 160,
                "tvdpi" => d.density = 213,
                "hdpi" => d.density = 240,
                "xhdpi" => d.density = 320,
                "xxhdpi" => d.density = 480,
                "xxxhdpi" => d.density = 640,
                _ => {}
            }
            if let Some(n) = t.strip_suffix("dpi").and_then(|n| n.parse().ok()) {
                d.density = n;
            }
            if let Some(v) = t.strip_prefix('v').and_then(|n| n.parse().ok()) {
                d.sdk = v;
            }
            if let Some(v) = dp(t, "sw") {
                d.smallest_width_dp = v;
            } else if let Some(v) = dp(t, "w") {
                d.width_dp = v;
            } else if let Some(v) = dp(t, "h") {
                d.height_dp = v;
            }
        }
        d
    }

    fn fits(&self, r: &Resource) -> bool {
        let c = &r.config;
        if c.mcc != 0 || c.mnc != 0 || !c.unknown.is_empty() || !c.script.is_empty() {
            return false;
        }
        // A qualifier the configuration and the watch both state must agree;
        // a size class may be the watch's or smaller.
        let differs = |mine: u8, watch: u8| mine != 0 && watch != 0 && mine != watch;
        if differs(c.orientation, self.orientation)
            || differs(c.screen_layout & 0xc0, self.direction)
            || differs(c.screen_layout & 0x30, self.long)
            || differs(c.color_mode & 0x03, self.gamut)
            || differs(c.color_mode & 0x0c, self.range)
            || (c.screen_layout & 0x0f != 0 && self.size != 0 && c.screen_layout & 0x0f > self.size)
        {
            return false;
        }
        if !c.language.is_empty() && c.language != self.language {
            return false;
        }
        if !c.region.is_empty() && c.region != self.region {
            return false;
        }
        match c.screen_layout2 & 0x03 {
            1 if self.round => return false,
            2 if !self.round => return false,
            _ => {}
        }
        match c.ui_mode & 0x30 {
            0x10 if self.night => return false,
            0x20 if !self.night => return false,
            _ => {}
        }
        let ui = c.ui_mode & 0x0f;
        if ui != 0 && ui != 6 {
            return false;
        }
        c.sdk <= self.sdk
            && c.smallest_width_dp <= self.smallest_width_dp
            && c.width_dp <= self.width_dp
            && c.height_dp <= self.height_dp
    }

    /// The density's rank: the exact density first, then anydpi, then nodpi,
    /// then the nearest higher density, then the nearest lower. A
    /// configuration with no density counts as mdpi (160).
    fn density_rank(&self, density: u16) -> i64 {
        let device = self.density as i64;
        match density {
            0xfffe => 3_000_000,
            0xffff => 2_500_000,
            d => {
                let d = if d == 0 { 160 } else { d as i64 };
                if d == device {
                    4_000_000
                } else if d > device {
                    2_000_000 - (d - device)
                } else {
                    1_000_000 - (device - d)
                }
            }
        }
    }

    /// Android's choice among one resource's configurations, simplified to
    /// the qualifiers a watch face uses: those that contradict the watch are
    /// dropped, and of the rest the most specific wins, in Android's order of
    /// qualifiers, with density ranked as `density_rank` says.
    #[allow(clippy::type_complexity)]
    fn key(
        &self,
        r: &Resource,
    ) -> (
        bool,
        bool,
        u16,
        u16,
        u16,
        bool,
        bool,
        bool,
        bool,
        bool,
        i64,
        u16,
    ) {
        let c = &r.config;
        (
            !c.language.is_empty(),
            !c.region.is_empty(),
            c.smallest_width_dp,
            c.width_dp,
            c.height_dp,
            c.screen_layout & 0x0f != 0 || c.screen_layout & 0x30 != 0,
            c.screen_layout2 & 0x03 != 0,
            c.color_mode != 0 || c.orientation != 0,
            c.ui_mode & 0x0f != 0,
            c.ui_mode & 0x30 != 0,
            self.density_rank(c.density),
            c.sdk,
        )
    }

    pub fn select<'a>(&self, candidates: &[&'a Resource]) -> Option<&'a Resource> {
        self.choose(candidates).0
    }

    /// The choice, and whether another configuration ranked the same, which
    /// the manifest records, since the choice between them is then only by
    /// the order of their qualifiers.
    pub fn choose<'a>(&self, candidates: &[&'a Resource]) -> (Option<&'a Resource>, bool) {
        let fitting: Vec<&Resource> = candidates
            .iter()
            .copied()
            .filter(|r| self.fits(r))
            .collect();
        let chosen = fitting.iter().copied().max_by(|a, b| {
            self.key(a)
                .cmp(&self.key(b))
                .then_with(|| b.config.qualifier().cmp(&a.config.qualifier()))
        });
        let tied = chosen.is_some_and(|c| {
            fitting
                .iter()
                .filter(|r| self.key(r) == self.key(c))
                .count()
                > 1
        });
        (chosen, tied)
    }
}

#[cfg(test)]
mod tests {
    use super::{Device, Watch};

    #[test]
    fn the_log_gives_the_watch() {
        let log = "2026-11-25T01:00:00Z model: Pixel Watch 5\n\
                   2026-11-25T01:00:01Z time zone: Asia/Tokyo\n\
                   2026-11-25T01:00:01Z config: en-rUS-round-watch-notnight-xhdpi-v37\n\
                   2026-11-25T01:00:09Z Salt & Void copied: sha256 abc123\n";
        let w = Watch::from_log(log);
        assert_eq!(w.model, "Pixel Watch 5");
        assert_eq!(
            w,
            Watch {
                model: "Pixel Watch 5".into(),
                config: "en-rUS-round-watch-notnight-xhdpi-v37".into(),
                ..Watch::default()
            }
        );
        let d = w.device();
        assert_eq!((d.language.as_str(), d.region.as_str()), ("en", "US"));
        assert!(d.round && !d.night);
        assert_eq!((d.density, d.sdk), (320, 37));
    }

    #[test]
    fn a_configuration_that_contradicts_the_watch_is_dropped() {
        use crate::arsc::{Resource, Value};
        use crate::config::Config;
        let res = |config: Config| Resource {
            kind: "drawable".into(),
            name: "seal".into(),
            config,
            id: 0,
            value: Value::Int(0),
        };
        let land = res(Config {
            orientation: 2,
            ..Config::default()
        });
        let rtl = res(Config {
            screen_layout: 0x80,
            ..Config::default()
        });
        let xlarge = res(Config {
            screen_layout: 0x04,
            ..Config::default()
        });
        let plain = res(Config::default());
        let d = Device::from_config("en-rUS-ldltr-small-round-port-watch-xhdpi-v37");
        assert_eq!(d.select(&[&land, &rtl, &xlarge, &plain]), Some(&plain));
        let (_, tied) = d.choose(&[&plain, &plain]);
        assert!(tied);
    }

    #[test]
    fn an_unlisted_density_is_read() {
        assert_eq!(Device::from_config("round-280dpi-v37").density, 280);
    }
}
