//! The pages' written copy, `site/copy/<name>.md`, and the offer of The First
//! Turn. The home page's is [`crate::door`]'s, and the Philosophy's and the
//! Library's are their own modules'.

use std::collections::BTreeMap;

use url::Url;

use crate::markdown;
use crate::settings::{self, Settings};
use crate::tree::Tree;

/// The pages that are copy under a title of the page's own, each by its copy's
/// name.
const PAGES: [(&str, &str); 5] = [
    ("approaches", "Approaches"),
    ("colophon", "Colophon"),
    ("install", "Installation"),
    ("method", "The method"),
    ("statistics", "Statistics"),
];

/// The copy of each page, by its name.
pub type Copy = BTreeMap<&'static str, String>;

#[must_use]
pub fn path(name: &str) -> String {
    format!("site/copy/{name}.md")
}

pub fn load(tree: &mut Tree) -> Copy {
    let mut copy = Copy::new();
    for (name, title) in PAGES {
        if let Some(text) = tree.needed(&path(name)) {
            titled(tree, name, title, &text);
            copy.insert(name, text);
        }
    }
    // Its one quotation, as it was checked against its source on 2026-12-02.
    let quoted = "A prayer wheel blesses all the insects on the ground and in the area, besides all the people who turn it.";
    if copy
        .get("approaches")
        .is_some_and(|text| markdown::quotes(text) != [quoted])
    {
        let source = "https://www.lamayeshe.com/advice/benefits-prayer-wheels";
        let why = format!(
            "its quotation is not the sentence checked: read {source} again, and change the check with the copy"
        );
        tree.refuse(path("approaches"), why);
    }
    copy
}

/// The copy that a site need not have, or nothing where it holds no word.
fn optional(tree: &mut Tree, name: &str) -> Option<String> {
    let text = tree.text(&path(name))?;
    (!text.trim().is_empty()).then_some(text)
}

/// The introduction of the first sequence. The sequence has its page once this
/// is there.
pub fn first_sequence(tree: &mut Tree) -> Option<String> {
    let text = optional(tree, "first-sequence")?;
    titled(tree, "first-sequence", "The first sequence", &text);
    Some(text)
}

/// The colophon's dedication, set apart at its head as a book's is. The
/// operator gave it on December 3, 2026, with the name as his own books print
/// it.
pub fn dedication(tree: &mut Tree) -> Option<String> {
    let text = optional(tree, "dedication")?;
    if markdown::inline(&text).is_err() || !markdown::links(&text).is_empty() {
        let why = "a dedication is one paragraph, with no heading and no link";
        tree.refuse(path("dedication"), why);
    }
    Some(text)
}

/// Holds copy to what stands under a title that its page sets.
fn titled(tree: &mut Tree, name: &str, title: &str, text: &str) {
    tree.markdown(path(name), text);
    if text.trim().is_empty() {
        tree.refuse(path(name), "it is empty");
    }
    for heading in markdown::headings(text) {
        if heading.level == 1 || heading.words.trim() == title {
            let why = "the page sets its own title, and its copy's headings begin at level 2";
            tree.refuse(path(name), format!("the heading {}: {why}", heading.words));
        }
    }
}

/// The offer of The First Turn, its settings and its copy together.
#[derive(Debug)]
pub struct Offer {
    pub title: String,
    pub description: String,
    pub copy: String,
    /// The merchant's checkout; none while buying is paused.
    pub checkout: Option<Url>,
}

/// What the offer's copy writes where its checkout link leads, so that the
/// address is set once, in the settings.
pub const CHECKOUT: &str = "/first-turn/checkout";

/// The offer's page.
pub const FIRST_TURN: &str = "/first-turn/";

pub fn offer(tree: &mut Tree, settings: &Settings, approaches: &str) -> Option<Offer> {
    let text = tree.text(&path("first-turn"));
    let (Some(offer), Some(text)) = (&settings.first_turn, &text) else {
        if settings.first_turn.is_some() || text.is_some() {
            let why = format!("[first_turn] and {} come together", path("first-turn"));
            tree.refuse(settings::FILE, why);
        }
        return None;
    };
    titled(tree, "first-turn", &offer.title, text);
    let checkout = offer.checkout.as_ref().and_then(|written| {
        let url = Url::parse(written).ok().filter(|url| {
            let bare = url.username().is_empty() && url.password().is_none();
            url.scheme() == "https" && bare && url.query().is_none() && url.fragment().is_none()
        });
        if url.is_none() {
            let why = "an https address without credentials, a query, or a fragment";
            tree.refuse(settings::FILE, format!("first_turn.checkout is {why}"));
        }
        url
    });
    let links = markdown::links(text);
    for link in &links {
        let within = link.starts_with('/') && !link.starts_with("//") || link.starts_with('#');
        if !within && !link.starts_with("mailto:") {
            let why = format!("leads off the site; the checkout is written {CHECKOUT}");
            tree.refuse(path("first-turn"), format!("its link {link} {why}"));
        }
    }
    if offer.checkout.is_some() && !links.iter().any(|link| link == CHECKOUT) {
        let why = format!("an open checkout needs a link to {CHECKOUT}");
        tree.refuse(path("first-turn"), why);
    }
    let links = markdown::links(approaches);
    if links.iter().filter(|link| *link == FIRST_TURN).count() != 1 {
        let why = format!("it links to The First Turn, {FIRST_TURN}, once");
        tree.refuse(path("approaches"), why);
    }
    let merchant = |link: &String| {
        let at = Url::parse(link).ok();
        at.is_some_and(|at| checkout.as_ref().is_some_and(|c| c.host() == at.host()))
    };
    if links.iter().any(merchant) {
        let why = "a link to the merchant belongs on The First Turn's page";
        tree.refuse(path("approaches"), why);
    }
    Some(Offer {
        title: offer.title.clone(),
        description: offer.description.clone(),
        copy: text.clone(),
        checkout,
    })
}

/// Whether `link` and `checkout` lead to one place at a merchant, by host and
/// path, so that another scheme or a query is still the checkout.
#[must_use]
pub fn is_checkout(link: &str, checkout: &Url) -> bool {
    fn place(url: &Url) -> (Option<&str>, &str) {
        let host = url.host_str().map(|host| host.trim_end_matches('.'));
        (host, url.path().trim_end_matches('/'))
    }
    Url::parse(link).is_ok_and(|url| place(&url) == place(checkout))
}
