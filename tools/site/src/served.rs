//! What the site serves of a face's images and fonts: the same pictures and
//! the same letters in fewer bytes. The kept face under `faces/` is never
//! changed; only the copy the render writes is.
//!
//! An image is recompressed losslessly, and is served so only when the
//! recompressed one is smaller and decodes to the very same pixels.
//!
//! A font keeps only the outlines of the glyphs its face can show. The
//! strings a face sets in a font are found from its XML ([`texts`]): every
//! value of every data source its texts name, set into their templates as
//! wff_web sets them. Each string is shaped with HarfBuzz's rules, in
//! English as the site's pages are, with and without ligatures, whole, a
//! word at a time and a letter at a time, as wff_web may set it; the glyphs
//! these take, with the glyphs those are built of, keep their outlines.
//! Every other glyph keeps its place and its metrics but no outline, so that
//! every glyph number, advance, kerning pair and substitution stays as it
//! was. The glyphs' names are dropped. Then every string is shaped again in
//! the font as served, and the render fails unless each takes the same
//! glyphs at the same places with the same outlines. The face module's test
//! draws each served face beside its kept one in the browser.
//!
//! A text whose strings cannot all be known fails the render, so that no
//! face is served a font that might lack a letter it shows: one naming a
//! data source the table in [`values`] does not hold, or that the face's
//! sample data sets; a template with a format other than `%s` and `%d`, or
//! whose pattern wff_web would read as an expression or a string's name; a
//! text in a time, a clock or a complication; any text where the face holds
//! a `Localization`. A font that draws in color is refused too.

use std::collections::{BTreeMap, BTreeSet};

/// What of a face, beside its XML, can change the strings its texts set.
pub struct Face<'a> {
    /// The fonts it carries, by the family its texts name them by.
    pub families: &'a BTreeSet<&'a str>,
    /// The names of its strings, any of which a template's pattern may name.
    pub strings: &'a BTreeSet<String>,
    /// The data sources its manifest's sample data sets, which wff_web sets
    /// over its own.
    pub sample: &'a BTreeSet<String>,
}

/// Each of the fonts a face carries that its texts are set in, with every
/// string the face can set in it. A family the face does not carry, as the
/// watch's own, is not asked about.
///
/// # Errors
///
/// The XML does not parse, or the strings of a text set in a font the face
/// carries cannot all be known.
pub fn texts(xml: &str, face: &Face) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let localized = doc.descendants().any(|n| n.has_tag_name("Localization"));
    for font in doc.descendants().filter(|n| {
        n.has_tag_name("Font")
            && n.attribute("family")
                .is_some_and(|f| face.families.contains(f))
    }) {
        let family = font.attribute("family").unwrap_or_default();
        // A localization sets the names of the days and months in another
        // language, and its numbers in another calendar.
        if localized {
            return Err(format!(
                "the font {family} is set in a face with a Localization, whose strings this site cannot know"
            ));
        }
        // A font inside a time or a complication sets what those produce,
        // which no template here names.
        if let Some(outer) = font.ancestors().find(|a| {
            [
                "TimeText",
                "DigitalClock",
                "ComplicationSlot",
                "Complication",
            ]
            .contains(&a.tag_name().name())
        }) {
            return Err(format!(
                "the font {family} is set inside {}, whose strings this site cannot know",
                outer.tag_name().name()
            ));
        }
        let strings = runs(font, face, &|s: &str| s.to_owned())
            .map_err(|e| format!("the font {family}: {e}"))?;
        out.entry(family.to_owned()).or_default().extend(strings);
    }
    Ok(out)
}

/// The most strings one text may set; more means a text this site cannot
/// check in reasonable time.
const MOST: usize = 100_000;

/// Every string the children of `node` can set, as wff_web gathers a text's
/// runs, each passed through `case`.
fn runs(
    node: roxmltree::Node,
    face: &Face,
    case: &dyn Fn(&str) -> String,
) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    for child in node.children() {
        if child.is_text() {
            let text = untrimmed(child.text().unwrap_or_default());
            if !text.is_empty() {
                for s in bracketed(&text, face)? {
                    out.insert(case(&s));
                }
            }
            continue;
        }
        if !child.is_element() {
            continue;
        }
        match child.tag_name().name() {
            "Template" => {
                for s in template(child, face)? {
                    out.insert(case(&s));
                }
            }
            "Upper" => out.extend(runs(child, face, &|s: &str| case(&s.to_uppercase()))?),
            "Lower" => out.extend(runs(child, face, &|s: &str| case(&s.to_lowercase()))?),
            // What wff_web passes by, or draws around the letters.
            "Transform" | "Variant" | "Reference" | "Parameter" => {}
            "Font" | "Underline" | "StrikeThrough" | "Outline" | "Shadow" | "OutGlow" | "Glow" => {
                out.extend(runs(child, face, case)?)
            }
            other => {
                return Err(format!(
                    "a text holds {other}, whose strings this site cannot know"
                ));
            }
        }
        if out.len() > MOST {
            return Err(format!("a text sets more than {MOST} strings"));
        }
    }
    Ok(out)
}

/// A text node's words as wff_web takes them: none where the node is only
/// a line break among spaces, and otherwise the node with a line break and
/// the spaces around it taken from its start and its end.
fn untrimmed(raw: &str) -> String {
    if raw.chars().all(char::is_whitespace) && raw.contains(['\r', '\n']) {
        return String::new();
    }
    let blank = |c: char| c == ' ' || c == '\t';
    let mut text = raw;
    // `^[ \t]*\n[ \t]+`
    let lead = text.trim_start_matches(blank);
    if let Some(after) = lead.strip_prefix('\n') {
        let rest = after.trim_start_matches(blank);
        if rest.len() < after.len() {
            text = rest;
        }
    }
    // `[ \t]+\n[ \t]*$`
    let tail = text.trim_end_matches(blank);
    if let Some(before) = tail.strip_suffix('\n') {
        let rest = before.trim_end_matches(blank);
        if rest.len() < before.len() {
            text = rest;
        }
    }
    text.to_owned()
}

/// A template's strings: its pattern with every value of each parameter set
/// in, as wff_web's `formatTemplate` sets `%s` and `%d`. A pattern that
/// wff_web would read as an expression or as the name of one of the face's
/// strings, or a template that names a string, cannot be known.
fn template(node: roxmltree::Node, face: &Face) -> Result<Vec<String>, String> {
    let pattern: String = node
        .children()
        .filter(roxmltree::Node::is_text)
        .filter_map(|n| n.text())
        .collect::<String>()
        .trim()
        .to_owned();
    let expression = pattern.contains('[')
        || pattern.char_indices().any(|(i, c)| {
            c == '(' && pattern[..i].ends_with(|p: char| p.is_alphanumeric() || p == '_')
        });
    let named = face
        .strings
        .contains(pattern.strip_prefix("@string/").unwrap_or(&pattern));
    if node.attribute("stringId").is_some()
        || pattern.is_empty()
        || expression
        || named
        || pattern.starts_with('@')
    {
        return Err(format!(
            "a template's pattern is {pattern:?}, which this site cannot know"
        ));
    }
    let parameters: Vec<Vec<String>> = node
        .children()
        .filter(|c| c.has_tag_name("Parameter"))
        .map(|p| values(p.attribute("expression").unwrap_or_default(), face))
        .collect::<Result<_, _>>()?;
    let mut out = vec![String::new()];
    let mut chars = pattern.chars().peekable();
    let mut next = 0;
    while let Some(c) = chars.next() {
        if c != '%' {
            for s in &mut out {
                s.push(c);
            }
            continue;
        }
        match chars.next() {
            Some('%') => {
                for s in &mut out {
                    s.push('%');
                }
            }
            Some('s' | 'd') => {
                let values = parameters.get(next).ok_or_else(|| {
                    format!("the template {pattern} has more places than parameters")
                })?;
                next += 1;
                out = out
                    .iter()
                    .flat_map(|s| values.iter().map(move |v| format!("{s}{v}")))
                    .collect();
                if out.len() > MOST {
                    return Err(format!(
                        "the template {pattern} sets more than {MOST} strings"
                    ));
                }
            }
            other => {
                return Err(format!(
                    "the template {pattern} has %{}, which this site cannot know",
                    other.map(String::from).unwrap_or_default()
                ));
            }
        }
    }
    Ok(out)
}

/// The strings of a text node: its words, with each `[SOURCE]` in it set to
/// every value the source can take.
fn bracketed(raw: &str, face: &Face) -> Result<Vec<String>, String> {
    let mut out = vec![String::new()];
    let mut rest = raw;
    while let Some(open) = rest.find('[') {
        let close = rest[open..]
            .find(']')
            .map(|c| open + c)
            .ok_or_else(|| format!("the text {raw} opens a source it does not close"))?;
        let literal = &rest[..open];
        let values = values(&rest[open..=close], face)?;
        out = out
            .iter()
            .flat_map(|s| values.iter().map(move |v| format!("{s}{literal}{v}")))
            .collect();
        rest = &rest[close + 1..];
    }
    for s in &mut out {
        s.push_str(rest);
    }
    Ok(out)
}

/// The short names of the weekdays and the months, and their full names, as
/// wff_web gives them: in `en-US`, the locale it uses when the page names
/// none, as `site/face.js` does not.
const WEEKDAYS_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The two branches of a choice, `(<source> ? <a> : <b>)`, where the
/// condition is one data source and each branch one data source, as Pujie
/// writes a time that follows the watch's 24-hour setting. The condition only
/// chooses a branch, so the choice shows what either branch shows.
fn choice(expression: &str) -> Option<(&str, &str)> {
    let inner = expression.trim().strip_prefix('(')?.strip_suffix(')')?;
    let (condition, rest) = inner.split_once(" ? ")?;
    let (a, b) = rest.split_once(" : ")?;
    let source = |s: &str| {
        let s = s.trim();
        s.starts_with('[')
            && s.ends_with(']')
            && s[1..s.len() - 1]
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    };
    (source(condition) && source(a) && source(b)).then_some((a, b))
}

/// Every value an expression can take, where the expression is one data
/// source of the date or time whose values are known, or a [`choice`] between
/// two, and the face's sample data does not set it.
fn values(expression: &str, face: &Face) -> Result<Vec<String>, String> {
    if let Some((a, b)) = choice(expression) {
        let mut both = values(a, face)?;
        both.extend(values(b, face)?);
        return Ok(both);
    }
    let source = expression
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']');
    if face.sample.contains(source) {
        return Err(format!(
            "a text shows {expression}, which the face's sample data sets"
        ));
    }
    let numbers = |from: u32, to: u32| (from..=to).map(|n| n.to_string()).collect();
    let padded = |from: u32, to: u32| (from..=to).map(|n| format!("{n:02}")).collect();
    let names = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect();
    Ok(match expression.trim() {
        "[DAY]" => numbers(1, 31),
        "[DAY_Z]" => padded(1, 31),
        "[DAY_OF_WEEK]" => numbers(1, 7),
        "[DAY_OF_WEEK_S]" => names(&WEEKDAYS_SHORT),
        "[DAY_OF_WEEK_F]" => names(&WEEKDAYS),
        "[MONTH]" => numbers(1, 12),
        "[MONTH_Z]" => padded(1, 12),
        "[MONTH_S]" => names(&MONTHS_SHORT),
        "[MONTH_F]" => names(&MONTHS),
        "[HOUR_0_11]" => numbers(0, 11),
        "[HOUR_0_11_Z]" => padded(0, 11),
        "[HOUR_1_12]" => numbers(1, 12),
        "[HOUR_1_12_Z]" => padded(1, 12),
        "[HOUR_0_23]" => numbers(0, 23),
        "[HOUR_0_23_Z]" => padded(0, 23),
        "[HOUR_1_24]" => numbers(1, 24),
        "[HOUR_1_24_Z]" => padded(1, 24),
        "[MINUTE]" => numbers(0, 59),
        "[MINUTE_Z]" => padded(0, 59),
        "[SECOND]" => numbers(0, 59),
        "[SECOND_Z]" => padded(0, 59),
        other => {
            return Err(format!(
                "a text shows {other}, whose values this site does not know"
            ));
        }
    })
}

/// A font as served: `font` with the outlines of only the glyphs the strings
/// take, checked to set every string as `font` does.
///
/// # Errors
///
/// The font cannot be read, or the font as served sets a string otherwise
/// than the kept font does.
pub fn font(font: &[u8], strings: &BTreeSet<String>) -> Result<Vec<u8>, String> {
    let face = rustybuzz::Face::from_slice(font, 0).ok_or("the font cannot be read")?;
    let tables = Tables::read(font)?;
    for tag in [b"COLR", b"SVG ", b"CBDT", b"sbix"] {
        if tables.tables.contains_key(tag) {
            return Err(format!(
                "the font draws glyphs in color ({}), which this site does not cut",
                String::from_utf8_lossy(tag)
            ));
        }
    }
    // wff_web sets a text whole, but a curved one letter by letter, and one
    // it wraps a word at a time: each is shaped as it may be set.
    let strings: BTreeSet<String> = strings
        .iter()
        .flat_map(|s| {
            std::iter::once(s.clone())
                .chain(s.split(' ').map(str::to_owned))
                .chain(s.chars().map(String::from))
        })
        .filter(|s| !s.is_empty())
        .collect();
    let strings = &strings;
    let mut keep = BTreeSet::from([0u16]);
    for s in strings {
        for shaped in shapings(&face, s) {
            keep.extend(shaped.iter().map(|g| g.0));
        }
    }
    let served = tables.served(&keep)?;
    let after =
        rustybuzz::Face::from_slice(&served, 0).ok_or("the font as served cannot be read")?;
    let served_tables = Tables::read(&served)?;
    for s in strings {
        let shaped = shapings(&after, s);
        if shapings(&face, s) != shaped {
            return Err(format!(
                "the font as served sets {s:?} otherwise than the kept font"
            ));
        }
        // Each glyph it takes keeps its outline: the kept bytes, then at
        // most the padding that sets the next on its boundary.
        for g in shaped.iter().flatten() {
            let kept = tables.glyph(g.0)?;
            let now = served_tables.glyph(g.0)?;
            if !now.starts_with(kept) || now[kept.len()..].iter().any(|b| *b != 0) {
                return Err(format!(
                    "the font as served draws {s:?} otherwise than the kept font"
                ));
            }
        }
    }
    Ok(served)
}

/// A string's glyphs, with their advances and offsets, as a browser shapes
/// it on the site's pages, in English: with the font's default features,
/// and again with its ligatures off, as a browser sets a text that has
/// spacing between its letters.
fn shapings(face: &rustybuzz::Face, s: &str) -> [Vec<(u16, i32, i32, i32)>; 2] {
    let shape = |features: &[rustybuzz::Feature]| {
        let mut buffer = rustybuzz::UnicodeBuffer::new();
        buffer.push_str(s);
        if let Ok(english) = "en".parse() {
            buffer.set_language(english);
        }
        buffer.guess_segment_properties();
        let shaped = rustybuzz::shape(face, features, buffer);
        shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions())
            .map(|(i, p)| {
                (
                    u16::try_from(i.glyph_id).unwrap_or(0),
                    p.x_advance,
                    p.x_offset,
                    p.y_offset,
                )
            })
            .collect()
    };
    let off =
        |tag: &[u8; 4]| rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(tag), 0, ..);
    [shape(&[]), shape(&[off(b"liga"), off(b"clig")])]
}

/// A TrueType font's tables, by tag.
struct Tables<'a> {
    version: [u8; 4],
    tables: BTreeMap<[u8; 4], &'a [u8]>,
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, String> {
    b.get(at..at + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .ok_or_else(|| "the font is cut short".to_owned())
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| "the font is cut short".to_owned())
}

impl<'a> Tables<'a> {
    fn read(font: &'a [u8]) -> Result<Self, String> {
        let version: [u8; 4] = font
            .get(..4)
            .ok_or("the font is cut short")?
            .try_into()
            .unwrap_or_default();
        if version != [0, 1, 0, 0] && &version != b"true" {
            return Err("the font has no TrueType outlines".to_owned());
        }
        let count = usize::from(u16_at(font, 4)?);
        let mut tables = BTreeMap::new();
        for i in 0..count {
            let at = 12 + 16 * i;
            let tag: [u8; 4] = font
                .get(at..at + 4)
                .ok_or("the font is cut short")?
                .try_into()
                .unwrap_or_default();
            let offset = u32_at(font, at + 8)? as usize;
            let length = u32_at(font, at + 12)? as usize;
            let table = font
                .get(offset..offset + length)
                .ok_or("a table runs past the font's end")?;
            tables.insert(tag, table);
        }
        Ok(Self { version, tables })
    }

    fn table(&self, tag: &[u8; 4]) -> Result<&'a [u8], String> {
        self.tables
            .get(tag)
            .copied()
            .ok_or_else(|| format!("the font has no {} table", String::from_utf8_lossy(tag)))
    }

    /// Where each glyph's outline lies in `glyf`, from `loca`.
    fn places(&self) -> Result<Vec<(usize, usize)>, String> {
        let head = self.table(b"head")?;
        let loca = self.table(b"loca")?;
        let glyphs = usize::from(u16_at(self.table(b"maxp")?, 4)?);
        let long = u16_at(head, 50)? == 1;
        let at = |i: usize| -> Result<usize, String> {
            Ok(if long {
                u32_at(loca, 4 * i)? as usize
            } else {
                usize::from(u16_at(loca, 2 * i)?) * 2
            })
        };
        (0..glyphs).map(|i| Ok((at(i)?, at(i + 1)?))).collect()
    }

    /// A glyph's outline, as `glyf` holds it.
    fn glyph(&self, id: u16) -> Result<&'a [u8], String> {
        let (from, to) = *self
            .places()?
            .get(usize::from(id))
            .ok_or_else(|| format!("the font has no glyph {id}"))?;
        self.table(b"glyf")?
            .get(from..to)
            .ok_or_else(|| format!("glyph {id} runs past the outlines' end"))
    }

    /// The glyphs a composite glyph is built of.
    fn components(outline: &[u8]) -> Result<Vec<u16>, String> {
        if outline.len() < 10 || i16::from_be_bytes([outline[0], outline[1]]) >= 0 {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let mut at = 10;
        loop {
            let flags = u16_at(outline, at)?;
            out.push(u16_at(outline, at + 2)?);
            at += 4 + if flags & 0x0001 != 0 { 4 } else { 2 };
            at += if flags & 0x0008 != 0 {
                2
            } else if flags & 0x0040 != 0 {
                4
            } else if flags & 0x0080 != 0 {
                8
            } else {
                0
            };
            if flags & 0x0020 == 0 {
                return Ok(out);
            }
        }
    }

    /// The font with the outlines of `keep`, and of the glyphs they are
    /// built of, and no others; its glyphs' names dropped.
    fn served(&self, keep: &BTreeSet<u16>) -> Result<Vec<u8>, String> {
        let places = self.places()?;
        let glyf = self.table(b"glyf")?;
        let mut kept = BTreeSet::new();
        let mut open: Vec<u16> = keep.iter().copied().collect();
        while let Some(id) = open.pop() {
            if usize::from(id) >= places.len() || !kept.insert(id) {
                continue;
            }
            open.extend(Self::components(self.glyph(id)?)?);
        }
        let mut outlines = Vec::new();
        let mut loca = Vec::with_capacity(4 * (places.len() + 1));
        for (id, (from, to)) in places.iter().enumerate() {
            loca.extend_from_slice(
                &u32::try_from(outlines.len())
                    .map_err(|e| e.to_string())?
                    .to_be_bytes(),
            );
            if kept.contains(&u16::try_from(id).map_err(|e| e.to_string())?) {
                outlines.extend_from_slice(
                    glyf.get(*from..*to)
                        .ok_or("an outline runs past the outlines' end")?,
                );
                while outlines.len() % 4 != 0 {
                    outlines.push(0);
                }
            }
        }
        loca.extend_from_slice(
            &u32::try_from(outlines.len())
                .map_err(|e| e.to_string())?
                .to_be_bytes(),
        );
        let mut head = self.table(b"head")?.to_vec();
        head.get_mut(8..12).ok_or("the head is cut short")?.fill(0);
        head.get_mut(50..52)
            .ok_or("the head is cut short")?
            .copy_from_slice(&1u16.to_be_bytes());
        // Version 3 of `post` keeps its metrics and names no glyph.
        let mut post = self
            .table(b"post")?
            .get(..32)
            .ok_or("the post table is cut short")?
            .to_vec();
        post[..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());
        let mut tables: BTreeMap<[u8; 4], Vec<u8>> =
            self.tables.iter().map(|(t, b)| (*t, b.to_vec())).collect();
        tables.insert(*b"glyf", outlines);
        tables.insert(*b"loca", loca);
        tables.insert(*b"head", head);
        tables.insert(*b"post", post);
        Ok(sfnt(self.version, &tables))
    }
}

/// The OpenType checksum of a table.
fn checksum(table: &[u8]) -> u32 {
    table.chunks(4).fold(0u32, |sum, c| {
        let mut word = [0u8; 4];
        word[..c.len()].copy_from_slice(c);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// A font file of `tables`, in their tags' order, each on a four-byte
/// boundary, with its checksums.
fn sfnt(version: [u8; 4], tables: &BTreeMap<[u8; 4], Vec<u8>>) -> Vec<u8> {
    let count = u16::try_from(tables.len()).unwrap_or(u16::MAX);
    let power = if count == 0 {
        0
    } else {
        15 - count.leading_zeros() as u16
    };
    let range = (1u16 << power) * 16;
    let mut out = Vec::new();
    out.extend_from_slice(&version);
    for n in [count, range, power, count * 16 - range] {
        out.extend_from_slice(&n.to_be_bytes());
    }
    let mut offset = 12 + 16 * tables.len();
    let mut head_at = None;
    for (tag, table) in tables {
        if tag == b"head" {
            head_at = Some(offset);
        }
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(table).to_be_bytes());
        out.extend_from_slice(&u32::try_from(offset).unwrap_or(0).to_be_bytes());
        out.extend_from_slice(&u32::try_from(table.len()).unwrap_or(0).to_be_bytes());
        offset += table.len().div_ceil(4) * 4;
    }
    for table in tables.values() {
        out.extend_from_slice(table);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    if let Some(at) = head_at {
        let adjust = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[at + 8..at + 12].copy_from_slice(&adjust.to_be_bytes());
    }
    out
}

/// An image as served: `png` recompressed losslessly where that makes it
/// smaller, and otherwise as it is.
///
/// # Errors
///
/// The image cannot be read, or the recompressed one decodes to other pixels.
pub fn png(png: &[u8]) -> Result<Vec<u8>, String> {
    let mut options = oxipng::Options::from_preset(2);
    options.strip = oxipng::StripChunks::None;
    options.optimize_alpha = false;
    let smaller = oxipng::optimize_from_memory(png, &options).map_err(|e| e.to_string())?;
    if smaller.len() >= png.len() {
        return Ok(png.to_vec());
    }
    if pixels(png)? != pixels(&smaller)? {
        return Err("the recompressed image decodes to other pixels".to_owned());
    }
    Ok(smaller)
}

/// An image's size and pixels, each pixel as red, green, blue and alpha at
/// sixteen bits.
fn pixels(bytes: &[u8]) -> Result<Vec<u16>, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    // A palette, a low bit depth and a transparent color become channels;
    // every sample is then taken at sixteen bits, so that two images of
    // different color types or depths compare by what they show.
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut raw = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or("the image is too large")?
    ];
    let info = reader.next_frame(&mut raw).map_err(|e| e.to_string())?;
    raw.truncate(info.buffer_size());
    let samples: Vec<u16> = match info.bit_depth {
        png::BitDepth::Sixteen => raw
            .chunks(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect(),
        _ => raw.iter().map(|b| u16::from(*b) * 257).collect(),
    };
    let channels = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err("the image keeps its palette".to_owned()),
    };
    let mut out = Vec::new();
    for n in [info.width, info.height] {
        out.extend([
            u16::try_from(n >> 16).unwrap_or(0),
            u16::try_from(n & 0xFFFF).unwrap_or(0),
        ]);
    }
    for px in samples.chunks(channels) {
        let (rgb, alpha) = match px {
            [g] => ([*g, *g, *g], u16::MAX),
            [g, a] => ([*g, *g, *g], *a),
            [r, g, b] => ([*r, *g, *b], u16::MAX),
            [r, g, b, a] => ([*r, *g, *b], *a),
            _ => return Err("the image's rows are cut short".to_owned()),
        };
        out.extend(rgb);
        out.push(alpha);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A face that carries `families`, with no strings and no sample data.
    fn face(families: &'static [&'static str]) -> Face<'static> {
        let families: &'static BTreeSet<&'static str> =
            Box::leak(Box::new(families.iter().copied().collect()));
        let none: &'static BTreeSet<String> = Box::leak(Box::new(BTreeSet::new()));
        Face {
            families,
            strings: none,
            sample: none,
        }
    }

    #[test]
    fn a_template_sets_every_value_of_its_parameters() {
        let xml = r#"<WatchFace><PartText><Text><Font family="f" size="9"><Template>%s %s<Parameter expression="[DAY_OF_WEEK_S]"/><Parameter expression="[DAY]"/></Template></Font></Text></PartText></WatchFace>"#;
        let found = texts(xml, &face(&["f"])).unwrap();
        let strings = &found["f"];
        assert_eq!(strings.len(), 7 * 31);
        assert!(strings.contains("Sun 1") && strings.contains("Sat 31"));
    }

    #[test]
    fn a_choice_between_two_sources_sets_the_values_of_both() {
        let xml = r#"<WatchFace><PartText><Text><Font family="f" size="9"><Template>%s:%s<Parameter expression="([IS_24_HOUR_MODE] ? [HOUR_0_23] : [HOUR_1_12])"/><Parameter expression="[MINUTE_Z]"/></Template></Font></Text></PartText></WatchFace>"#;
        let strings = &texts(xml, &face(&["f"])).unwrap()["f"];
        assert_eq!(strings.len(), 24 * 60);
        assert!(strings.contains("0:00") && strings.contains("23:59") && strings.contains("12:30"));
        // A branch whose values are not known, or a condition that is no
        // single source, is still refused.
        for expression in [
            "([IS_24_HOUR_MODE] ? [HOUR_0_23] : [STEP_COUNT])",
            "([DAY] > 3 ? [HOUR_0_23] : [HOUR_1_12])",
            "([IS_24_HOUR_MODE] ? ([DAY] ? [DAY] : [DAY]) : [DAY])",
        ] {
            let xml = format!(
                r#"<WatchFace><Text><Font family="f"><Template>%s<Parameter expression="{expression}"/></Template></Font></Text></WatchFace>"#
            );
            assert!(texts(&xml, &face(&["f"])).is_err(), "{expression}");
        }
    }

    #[test]
    fn plain_words_and_a_case_are_set_as_wff_web_sets_them() {
        let xml = r#"<WatchFace><Text><Font family="f"><Upper>day [DAY_Z]</Upper></Font></Text></WatchFace>"#;
        let strings = &texts(xml, &face(&["f"])).unwrap()["f"];
        assert_eq!(strings.len(), 31);
        assert!(strings.contains("DAY 07"));
    }

    #[test]
    fn a_text_whose_strings_cannot_be_known_is_refused() {
        for xml in [
            r#"<WatchFace><Text><Font family="f"><Template>%s<Parameter expression="[STEP_COUNT]"/></Template></Font></Text></WatchFace>"#,
            r#"<WatchFace><Text><Font family="f"><Template>%.1f<Parameter expression="[DAY]"/></Template></Font></Text></WatchFace>"#,
            r#"<WatchFace><Text><Font family="f"><Template>@string/x</Template></Font></Text></WatchFace>"#,
            r#"<WatchFace><DigitalClock><TimeText format="hh:mm"><Font family="f"/></TimeText></DigitalClock></WatchFace>"#,
            // A localization, a string named by the template, and a pattern
            // wff_web reads as an expression.
            r#"<WatchFace><Localization locale="fr_FR"/><Text><Font family="f"><Template>%s<Parameter expression="[DAY]"/></Template></Font></Text></WatchFace>"#,
            r#"<WatchFace><Text><Font family="f"><Template stringId="x"/></Font></Text></WatchFace>"#,
            r#"<WatchFace><Text><Font family="f"><Template>D[DAY] %s<Parameter expression="[DAY]"/></Template></Font></Text></WatchFace>"#,
            r#"<WatchFace><Text><Font family="f"><Template>abs(%s)<Parameter expression="[DAY]"/></Template></Font></Text></WatchFace>"#,
        ] {
            assert!(texts(xml, &face(&["f"])).is_err(), "{xml}");
        }
    }

    #[test]
    fn a_pattern_that_names_a_string_or_a_source_the_sample_sets_is_refused() {
        let families = BTreeSet::from(["f"]);
        let strings = BTreeSet::from(["day_label".to_owned()]);
        let sample = BTreeSet::from(["DAY".to_owned()]);
        let none = BTreeSet::new();
        let named = r#"<WatchFace><Text><Font family="f"><Template>day_label<Parameter expression="[DAY_Z]"/></Template></Font></Text></WatchFace>"#;
        assert!(
            texts(
                named,
                &Face {
                    families: &families,
                    strings: &strings,
                    sample: &none
                }
            )
            .is_err()
        );
        let sampled = r#"<WatchFace><Text><Font family="f">[DAY]</Font></Text></WatchFace>"#;
        assert!(
            texts(
                sampled,
                &Face {
                    families: &families,
                    strings: &none,
                    sample: &sample
                }
            )
            .is_err()
        );
        assert!(
            texts(
                sampled,
                &Face {
                    families: &families,
                    strings: &none,
                    sample: &none
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn a_text_node_keeps_its_spaces_but_its_lines_indent() {
        assert_eq!(untrimmed("\n      "), "");
        assert_eq!(untrimmed("\n    Day "), "Day ");
        assert_eq!(untrimmed(" Day   \n  "), " Day");
        assert_eq!(untrimmed(" "), " ");
    }

    #[test]
    fn images_compare_by_what_they_show_whatever_their_color_type() {
        let encode = |color: png::ColorType, data: &[u8]| {
            let mut out = Vec::new();
            let mut encoder = png::Encoder::new(&mut out, 2, 1);
            encoder.set_color(color);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(data)
                .unwrap();
            out
        };
        let rgba = encode(png::ColorType::Rgba, &[10, 10, 10, 255, 200, 200, 200, 255]);
        let gray = encode(png::ColorType::Grayscale, &[10, 200]);
        let other = encode(png::ColorType::Grayscale, &[10, 201]);
        assert_eq!(pixels(&rgba).unwrap(), pixels(&gray).unwrap());
        assert_ne!(pixels(&rgba).unwrap(), pixels(&other).unwrap());
    }

    #[test]
    fn a_family_the_face_does_not_carry_is_not_asked_about() {
        let xml = r#"<WatchFace><Text><Font family="SYNC_TO_DEVICE"><Template>%s<Parameter expression="[STEP_COUNT]"/></Template></Font></Text></WatchFace>"#;
        assert!(texts(xml, &face(&["f"])).unwrap().is_empty());
    }

    /// A file of the repository's kept faces.
    fn kept(rel: &str) -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../faces")
                .join(rel),
        )
        .unwrap()
    }

    #[test]
    fn a_kept_font_is_served_with_the_outlines_its_face_sets_and_no_others() {
        // Meniscus sets its weekday and its day in Montserrat.
        let xml = String::from_utf8(kept("meniscus/face/watchface.xml")).unwrap();
        let strings = &texts(&xml, &face(&["montserrat_500_v31"])).unwrap()["montserrat_500_v31"];
        assert_eq!(strings.len(), 7 * 31);
        let whole = kept("meniscus/face/assets/font/montserrat_500_v31.ttf");
        let served = font(&whole, strings).unwrap();
        assert!(
            served.len() < whole.len() * 2 / 3,
            "{} of {}",
            served.len(),
            whole.len()
        );
        // Every glyph keeps its number and its metrics; a glyph no string
        // takes keeps no outline.
        let (before, after) = (
            Tables::read(&whole).unwrap(),
            Tables::read(&served).unwrap(),
        );
        assert_eq!(
            before.places().unwrap().len(),
            after.places().unwrap().len()
        );
        assert_eq!(
            before.table(b"hmtx").unwrap(),
            after.table(b"hmtx").unwrap()
        );
        assert_eq!(
            before.table(b"GPOS").unwrap(),
            after.table(b"GPOS").unwrap()
        );
        let face = rustybuzz::Face::from_slice(&whole, 0).unwrap();
        let q = face.glyph_index('Q').unwrap().0;
        assert!(!before.glyph(q).unwrap().is_empty() && after.glyph(q).unwrap().is_empty());
        let m = face.glyph_index('M').unwrap().0;
        assert!(
            after
                .glyph(m)
                .unwrap()
                .starts_with(before.glyph(m).unwrap())
        );
        // The file is whole: its checksums hold.
        assert_eq!(checksum(&served), 0xB1B0_AFBA);
    }

    #[test]
    fn a_font_without_truetype_outlines_is_refused() {
        assert!(font(b"OTTO\0\0\0\0\0\0\0\0", &BTreeSet::from(["1".to_owned()])).is_err());
    }

    #[test]
    fn an_image_is_served_with_the_same_pixels_and_no_more_bytes() {
        let whole = kept("salt-and-void/face/assets/drawable/preview.png");
        let served = png(&whole).unwrap();
        assert!(served.len() <= whole.len());
        assert_eq!(pixels(&whole).unwrap(), pixels(&served).unwrap());
    }

    #[test]
    fn a_checksum_counts_a_short_last_word() {
        assert_eq!(checksum(&[0, 0, 0, 1, 2]), 1 + 0x0200_0000);
    }
}
