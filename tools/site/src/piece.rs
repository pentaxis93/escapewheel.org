//! A part of a page, made once for its two readers: HTML for a browser, and
//! Markdown for the page's twin. A link in the Markdown leads to the page; the
//! twin, as it is written, turns it to that page's own twin.

use std::ops::Add;

use crate::html::escape;

#[derive(Debug, Clone, Default)]
pub struct Piece {
    pub html: String,
    pub md: String,
}

/// Plain words, which read as themselves in both.
pub fn text(words: &str) -> Piece {
    let mut md = String::with_capacity(words.len());
    for (i, c) in words.char_indices() {
        let next = words[i + c.len_utf8()..].chars().next();
        // An `&` is one of Markdown's own only where it may begin an entity,
        // and a `_` only at a word's edge.
        let own = match c {
            '&' => next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '#'),
            '_' => {
                !next.is_some_and(char::is_alphanumeric)
                    || !words[..i].ends_with(char::is_alphanumeric)
            }
            _ => "\\`*[]<>~".contains(c),
        };
        if own {
            md.push('\\');
        }
        md.push(c);
    }
    Piece {
        html: escape(words),
        md,
    }
}

/// Plain words that lead to `address`.
pub fn link(words: &str, address: &str) -> Piece {
    text(words).to(address)
}

impl Piece {
    /// These words as a link to `address`.
    pub fn to(&self, address: &str) -> Self {
        let html = format!(r#"<a href="{}">{}</a>"#, escape(address), self.html);
        let md = if address.contains(['(', ')', ' ']) {
            format!("[{}](<{address}>)", self.md)
        } else {
            format!("[{}]({address})", self.md)
        };
        Self { html, md }
    }
}

/// `pieces` with `between` set between each two.
pub fn join(pieces: impl IntoIterator<Item = Piece>, between: &str) -> Piece {
    pieces
        .into_iter()
        .reduce(|all, piece| all + between + piece)
        .unwrap_or_default()
}

impl Add for Piece {
    type Output = Self;
    fn add(mut self, next: Self) -> Self {
        self.html += &next.html;
        self.md += &next.md;
        self
    }
}

impl Add<&str> for Piece {
    type Output = Self;
    fn add(self, words: &str) -> Self {
        self + text(words)
    }
}

impl From<&str> for Piece {
    fn from(words: &str) -> Self {
        text(words)
    }
}

/// A list of facts, each a label and its value.
pub fn facts<L: Into<Piece>>(rows: impl IntoIterator<Item = (L, Piece)>) -> Piece {
    let mut out = Piece::default();
    for (label, value) in rows {
        let label = label.into();
        out.html += &format!("<dt>{}</dt><dd>{}</dd>\n", label.html, value.html);
        out.md += &format!("- {}: {}\n", label.md, value.md);
    }
    out.html = format!("<dl class=\"data\">\n{}</dl>\n", out.html);
    out
}

/// One step along the path: a page's name, its address, and the address the
/// twin gives it.
pub struct Step {
    pub name: String,
    pub href: String,
    pub twin: String,
}

impl Step {
    pub fn new(name: &str, href: &str) -> Self {
        Self {
            name: name.to_owned(),
            href: href.to_owned(),
            twin: href.to_owned(),
        }
    }
}

/// The path at a page's foot: its neighbors by name, each with an arrow, and
/// between them the page's place. A side with no neighbor keeps its room in
/// HTML, so that the middle stays centered.
pub fn path(before: Option<Step>, up: Option<Step>, after: Option<Step>) -> Piece {
    let side = |rel: &str, step: Option<Step>| match (rel, step) {
        ("up", None) => String::new(),
        (_, None) => "<span></span>".to_owned(),
        (_, Some(Step { href, name, .. })) => {
            let (href, name) = (escape(&href), escape(&name));
            let name = match rel {
                "prev" => format!(r#"<span class="dir">←</span> {name}"#),
                "next" => format!(r#"{name} <span class="dir">→</span>"#),
                _ => name,
            };
            format!(r#"<a rel="{rel}" href="{href}">{name}</a>"#)
        }
    };
    let twin = |step: &Step| link(&step.name, &step.twin).md;
    let md: Vec<String> = [
        before.as_ref().map(|s| format!("← {}", twin(s))),
        up.as_ref().map(twin),
        after.as_ref().map(|s| format!("{} →", twin(s))),
    ]
    .into_iter()
    .flatten()
    .collect();
    Piece {
        html: format!(
            "<nav class=\"path-nav\" aria-label=\"The path\">{}{}{}</nav>\n",
            side("prev", before),
            side("up", up),
            side("next", after)
        ),
        md: if md.is_empty() {
            String::new()
        } else {
            format!("\n{}\n", md.join(" · "))
        },
    }
}

/// A section's heading, which carries a quiet link to itself. `named` is its
/// label as HTML, which may link the label's own term.
pub fn heading(id: &str, label: &str, named: &str) -> String {
    format!(
        r##"<h2 class="label" id="{id}">{named} <a class="anchor" href="#{id}" aria-label="Link to {}">#</a></h2>"##,
        escape(label)
    )
}

/// A part of a page under a heading of its own.
pub struct Section {
    pub id: &'static str,
    pub label: &'static str,
    /// The label as HTML, linked to its term where the page links it here.
    pub named: String,
    pub body: Piece,
}

impl Section {
    /// As a page sets it.
    pub fn html(&self) -> String {
        format!(
            "<section class=\"section\" aria-labelledby=\"{}\">{}\n{}</section>\n",
            self.id,
            heading(self.id, self.label, &self.named),
            self.body.html
        )
    }

    /// As the twin sets it, its address kept where its heading gives another.
    pub fn md(&self) -> String {
        let (id, label) = (self.id, self.label);
        let kept = if crate::text::anchor(label) == id {
            String::new()
        } else {
            format!("\n<a id=\"{id}\"></a>\n")
        };
        format!("{kept}\n## {label}\n\n{}\n", self.body.md.trim_end())
    }
}
