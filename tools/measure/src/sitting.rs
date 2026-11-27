//! The sitting's stamps, events and the kept face's manifest, as the
//! measures read them.

use std::collections::BTreeMap;

use crate::render::Settings;

/// A reading of the watch's clock in ms: nanoseconds (`date +%s%N`),
/// seconds with a fraction (`$EPOCHREALTIME`) or whole seconds.
pub fn clock_ms(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.contains('.') {
        return s.parse::<f64>().ok().map(|v| v * 1000.0);
    }
    let v: f64 = s.parse().ok()?;
    Some(if s.len() >= 16 { v / 1e6 } else { v * 1000.0 })
}

/// True when a reading is in whole seconds only.
fn whole_seconds(s: &str) -> bool {
    let s = s.trim();
    !s.contains('.') && s.len() < 16
}

/// Each still's bracket: its name, and the watch's clock before and after.
/// A reading in whole seconds stands for the whole of its second, so the
/// bracket runs to that second's end.
pub fn stamps(text: &str) -> Vec<(String, f64, f64)> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.split_whitespace();
            let name = p.next()?.to_string();
            let before = clock_ms(p.next()?)?;
            let raw_after = p.next()?;
            let mut after = clock_ms(raw_after)?;
            if whole_seconds(raw_after) {
                after += 999.0;
            }
            Some((name, before, after))
        })
        .collect()
}

/// The sitting's events (record-launch, sleep-before and the rest), each at
/// its first reading.
pub fn events(text: &str) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for l in text.lines() {
        let mut p = l.split_whitespace();
        if let (Some(name), Some(t)) = (p.next(), p.next().and_then(clock_ms)) {
            out.entry(name.to_string()).or_insert(t);
        }
    }
    out
}

/// The watch's 12/24-hour setting and locale, from the kept face's manifest,
/// and its time zone from the sitting's log, which stays with the sitting:
/// the manifest does not record it. With no zone in the log, UTC.
pub fn settings(manifest: &str, log: &str) -> Result<Settings, String> {
    let tz = log
        .lines()
        .find_map(|l| {
            l.split_once(" time zone: ")
                .map(|(_, z)| z.trim().to_string())
        })
        .filter(|z| !z.is_empty())
        .unwrap_or_else(|| "Etc/UTC".to_string());
    let doc: toml::Table = manifest
        .parse()
        .map_err(|e: toml::de::Error| format!("manifest.toml: {e}"))?;
    let w = doc
        .get("watch")
        .and_then(|v| v.as_table())
        .ok_or("manifest.toml has no [watch]")?;
    let get = |k: &str| w.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let person = doc.get("person").and_then(|v| v.as_table());
    let json = |k: &str| {
        person
            .and_then(|p| p.get(k))
            .and_then(|v| serde_json::to_value(v).ok())
            .unwrap_or(serde_json::Value::Null)
    };
    let atd = person
        .and_then(|p| p.get("ambient_transition_ms"))
        .and_then(|v| v.as_integer())
        .filter(|&v| v >= 0);
    Ok(Settings {
        tz,
        h24: if get("hour_format") == "12" { 0 } else { 1 },
        locale: get("locale"),
        config: json("configuration"),
        data: json("sample_data"),
        atd,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_clock_forms_are_read() {
        assert!((clock_ms("1795566849123456789").unwrap() - 1_795_566_849_123.457).abs() < 0.01);
        assert_eq!(clock_ms("1795566849.250000"), Some(1_795_566_849_250.0));
        assert_eq!(clock_ms("1795566849"), Some(1_795_566_849_000.0));
    }

    #[test]
    fn stamps_events_and_settings() {
        let s = stamps("interactive-01 1795566849000000000 1795566849100000000\nbad line\n");
        assert_eq!(
            s,
            [(
                "interactive-01".to_string(),
                1_795_566_849_000.0,
                1_795_566_849_100.0
            )]
        );
        let e = events("record-launch 1795566849000000000\nsleep-before 1795566999000000000\n");
        assert_eq!(e["sleep-before"], 1_795_566_999_000.0);
        let m = "[watch]\nhour_format = \"12\"\nlocale = \"en-US\"\n\n\
                 [person]\nambient_transition_ms = 750\n\n[person.configuration]\ntheme = \"ember\"\n\n\
                 [person.sample_data]\nBATTERY_PERCENT = 75\n";
        assert_eq!(
            settings(m, "").unwrap(),
            Settings {
                tz: "Etc/UTC".into(),
                h24: 0,
                locale: "en-US".into(),
                config: serde_json::json!({"theme": "ember"}),
                data: serde_json::json!({"BATTERY_PERCENT": 75}),
                atd: Some(750),
            }
        );
        let log = "2026-11-25T01:00:00Z model: Pixel Watch 5\n2026-11-25T01:00:01Z time zone: Asia/Tokyo\n";
        assert_eq!(settings(m, log).unwrap().tz, "Asia/Tokyo");
        let whole = stamps("still 1795566849 1795566849\n");
        assert_eq!(whole[0].1, 1_795_566_849_000.0);
        assert_eq!(whole[0].2, 1_795_566_849_999.0);
    }
}
