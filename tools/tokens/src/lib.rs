//! Design tokens in the W3C Design Tokens Community Group format (the subset
//! a small design system uses), compiled to CSS custom properties, with a
//! contrast check. It knows nothing of any site: a file of tokens goes in,
//! CSS and findings come out.
//!
//! A token is an object holding `$value`; any other object is a group. A
//! group's `$type` passes to the tokens beneath it. The types read are
//! `color`, `dimension`, `duration`, `fontFamily`, `fontWeight` and `number`.
//! A value written `{group.token}` is an alias, written to CSS as `var()` of
//! that token, so a theme that overrides the token overrides the alias too.
//! An alias names a token of its own file, and no chain of aliases may lead
//! back to where it began.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Map, Value};

/// A token's value, resolved to what CSS is given.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// A colour, as `#rrggbb` in lowercase.
    Color(String),
    /// Any other value, as CSS text.
    Text(String),
    /// An alias of another token, by its dotted path.
    Alias(String),
}

/// Every token of a file, by its dotted path (`color.ink`).
pub type Tokens = BTreeMap<String, Token>;

/// Reads a tokens file's JSON text.
///
/// # Errors
///
/// Each problem found, one line each, naming the token's path.
pub fn parse(text: &str) -> Result<Tokens, Vec<String>> {
    let root: Value = serde_json::from_str(text).map_err(|e| vec![format!("not JSON: {e}")])?;
    let Value::Object(root) = root else {
        return Err(vec!["the file is not a JSON object".to_owned()]);
    };
    let mut tokens = Tokens::new();
    let mut problems = Vec::new();
    walk(&root, "", None, &mut tokens, &mut problems);
    for (path, token) in &tokens {
        if let Token::Alias(target) = token
            && !tokens.contains_key(target)
        {
            problems.push(format!("{path}: alias of {{{target}}}, which no token is"));
        }
    }
    for path in tokens.keys() {
        if loops(path, &tokens) {
            problems.push(format!("{path}: its aliases lead back to it"));
        }
    }
    if problems.is_empty() {
        Ok(tokens)
    } else {
        Err(problems)
    }
}

/// Whether following `path`'s aliases comes back to it. CSS treats such a
/// cycle of `var()`s as invalid at computed-value time, so every property in
/// it would silently fall back.
fn loops(path: &str, tokens: &Tokens) -> bool {
    let mut at = path;
    for _ in 0..tokens.len() {
        match tokens.get(at) {
            Some(Token::Alias(target)) if target == path => return true,
            Some(Token::Alias(target)) => at = target,
            _ => return false,
        }
    }
    false
}

fn walk(
    group: &Map<String, Value>,
    prefix: &str,
    inherited: Option<&str>,
    tokens: &mut Tokens,
    problems: &mut Vec<String>,
) {
    let kind = group.get("$type").and_then(Value::as_str).or(inherited);
    for (name, value) in group {
        if name.starts_with('$') {
            continue;
        }
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}.{name}")
        };
        if !valid_name(name) {
            problems.push(format!(
                "{path}: a name must be lowercase letters, digits and hyphens"
            ));
            continue;
        }
        let Value::Object(object) = value else {
            problems.push(format!("{path}: neither a token nor a group"));
            continue;
        };
        if let Some(raw) = object.get("$value") {
            let kind = object.get("$type").and_then(Value::as_str).or(kind);
            match token(raw, kind) {
                Ok(token) => {
                    tokens.insert(path, token);
                }
                Err(why) => problems.push(format!("{path}: {why}")),
            }
        } else {
            walk(object, &path, kind, tokens, problems);
        }
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn token(raw: &Value, kind: Option<&str>) -> Result<Token, String> {
    if let Some(text) = raw.as_str()
        && let Some(target) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}'))
    {
        return Ok(Token::Alias(target.to_owned()));
    }
    match kind {
        Some("color") => color(raw).map(Token::Color),
        Some("dimension") => measure(raw, &["px", "rem"]).map(Token::Text),
        Some("duration") => measure(raw, &["ms", "s"]).map(Token::Text),
        Some("fontFamily") => family(raw).map(Token::Text),
        Some("fontWeight" | "number") => raw
            .as_f64()
            .map(|n| Token::Text(number(n)))
            .ok_or_else(|| "a number is expected".to_owned()),
        Some(other) => Err(format!("the type {other} is not one this compiler reads")),
        None => Err("no $type, on the token or a group above it".to_owned()),
    }
}

fn color(raw: &Value) -> Result<String, String> {
    let hex = match raw {
        Value::String(text) => text.as_str(),
        Value::Object(object) => {
            if object.get("colorSpace").and_then(Value::as_str) != Some("srgb") {
                return Err("a colour's colorSpace must be srgb".to_owned());
            }
            object
                .get("hex")
                .and_then(Value::as_str)
                .ok_or("a colour needs its hex")?
        }
        _ => return Err("a colour is an object or a hex string".to_owned()),
    };
    let digits = hex.strip_prefix('#').unwrap_or("");
    if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(format!("#{}", digits.to_ascii_lowercase()))
    } else {
        Err(format!("{hex} is not a colour of the form #rrggbb"))
    }
}

fn measure(raw: &Value, units: &[&str]) -> Result<String, String> {
    let value = raw.get("value").and_then(Value::as_f64);
    let unit = raw.get("unit").and_then(Value::as_str);
    match (value, unit) {
        (Some(value), Some(unit)) if units.contains(&unit) => {
            Ok(format!("{}{unit}", number(value)))
        }
        _ => Err(format!(
            "a value and a unit ({}) are expected",
            units.join(" or ")
        )),
    }
}

fn family(raw: &Value) -> Result<String, String> {
    let names: Vec<&str> = match raw {
        Value::String(name) => vec![name.as_str()],
        Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if names.is_empty() || names.iter().any(|n| n.contains('"')) {
        return Err("a font family is a name or a list of names".to_owned());
    }
    let generic = ["serif", "sans-serif", "monospace", "system-ui"];
    Ok(names
        .iter()
        .map(|n| {
            if generic.contains(n) {
                (*n).to_owned()
            } else {
                format!("\"{n}\"")
            }
        })
        .collect::<Vec<_>>()
        .join(", "))
}

fn number(n: f64) -> String {
    let text = format!("{n}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

/// The CSS custom property a token's path names: `color.ink` is `--color-ink`.
#[must_use]
pub fn property(path: &str) -> String {
    format!("--{}", path.replace('.', "-"))
}

fn declarations(tokens: &Tokens, indent: &str) -> String {
    let mut out = String::new();
    for (path, token) in tokens {
        let value = match token {
            Token::Color(text) | Token::Text(text) => text.clone(),
            Token::Alias(target) => format!("var({})", property(target)),
        };
        let _ = writeln!(out, "{indent}{}: {value};", property(path));
    }
    out
}

/// Each theme's tokens beside the base: a name, the media query it applies
/// under, and the tokens it overrides.
pub struct Theme<'a> {
    /// The theme's name, for messages.
    pub name: &'a str,
    /// The media query, as `(prefers-color-scheme: dark)`.
    pub media: &'a str,
    /// The tokens the theme overrides.
    pub tokens: &'a Tokens,
}

/// The base tokens and each theme as CSS.
///
/// # Errors
///
/// A theme that overrides a token the base does not have, or changes a
/// token's kind.
pub fn css(base: &Tokens, themes: &[Theme]) -> Result<String, Vec<String>> {
    let mut problems = Vec::new();
    for theme in themes {
        for (path, token) in theme.tokens {
            match base.get(path) {
                None => problems.push(format!("{}: {path} is not a token of the base", theme.name)),
                Some(Token::Color(_)) if !matches!(token, Token::Color(_) | Token::Alias(_)) => {
                    problems.push(format!("{}: {path} must stay a colour", theme.name));
                }
                Some(_) => {}
            }
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut out =
        String::from("/* Written by tools/tokens from design/. Do not edit. */\n:root {\n");
    out.push_str(&declarations(base, "  "));
    out.push_str("}\n");
    for theme in themes {
        let _ = write!(out, "@media {} {{\n  :root {{\n", theme.media);
        out.push_str(&declarations(theme.tokens, "    "));
        out.push_str("  }\n}\n");
        let _ = writeln!(out, ".theme-{} {{", theme.name);
        out.push_str(&declarations(theme.tokens, "  "));
        out.push_str("}\n");
    }
    Ok(out)
}

/// A colour token's `#rrggbb`, following aliases, with `theme` over `base`.
///
/// `parse` refuses a cycle within either file, and a theme's aliases name
/// only its own tokens, so a chain visits each token at most once.
fn resolve<'a>(path: &str, base: &'a Tokens, theme: Option<&'a Tokens>) -> Option<&'a str> {
    let mut path = path.to_owned();
    for _ in 0..=base.len() + theme.map_or(0, BTreeMap::len) {
        let token = theme
            .and_then(|t| t.get(&path))
            .or_else(|| base.get(&path))?;
        match token {
            Token::Color(hex) => return Some(hex),
            Token::Alias(target) => path.clone_from(target),
            Token::Text(_) => return None,
        }
    }
    None
}

/// WCAG 2.x relative luminance of `#rrggbb`.
fn luminance(hex: &str) -> f64 {
    let channel = |i: usize| {
        let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

/// WCAG 2.x contrast ratio of two `#rrggbb` colours, from 1 to 21.
#[must_use]
pub fn ratio(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// One pair the contrast check reads: an ink on a ground, and its minimum.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    /// The ink's token path.
    pub ink: String,
    /// The ground's token path.
    pub ground: String,
    /// The least ratio allowed: 4.5 for text, 3 for large text and marks.
    pub minimum: f64,
    /// The one theme the pair holds in, by name; none when it holds in the
    /// base and in every theme.
    pub theme: Option<String>,
}

/// Reads a pairs file: `{"pairs": [{"ink": …, "ground": …, "minimum": 4.5}]}`,
/// each pair with an optional `"theme": "<name>"`.
///
/// # Errors
///
/// Why the file cannot be read as pairs.
pub fn parse_pairs(text: &str) -> Result<Vec<Pair>, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    let list = root
        .get("pairs")
        .and_then(Value::as_array)
        .ok_or("the file has no pairs list")?;
    list.iter()
        .enumerate()
        .map(|(i, p)| {
            let field = |k: &str| p.get(k).and_then(Value::as_str).map(str::to_owned);
            let theme = match p.get("theme") {
                None => None,
                Some(Value::String(name)) => Some(name.clone()),
                Some(_) => return Err(format!("pair {}: a theme is a name, a string", i + 1)),
            };
            match (
                field("ink"),
                field("ground"),
                p.get("minimum").and_then(Value::as_f64),
            ) {
                (Some(ink), Some(ground), Some(minimum)) => Ok(Pair {
                    ink,
                    ground,
                    minimum,
                    theme,
                }),
                _ => Err(format!(
                    "pair {}: an ink, a ground and a minimum are needed",
                    i + 1
                )),
            }
        })
        .collect()
}

/// Every pair, in the base and in each theme, that falls short of its
/// minimum or names no colour. A pair with a theme is read in that theme
/// alone, and is refused where the check was given no theme of that name.
#[must_use]
pub fn contrast(base: &Tokens, themes: &[Theme], pairs: &[Pair]) -> Vec<String> {
    let mut findings = Vec::new();
    for (i, pair) in pairs.iter().enumerate() {
        if let Some(name) = &pair.theme
            && !themes.iter().any(|t| t.name == name)
        {
            findings.push(format!(
                "pair {}: theme {name} is not a theme of this check",
                i + 1
            ));
        }
    }
    let mut each = vec![("base", None)];
    each.extend(themes.iter().map(|t| (t.name, Some(t.tokens))));
    for (name, theme) in each {
        let held = |pair: &&Pair| match (&pair.theme, theme) {
            (None, _) => true,
            (Some(only), Some(_)) => only == name,
            (Some(_), None) => false,
        };
        for pair in pairs.iter().filter(held) {
            let ink = resolve(&pair.ink, base, theme);
            let ground = resolve(&pair.ground, base, theme);
            match (ink, ground) {
                (Some(ink), Some(ground)) => {
                    let r = ratio(ink, ground);
                    if r < pair.minimum {
                        findings.push(format!(
                            "{name}: {} on {} is {r:.2}:1, below {}:1",
                            pair.ink,
                            pair.ground,
                            number(pair.minimum)
                        ));
                    }
                }
                _ => findings.push(format!(
                    "{name}: {} on {} does not name two colours",
                    pair.ink, pair.ground
                )),
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = r##"{
      "color": {
        "$type": "color",
        "ground": {"$value": {"colorSpace": "srgb", "components": [0.96, 0.95, 0.92], "hex": "#F4F1EA"}},
        "ink": {"$value": "#1c1d1f"},
        "link": {"$value": "{color.ink}"}
      },
      "space": {"$type": "dimension", "1": {"$value": {"value": 4, "unit": "px"}}},
      "tempo": {"beat": {"$type": "duration", "$value": {"value": 167, "unit": "ms"}}},
      "font": {
        "text": {"$type": "fontFamily", "$value": ["Source Serif 4", "serif"]},
        "weight": {"$type": "fontWeight", "$value": 600}
      },
      "geometry": {"minutes": {"$type": "number", "$value": 60}}
    }"##;

    #[test]
    fn reads_every_type_and_alias() {
        let t = parse(BASE).unwrap();
        assert_eq!(t["color.ground"], Token::Color("#f4f1ea".into()));
        assert_eq!(t["color.ink"], Token::Color("#1c1d1f".into()));
        assert_eq!(t["color.link"], Token::Alias("color.ink".into()));
        assert_eq!(t["space.1"], Token::Text("4px".into()));
        assert_eq!(t["tempo.beat"], Token::Text("167ms".into()));
        assert_eq!(
            t["font.text"],
            Token::Text("\"Source Serif 4\", serif".into())
        );
        assert_eq!(t["font.weight"], Token::Text("600".into()));
        assert_eq!(t["geometry.minutes"], Token::Text("60".into()));
    }

    #[test]
    fn names_each_problem() {
        let bad = r##"{
          "color": {"$type": "color", "a": {"$value": "red"}, "B": {"$value": "#000000"}},
          "space": {"x": {"$value": {"value": 4, "unit": "px"}}},
          "odd": {"$type": "shadow", "y": {"$value": 1}},
          "alias": {"$type": "color", "z": {"$value": "{color.none}"}},
          "loop": {"$type": "color", "a": {"$value": "{loop.b}"}, "b": {"$value": "{loop.a}"}},
          "loose": 3
        }"##;
        let mut problems = parse(bad).unwrap_err();
        problems.sort();
        assert_eq!(
            problems,
            [
                "alias.z: alias of {color.none}, which no token is",
                "color.B: a name must be lowercase letters, digits and hyphens",
                "color.a: red is not a colour of the form #rrggbb",
                "loop.a: its aliases lead back to it",
                "loop.b: its aliases lead back to it",
                "loose: neither a token nor a group",
                "odd.y: the type shadow is not one this compiler reads",
                "space.x: no $type, on the token or a group above it",
            ]
        );
    }

    #[test]
    fn writes_the_base_and_a_theme() {
        let base = parse(BASE).unwrap();
        let dark =
            parse(r##"{"color": {"$type": "color", "ground": {"$value": "#0e0f11"}}}"##).unwrap();
        let out = css(
            &base,
            &[Theme {
                name: "dark",
                media: "(prefers-color-scheme: dark)",
                tokens: &dark,
            }],
        )
        .unwrap();
        assert!(out.contains("  --color-ground: #f4f1ea;\n"));
        assert!(out.contains("  --color-link: var(--color-ink);\n"));
        assert!(out.contains("  --space-1: 4px;\n"));
        assert!(out.contains(
            "@media (prefers-color-scheme: dark) {\n  :root {\n    --color-ground: #0e0f11;\n  }\n}\n"
        ));
    }

    #[test]
    fn a_theme_overrides_only_what_the_base_has() {
        let base = parse(BASE).unwrap();
        let theme = parse(
            r##"{"color": {"$type": "color", "extra": {"$value": "#000000"}},
                              "space": {"1": {"$type": "color", "$value": "#000000"}}}"##,
        )
        .unwrap();
        let err = css(
            &base,
            &[Theme {
                name: "dark",
                media: "(x)",
                tokens: &theme,
            }],
        )
        .unwrap_err();
        assert_eq!(err, ["dark: color.extra is not a token of the base"]);
        let theme = parse(r##"{"color": {"ink": {"$type": "number", "$value": 1}}}"##).unwrap();
        let err = css(
            &base,
            &[Theme {
                name: "dark",
                media: "(x)",
                tokens: &theme,
            }],
        )
        .unwrap_err();
        assert_eq!(err, ["dark: color.ink must stay a colour"]);
    }

    #[test]
    fn ratio_matches_wcag() {
        assert!((ratio("#000000", "#ffffff") - 21.0).abs() < 1e-9);
        assert!((ratio("#777777", "#ffffff") - 4.48).abs() < 0.01);
    }

    #[test]
    fn contrast_reads_each_theme_and_follows_aliases() {
        let base = parse(BASE).unwrap();
        let dark =
            parse(r##"{"color": {"$type": "color", "ground": {"$value": "#222222"}}}"##).unwrap();
        let pairs = parse_pairs(
            r#"{"pairs": [{"ink": "color.link", "ground": "color.ground", "minimum": 4.5},
                          {"ink": "space.1", "ground": "color.ground", "minimum": 3}]}"#,
        )
        .unwrap();
        let found = contrast(
            &base,
            &[Theme {
                name: "dark",
                media: "(x)",
                tokens: &dark,
            }],
            &pairs,
        );
        assert_eq!(
            found,
            [
                "base: space.1 on color.ground does not name two colours",
                "dark: color.link on color.ground is 1.06:1, below 4.5:1",
                "dark: space.1 on color.ground does not name two colours",
            ]
        );
    }

    #[test]
    fn pairs_need_every_field() {
        assert_eq!(
            parse_pairs(r#"{"pairs": [{"ink": "a", "ground": "b"}]}"#).unwrap_err(),
            "pair 1: an ink, a ground and a minimum are needed"
        );
    }

    #[test]
    fn a_theme_is_also_written_under_its_class() {
        let base = parse(BASE).unwrap();
        let dark =
            parse(r##"{"color": {"$type": "color", "ground": {"$value": "#0e0f11"}}}"##).unwrap();
        let out = css(
            &base,
            &[Theme {
                name: "dark",
                media: "(prefers-color-scheme: dark)",
                tokens: &dark,
            }],
        )
        .unwrap();
        assert!(
            out.ends_with(
                "@media (prefers-color-scheme: dark) {\n  :root {\n    --color-ground: #0e0f11;\n  }\n}\n.theme-dark {\n  --color-ground: #0e0f11;\n}\n"
            ),
            "{out}"
        );
    }

    /// A base whose ink is lost on its ground, and a dark theme where it reads.
    fn lost_in_the_base() -> (Tokens, Tokens) {
        let base = parse(
            r##"{"color": {"$type": "color",
                "ground": {"$value": "#777777"}, "ink": {"$value": "#7a7a7a"}}}"##,
        )
        .unwrap();
        let dark = parse(
            r##"{"color": {"$type": "color",
                "ground": {"$value": "#000000"}, "ink": {"$value": "#ffffff"}}}"##,
        )
        .unwrap();
        (base, dark)
    }

    #[test]
    fn a_pair_with_no_theme_holds_in_the_base_and_each_theme() {
        let (base, dark) = lost_in_the_base();
        let pairs = parse_pairs(
            r#"{"pairs": [{"ink": "color.ink", "ground": "color.ground", "minimum": 4.5}]}"#,
        )
        .unwrap();
        let themes = [Theme {
            name: "dark",
            media: "(x)",
            tokens: &dark,
        }];
        let found = contrast(&base, &themes, &pairs);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("base: color.ink on color.ground is "));
    }

    #[test]
    fn a_pair_with_a_theme_is_checked_in_that_theme_alone() {
        let (base, dark) = lost_in_the_base();
        let pairs = parse_pairs(
            r#"{"pairs": [{"ink": "color.ink", "ground": "color.ground", "minimum": 4.5, "theme": "dark"}]}"#,
        )
        .unwrap();
        let themes = [Theme {
            name: "dark",
            media: "(x)",
            tokens: &dark,
        }];
        assert_eq!(contrast(&base, &themes, &pairs), Vec::<String>::new());
        // The theme's own shortfall is still found there.
        let dim =
            parse(r##"{"color": {"$type": "color", "ink": {"$value": "#777777"}}}"##).unwrap();
        let themes = [Theme {
            name: "dark",
            media: "(x)",
            tokens: &dim,
        }];
        let found = contrast(&base, &themes, &pairs);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("dark: color.ink on color.ground is "));
    }

    #[test]
    fn a_pair_names_a_theme_the_check_was_given() {
        let (base, dark) = lost_in_the_base();
        let pairs = parse_pairs(
            r#"{"pairs": [{"ink": "color.ink", "ground": "color.ground", "minimum": 4.5, "theme": "dark"},
                          {"ink": "color.ink", "ground": "color.ground", "minimum": 4.5, "theme": "night"}]}"#,
        )
        .unwrap();
        let themes = [Theme {
            name: "dark",
            media: "(x)",
            tokens: &dark,
        }];
        assert_eq!(
            contrast(&base, &themes, &pairs),
            ["pair 2: theme night is not a theme of this check"]
        );
    }

    #[test]
    fn a_pairs_theme_is_a_string_or_absent() {
        assert_eq!(
            parse_pairs(r#"{"pairs": [{"ink": "a", "ground": "b", "minimum": 3, "theme": 7}]}"#)
                .unwrap_err(),
            "pair 1: a theme is a name, a string"
        );
    }
}
